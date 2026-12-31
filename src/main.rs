#![cfg_attr(all(windows, not(test)), windows_subsystem = "windows")]

mod bridge;
mod native;
mod timeline;
mod view;

use bridge::{Bridge, Control, Event, Playback};
use native::*;
use std::cell::RefCell;
use std::ffi::{CStr, CString, OsStr, c_int, c_uint};
#[cfg(unix)]
use std::os::unix::ffi::OsStrExt;
use std::path::{Path, PathBuf};
use std::ptr;
use std::rc::Rc;
use std::time::Instant;
use timeline::{AuraToken, Clock, Timeline};
use view::{
    Action, Appearance, Background, Frame, Geometry, Mode, MotionLayer, Renderer, TITLE_BAR_HEIGHT,
};

const MIN_WIDTH: i32 = 740;
const MIN_HEIGHT: i32 = 540;
const WIDTH: i32 = 1160;
const HEIGHT: i32 = 750;

struct LocalLyrics {
    title: String,
    timeline: Timeline,
    track: Option<String>,
}

#[derive(Clone, Copy, PartialEq, Eq)]
struct LyricVisual {
    index: usize,
    line_motion: Option<u64>,
    word: Option<usize>,
}

const SCENE_ANIMATION: std::time::Duration = std::time::Duration::from_millis(240);
const DOCK_ANIMATION: std::time::Duration = std::time::Duration::from_millis(340);
const DOCK_HIDE_DELAY: std::time::Duration = std::time::Duration::from_secs(5);

struct Dock {
    from: f64,
    open: bool,
    changed: Instant,
    hide_after: Instant,
}

impl Dock {
    fn new(now: Instant) -> Self {
        Self {
            from: 1.,
            open: true,
            changed: now,
            hide_after: now + DOCK_HIDE_DELAY,
        }
    }

    fn visibility(&self, now: Instant, reduced: bool) -> f64 {
        let target = if self.open { 1. } else { 0. };
        if reduced {
            return target;
        }
        let t = (now.saturating_duration_since(self.changed).as_secs_f64()
            / DOCK_ANIMATION.as_secs_f64())
        .min(1.);
        self.from + (target - self.from) * (t * t * (3. - 2. * t))
    }

    fn reveal(&mut self, now: Instant) {
        self.hide_after = now + DOCK_HIDE_DELAY;
    }

    fn sliding(&self, now: Instant) -> bool {
        self.from != f64::from(self.open)
            && now.saturating_duration_since(self.changed) < DOCK_ANIMATION
    }

    fn update(&mut self, now: Instant, keep_open: bool, reduced: bool) {
        let show = keep_open || now < self.hide_after;
        if self.open != show {
            self.from = self.visibility(now, reduced);
            self.open = show;
            self.changed = now;
        }
    }
}

struct State {
    mode: Mode,
    scene_from: f64,
    tab_from: f64,
    scene_changed: Instant,
    appearance: Appearance,
    backgrounds: [Background; 3],
    dock: Dock,
    header: Dock,
    local: Option<LocalLyrics>,
    online: Option<Timeline>,
    playback: Option<Box<Playback>>,
    artwork: Option<Rc<view::Cover>>,
    cover: Option<Rc<view::Cover>>,
    bridge: Option<Bridge>,
    clock: Clock,
    reduced: bool,
    snap_position: Option<u64>,
    message: &'static str,
    error: Option<String>,
    hover: Option<Action>,
    pressed: Option<Action>,
    focus: Option<Action>,
}

impl State {
    fn reveal_bars(&mut self, now: Instant) {
        self.header.reveal(now);
        self.dock.reveal(now);
    }

    fn reveal_at_edge(&mut self, x: f64, y: f64, width: i32, height: i32, now: Instant) -> bool {
        let height = f64::from(height);
        let inside = (0.0..f64::from(width)).contains(&x) && (0.0..height).contains(&y);
        let edge = inside && (y < TITLE_BAR_HEIGHT || y >= height - view::FOOTER_HEIGHT);
        if edge {
            self.reveal_bars(now);
        }
        edge
    }

    fn new(reduced: bool) -> Self {
        let clock = Clock {
            correction: 0,
            anchor: Instant::now(),
            position: 0,
            rate: 0.,
            duration: 0,
        };
        Self {
            mode: Mode::default(),
            snap_position: None,
            scene_from: 0.,
            tab_from: 0.,
            scene_changed: clock.anchor,
            appearance: Appearance::default(),
            backgrounds: [Background::Album, Background::Album, Background::Liquid],
            dock: Dock::new(clock.anchor),
            header: Dock::new(clock.anchor),
            local: None,
            online: None,
            playback: None,
            artwork: None,
            cover: None,
            bridge: None,
            clock,
            reduced,
            message: "",
            error: None,
            hover: None,
            pressed: None,
            focus: None,
        }
    }

    fn live(&self) -> bool {
        self.bridge.is_some()
    }

    fn connect_live(&mut self, online: bool) {
        self.message = "Looking for a desktop player…";
        self.bridge = Some(Bridge::connect(wake, online, self.cover.is_none()));
    }

    fn position(&self, now: Instant) -> u64 {
        self.clock.at(now)
    }

    fn playing(&self, now: Instant) -> bool {
        self.clock.rate > 0.
            && (self.clock.duration == 0 || self.position(now) < self.clock.duration)
    }

    fn load(&mut self, path: &Path) -> Result<(), String> {
        let timeline = Timeline::read(path)?;
        let title = path
            .file_stem()
            .and_then(OsStr::to_str)
            .unwrap_or("Local lyrics")
            .to_owned();
        let track = self
            .playback
            .as_ref()
            .filter(|p| !p.key.is_empty())
            .map(|p| p.key.clone());
        if !self.live() {
            self.clock = Clock {
                correction: 0,
                anchor: Instant::now(),
                position: 0,
                rate: 0.,
                duration: timeline.duration,
            };
        }
        self.snap_position = Some(self.position(Instant::now()));
        self.local = Some(LocalLyrics {
            title,
            timeline,
            track,
        });

        self.error = None;
        Ok(())
    }

    fn selected_timeline(&self) -> Option<&Timeline> {
        if let Some(local) = &self.local
            && (!self.live()
                || self
                    .playback
                    .as_ref()
                    .is_some_and(|p| local.track.as_deref() == Some(&p.key)))
        {
            return Some(&local.timeline);
        }
        self.online.as_ref()
    }

    fn process_events(&mut self) -> bool {
        let mut redraw = false;
        while let Some(event) = self
            .bridge
            .as_ref()
            .and_then(|bridge| bridge.events.try_recv().ok())
        {
            // A clock-only sample usually confirms the existing projection.
            // Keep the frame clock and retained GTK layers intact in that case.
            redraw |= !matches!(event, Event::Playback(_) | Event::Artwork(..));
            match event {
                Event::Artwork(key, uri, bytes) => {
                    if self.cover.is_none()
                        && self
                            .playback
                            .as_ref()
                            .is_some_and(|playback| playback.key == key && playback.artwork == uri)
                    {
                        self.artwork = view::Cover::decode(&bytes);
                        redraw = true;
                    }
                }
                Event::Playback(playback) => redraw |= self.update_playback(playback),
                Event::Disconnected => {
                    self.playback = None;
                    self.artwork = None;
                    self.online = None;
                    self.clock.rate = 0.;
                    self.clock.correction = 0;
                    self.clock.position = 0;
                    self.clock.duration = 0;
                    self.message = "Waiting for playback";
                }
                Event::Lyrics(key, result) => {
                    if self
                        .playback
                        .as_ref()
                        .is_some_and(|playback| playback.key == key)
                    {
                        match result {
                            Ok(timeline) => {
                                if self.local.is_none() && self.mode == Mode::Aura {
                                    self.snap_position = Some(self.position(Instant::now()));
                                }
                                self.online = Some(timeline);
                            }
                            Err(message) => self.message = message,
                        }
                    }
                }
                Event::ControlFailed => {
                    self.error = Some("The player couldn’t apply that control.".into())
                }
            }
        }
        redraw
    }

    fn update_playback(&mut self, playback: Box<Playback>) -> bool {
        let changed = self
            .playback
            .as_ref()
            .is_none_or(|previous| previous.key != playback.key);
        let new_cover = self
            .playback
            .as_ref()
            .is_some_and(|old| old.artwork != playback.artwork);
        if changed || new_cover {
            self.artwork = None;
        }
        if changed {
            self.online = None;
            self.error = None;
            if !playback.key.is_empty() {
                if let Some(local) = &mut self.local {
                    if local.track.as_ref().is_some_and(|key| key != &playback.key) {
                        self.local = None;
                    } else {
                        local.track = Some(playback.key.clone());
                    }
                }
                self.message = "Finding timed lyrics…";
                if self.local.is_none()
                    && let Some(bridge) = &self.bridge
                {
                    bridge.lookup(&playback);
                }
            } else {
                self.message = "Play a song to get started.";
            }
        }

        let metadata_changed = new_cover
            || self.playback.as_ref().is_none_or(|old| {
                old.title != playback.title
                    || old.artist != playback.artist
                    || old.album != playback.album
                    || old.source != playback.source
                    || old.playing != playback.playing
                    || old.toggle != playback.toggle
                    || old.previous != playback.previous
                    || old.next != playback.next
                    || old.seek != playback.seek
            });
        let mut reported = playback.clock;
        let projected = self.position(reported.anchor);
        let drift = projected.abs_diff(reported.position);
        let continuous = !changed
            && reported.rate > 0.
            && self.clock.rate == reported.rate
            && self.clock.duration == reported.duration;
        // Ignore sub-frame jitter. Ease small corrections without replaying a
        // word, but apply seeks, track changes and transport changes immediately.
        let resync = if continuous {
            if drift > 16 && drift < 100 {
                reported.correction =
                    (i128::from(projected) - i128::from(reported.position)) as i64;
            }
            drift > 16
        } else {
            changed
                || self.clock.rate != reported.rate
                || self.clock.duration != reported.duration
                || drift != 0
        };
        if resync {
            if changed || drift >= 100 {
                self.snap_position = Some(reported.position);
            }
            self.clock = reported;
        }
        self.playback = Some(playback);
        resync || metadata_changed
    }

    fn enabled(&self, action: Action) -> bool {
        if action == Action::Artwork {
            return self.mode != Mode::Poster;
        }
        if !self.live() {
            return true;
        }
        match action {
            Action::Toggle => self.playback.as_ref().is_some_and(|p| p.toggle),
            Action::Prev => self.playback.as_ref().is_some_and(|p| p.previous),
            Action::Next => self.playback.as_ref().is_some_and(|p| p.next),
            Action::Seek => self.playback.as_ref().is_some_and(|p| p.seek),
            _ => true,
        }
    }

    fn control(&mut self, action: Action, seek: Option<u64>) {
        if !self.enabled(action) {
            return;
        }
        self.error = None;
        let now = Instant::now();
        if let (Some(bridge), Some(playback)) = (&self.bridge, &self.playback) {
            let command = match action {
                Action::Toggle => Control::Toggle,
                Action::Prev => Control::Previous,
                Action::Next => Control::Next,
                Action::Seek => Control::Seek(seek.unwrap_or(0)),
                _ => return,
            };
            if !bridge.command(playback, command) {
                self.error = Some("Player busy. Try again shortly.".into());
            }
        } else if !self.live() {
            let position = self.position(now);
            let playing = self.playing(now);
            match action {
                Action::Toggle => {
                    self.clock.position = if position == self.clock.duration {
                        0
                    } else {
                        position
                    };
                    self.clock.rate = if playing { 0. } else { 1. };
                }
                Action::Seek => self.clock.position = seek.unwrap_or(0).min(self.clock.duration),
                Action::Prev | Action::Next => {
                    let Some(timeline) = self.selected_timeline() else {
                        return;
                    };
                    self.clock.position = if action == Action::Prev {
                        let threshold = position.saturating_sub(1000);
                        timeline
                            .lines
                            .iter()
                            .rev()
                            .find(|line| line.start < threshold && !line.text.is_empty())
                            .map_or(0, |line| line.start)
                    } else {
                        timeline
                            .lines
                            .iter()
                            .find(|line| line.start > position && !line.text.is_empty())
                            .map_or(self.clock.duration, |line| line.start)
                    };
                }
                _ => {}
            }
            if position.abs_diff(self.clock.position) > 240 {
                self.snap_position = Some(self.clock.position);
            }
            self.clock.anchor = now;
        }
    }

    fn scene_progress(&self, now: Instant) -> f64 {
        let target = if self.mode.immersive() { 1. } else { 0. };
        if self.reduced || self.scene_from == target {
            return target;
        }
        let t = (now
            .saturating_duration_since(self.scene_changed)
            .as_secs_f64()
            / SCENE_ANIMATION.as_secs_f64())
        .min(1.);
        self.scene_from + (target - self.scene_from) * (t * t * (3. - 2. * t))
    }

    fn tab_position(&self, now: Instant) -> f64 {
        let target = self.mode.tab_index();
        let t = now
            .saturating_duration_since(self.scene_changed)
            .as_secs_f64()
            / 0.21;
        if self.reduced || t >= 1. {
            return target;
        }
        target + (self.tab_from - target) * (1. - t).powi(3)
    }

    fn show_scene(&mut self, mode: Mode, now: Instant) {
        if self.mode == mode {
            return;
        }
        self.tab_from = self.tab_position(now);
        self.scene_from = self.scene_progress(now);
        self.scene_changed = now;

        if matches!(self.mode, Mode::Space | Mode::Aura | Mode::Constellation) {
            if let Some(local) = &mut self.local {
                local.timeline.clear_style_cues();
            }
            if let Some(online) = &mut self.online {
                online.clear_style_cues();
            }
        }
        if let Some(i) = self.mode.background_slot() {
            self.backgrounds[i] = self.appearance.background;
        }
        self.appearance.background = mode
            .background_slot()
            .map_or(Background::Album, |i| self.backgrounds[i]);
        self.mode = mode;
        if mode == Mode::Aura {
            self.snap_position = Some(self.position(now));
        }
    }

    fn frame(&self, now: Instant, fullscreen: bool) -> Frame<'_> {
        let playing = self.playing(now);
        let (title, artist, album, source) = if self.live() {
            self.playback.as_ref().filter(|p| !p.key.is_empty()).map_or(
                (
                    "Waiting for playback",
                    "Desktop player",
                    "",
                    "Desktop audio",
                ),
                |p| {
                    (
                        p.title.as_str(),
                        p.artist.as_str(),
                        p.album.as_str(),
                        p.source.as_str(),
                    )
                },
            )
        } else if let Some(local) = &self.local {
            (
                local.title.as_str(),
                "Manual lyric playback",
                "",
                "Offline • LRC file",
            )
        } else {
            ("Waiting for playback", "", "", "")
        };
        let timeline = self.selected_timeline();
        Frame {
            artwork: self.cover.as_ref().or(self.artwork.as_ref()),
            mode: self.mode,
            appearance: Appearance {
                font: match (self.mode, self.appearance.font) {
                    (Mode::Constellation, view::LyricFont::Default) => view::LyricFont::NewYork,
                    (_, font) => font,
                },
                ..self.appearance
            },
            header_visibility: self.header.visibility(now, self.reduced),
            dock_visibility: self.dock.visibility(now, self.reduced),
            scene_progress: self.scene_progress(now),
            live: self.live(),
            fullscreen,
            playing,
            title,
            artist,
            album,
            source,
            tab_position: self.tab_position(now),
            message: self.error.as_deref().unwrap_or(self.message),
            notice: self.error.as_deref(),
            timeline,
            position: self.position(now),
            duration: self.clock.duration,
            hover: self.hover,
            pressed: self.pressed,
            focus: self.focus.filter(|&action| self.enabled(action)),
            reduced: self.reduced,
            snap_position: self.snap_position,

            toggle: self.enabled(Action::Toggle),
            previous: self.enabled(Action::Prev),
            next: self.enabled(Action::Next),
            seek: self.enabled(Action::Seek),
        }
    }

    fn background_interval(&self) -> Option<u64> {
        if self.reduced {
            return None;
        }
        if self.mode == Mode::Pulse && self.selected_timeline().is_some() {
            return Some(self.mode.frame_ms());
        }
        if self.mode == Mode::Space || self.mode.aura_background(self.appearance.background) {
            return Some(view::GLOW_FRAME_MS);
        }
        (self.mode.background_slot().is_some() && self.appearance.background == Background::Liquid)
            .then_some(view::LIQUID_FRAME_MS)
    }

    fn background_frame(&self, now: Instant) -> Option<u64> {
        let pos = self.position(now);
        if self.mode == Mode::Ink {
            // GTK retains the vignette until a cue changes the paper color.
            return Some(u64::from(view::ink_dark(
                self.selected_timeline()?,
                pos,
                self.reduced,
            )));
        }
        self.background_interval()
            .filter(|_| self.playing(now))
            .map(|ms| pos / ms)
    }

    fn lyric_visual(&self, now: Instant) -> Option<LyricVisual> {
        if !self.mode.immersive() {
            return None;
        }
        let position = self.position(now);
        let timeline = self.selected_timeline()?;
        if matches!(self.mode, Mode::Ink | Mode::Pulse) {
            let cue = timeline.at(position);
            let beats = cue.map_or(&[][..], |(_, line)| line.word_beats());
            let count = beats.partition_point(|b| b.at <= position);
            let moving = !self.reduced
                && cue.is_some_and(|(_, line)| {
                    if self.mode == Mode::Pulse {
                        view::pulse_moving(beats, count, position, line.end)
                    } else {
                        count > 0
                            && position - beats[count - 1].at
                                < view::ink_enter_ms(beats, count - 1, line.end)
                    }
                });
            return Some(LyricVisual {
                index: cue.map_or(usize::MAX, |(i, _)| i),
                word: Some(count),
                line_motion: moving.then_some(position / self.mode.frame_ms()),
            });
        }
        if matches!(self.mode, Mode::Orbit | Mode::Space) {
            let cue = timeline.at(position);
            return Some(LyricVisual {
                index: cue.map_or(usize::MAX, |(i, _)| i),
                word: cue.map(|(_, line)| line.word_beats().partition_point(|b| b.at <= position)),
                line_motion: (!self.reduced).then_some(position / self.mode.frame_ms()),
            });
        }
        if self.mode == Mode::Aura {
            let tokens = timeline.aura_tokens();
            let count = AuraToken::active(tokens, position);
            let (cursor, stretch) =
                AuraToken::motion(tokens, count, position, self.reduced, self.snap_position);
            let moving = count > 0 && (stretch > 0. || cursor < (count - 1) as f64);
            return Some(LyricVisual {
                index: count,
                word: None,
                line_motion: moving.then_some(position / self.mode.frame_ms()),
            });
        }
        if matches!(self.mode, Mode::Poster | Mode::Pop) {
            let (index, line) = timeline.at(position)?;
            let beats = line.word_beats();
            let count = beats.partition_point(|beat| beat.at <= position);
            let moving = !self.reduced && count > 0 && {
                let elapsed = position - beats[count - 1].at;
                if self.mode == Mode::Pop {
                    let (enter, fade) = view::pop_windows(beats, count - 1, line.end);
                    elapsed < enter || position >= fade
                } else {
                    elapsed < view::poster_accent_ms(beats, count - 1)
                }
            };
            return Some(LyricVisual {
                index,
                word: Some(count),
                line_motion: moving.then_some(position / self.mode.frame_ms()),
            });
        }
        let stars = timeline.stars();
        let count = stars.partition_point(|cue| cue.at <= position);
        let latest = stars[..count].last();
        let moving = !self.reduced && latest.is_some_and(|cue| position - cue.at < view::STAR_MS);
        Some(LyricVisual {
            index: latest.map_or(usize::MAX, |cue| cue.line),
            line_motion: moving.then_some(position / self.mode.frame_ms()),
            word: latest.map(|cue| cue.word + 1),
        })
    }

    fn next_redraw(&self, now: Instant, progress_visible: bool) -> Option<u32> {
        if !self.playing(now) {
            return None;
        }
        let position = self.position(now);
        let timeline = self
            .mode
            .immersive()
            .then(|| self.selected_timeline())
            .flatten();
        let mut delay = if progress_visible { 125 } else { 1000 };
        // Use a single deadline for the selected style. Word cues below can
        // preempt the animation cadence, even for very fast passages.
        if let Some(interval) = self.background_interval() {
            delay = delay.min(interval - position % interval);
        }
        if self
            .lyric_visual(now)
            .is_some_and(|v| v.line_motion.is_some())
        {
            let interval = self.mode.frame_ms();
            delay = delay.min(interval - position % interval);
        }
        if let Some(timeline) = timeline
            && self.mode == Mode::Aura
        {
            let tokens = timeline.aura_tokens();
            if let Some(next) = tokens.get(AuraToken::active(tokens, position)) {
                delay = delay.min(next.at.ceil() as u64 - position);
            }
        } else if let Some(timeline) = timeline
            && self.mode == Mode::Constellation
        {
            let stars = timeline.stars();
            if let Some(next) = stars.get(stars.partition_point(|cue| cue.at <= position)) {
                delay = delay.min(next.at - position);
            }
        } else if let Some(timeline) = timeline {
            let upcoming = timeline
                .lines
                .partition_point(|line| line.start <= position);
            if let Some(next) = timeline.lines.get(upcoming) {
                delay = delay.min(next.start - position);
            }
            if let Some((_, line)) = timeline.at(position) {
                delay = delay.min(line.end - position);
                let beats = line.word_beats();
                let word = beats.partition_point(|word| word.at <= position);
                if let Some(next) = beats.get(word) {
                    delay = delay.min(next.at - position);
                }
                if self.mode == Mode::Pop && !self.reduced && word > 0 {
                    let (_, fade) = view::pop_windows(beats, word - 1, line.end);
                    if fade > position {
                        delay = delay.min(fade - position);
                    }
                }
                if let Some(active) = line.word_at(position) {
                    delay = delay.min(active.end - position);
                }
            }
        }
        if self.clock.duration > position {
            delay = delay.min(self.clock.duration - position);
        }
        let delay = self.clock.delay_ms(now, delay);
        Some(delay.max(1))
    }
}

struct App {
    state: State,
    renderer: Renderer,
    window: Handle,
    area: Handle,
    chrome: Handle,
    rim: [Handle; 4],
    trail: Handle,
    lyrics: Handle,
    progress: Handle,
    header_layer: Handle,
    last_tab: f64,
    menu_allocated: bool,
    was_playing: bool,
    last_lyric: Option<LyricVisual>,
    last_progress: Instant,
    scrub_position: Option<u64>,
    last_dock_visibility: f64,
    last_header_visibility: f64,
    was_fullscreen: bool,
    last_scene_progress: f64,
    last_background_frame: Option<u64>,
    main_loop: Handle,
    timer: u32,
    release_timer: u32,
    tick: u32,
    lyric_time: Instant,
    visible: bool,
    dialog: Handle,
}

thread_local! { static APP: RefCell<Option<App>> = const { RefCell::new(None) }; }

fn with_app<T>(action: impl FnOnce(&mut App) -> T) -> Option<T> {
    APP.with_borrow_mut(|app| app.as_mut().map(action))
}

impl App {
    fn schedule_buffer_release(&mut self) {
        unsafe {
            if self.release_timer != 0 {
                g_source_remove(self.release_timer);
            }
            // Let GTK replace old snapshots and wait out any resize or
            // style transition before releasing temporary pixel buffers.
            self.release_timer = g_timeout_add(650, release_buffers, ptr::null_mut());
        }
    }

    fn repaint(&mut self) {
        let now = Instant::now();
        let playing = self.state.playing(now);
        if self.was_playing && !playing {
            self.schedule_buffer_release();
        }
        self.was_playing = playing;
        unsafe {
            gtk_widget_queue_draw(self.chrome);
        }
        self.repaint_motion(now, true);
    }

    fn input_geometry(&self, width: i32, height: i32) -> Geometry {
        let now = Instant::now();
        Geometry::new(width, height, self.state.appearance.menu_open)
            .with_dock(self.state.dock.visibility(now, self.state.reduced))
            .with_scene(self.state.scene_progress(now))
            .for_mode(self.state.mode)
            .with_header(
                self.state.header.visibility(now, self.state.reduced),
                self.state.scene_progress(now),
                self.fullscreen(),
            )
    }

    fn repaint_motion(&mut self, now: Instant, force: bool) {
        let scene_progress = self.state.scene_progress(now);
        let redraw_scene = scene_progress != self.last_scene_progress;
        self.last_scene_progress = scene_progress;
        let scene_target = if self.state.mode.immersive() { 1. } else { 0. };
        let scene_moving = scene_progress != scene_target;
        let fullscreen = self.fullscreen();
        if fullscreen != self.was_fullscreen {
            self.was_fullscreen = fullscreen;
            self.state.reveal_bars(now);
        }
        let active = [self.state.focus, self.state.pressed];
        let reduced = self.state.reduced;
        let tab = self.state.tab_position(now);
        let header = &mut self.state.header;
        let dock = &mut self.state.dock;
        header.update(
            now,
            self.state.appearance.menu_open
                || active.into_iter().flatten().any(|a| !a.is_playback()),
            reduced,
        );
        dock.update(
            now,
            active.into_iter().flatten().any(Action::is_playback),
            reduced,
        );
        let sliding = !reduced && (header.sliding(now) || dock.sliding(now));
        let top = header.visibility(now, reduced);
        let tab_moving = tab != self.state.mode.tab_index();
        let redraw_header = top != self.last_header_visibility || tab != self.last_tab;
        self.last_tab = tab;
        if self.menu_allocated != self.state.appearance.menu_open {
            self.menu_allocated = self.state.appearance.menu_open;
            unsafe {
                gtk_widget_queue_allocate(self.area);
            }
        }
        self.last_header_visibility = top;
        let visibility = dock.visibility(now, reduced);
        let redraw_dock = visibility != self.last_dock_visibility;
        self.last_dock_visibility = visibility;
        let dock_delay = [header.hide_after, dock.hide_after]
            .into_iter()
            .filter(|&deadline| deadline > now)
            .min()
            .map(|deadline| (deadline - now).as_millis().max(1) as u32);
        let progress_visible = visibility > 0.;
        let lyric = self.state.lyric_visual(now);
        if self.state.mode == Mode::Aura
            && let (Some(snap), Some(timeline), Some(visual)) = (
                self.state.snap_position,
                self.state.selected_timeline(),
                lyric,
            )
            && AuraToken::active(timeline.aura_tokens(), snap) != visual.index
        {
            self.state.snap_position = None;
        }
        if self.visible {
            let background_frame = self.state.background_frame(now);
            let redraw_background =
                background_frame.is_some() && background_frame != self.last_background_frame;
            self.last_background_frame = background_frame;
            let fullscreen_space = self.state.mode == Mode::Space && self.fullscreen();
            let lyric_changed = lyric != self.last_lyric;
            if force || redraw_header || redraw_scene {
                unsafe {
                    gtk_widget_queue_draw(self.header_layer);
                }
            }
            let pulse = self.state.mode == Mode::Pulse && self.state.selected_timeline().is_some();
            if force || (pulse && redraw_background) {
                for edge in self.rim {
                    unsafe {
                        if force {
                            gtk_widget_set_visible(edge, i32::from(pulse));
                        }
                        if pulse {
                            gtk_widget_queue_draw(edge);
                        }
                    }
                }
            }
            if redraw_scene || (!pulse && redraw_background) || (fullscreen_space && lyric_changed)
            {
                unsafe {
                    gtk_widget_queue_draw(self.chrome);
                }
            }
            let cue = |l: Option<LyricVisual>| l.map(|v| (v.index, v.word));
            if force
                || redraw_scene
                || (self.state.mode == Mode::Constellation && cue(lyric) != cue(self.last_lyric))
            {
                unsafe { gtk_widget_queue_draw(self.trail) };
            }
            if force || redraw_scene || lyric_changed {
                self.lyric_time = now;
                self.last_lyric = lyric;
                // Clear the old overlay on a mode or fullscreen change.
                // During fullscreen playback only the combined scene moves.
                if !fullscreen_space || force || redraw_scene {
                    unsafe {
                        gtk_widget_queue_draw(self.lyrics);
                    }
                }
            }
            if force
                || redraw_dock
                || redraw_scene
                || (progress_visible
                    && now
                        .saturating_duration_since(self.last_progress)
                        .as_millis()
                        >= 110)
            {
                self.last_progress = now;
                unsafe {
                    gtk_widget_queue_draw(self.progress);
                }
            }
        }
        self.stop_timer();
        let animating = scene_moving || sliding || tab_moving;
        if self.visible && animating {
            if self.tick == 0 {
                self.tick = unsafe {
                    gtk_widget_add_tick_callback(self.area, animation_tick, ptr::null_mut(), None)
                };
            }
            return;
        }
        self.stop_tick();
        let delay = [dock_delay, self.state.next_redraw(now, progress_visible)]
            .into_iter()
            .flatten()
            .min();
        if let Some(delay) = delay.filter(|_| self.visible) {
            // GTK coalesces paints. Keep the timer aligned to the actual cue.
            self.timer = unsafe { g_timeout_add(delay.max(1), redraw, ptr::null_mut()) };
        }
    }

    fn layer(&self, widget: Handle) -> MotionLayer {
        if widget == self.header_layer {
            MotionLayer::Header
        } else if widget == self.trail {
            MotionLayer::Trail
        } else if widget == self.lyrics {
            MotionLayer::Lyrics
        } else if let Some(side) = self.rim.iter().position(|&edge| edge == widget) {
            MotionLayer::Rim(side)
        } else {
            MotionLayer::Progress
        }
    }

    fn stop_timer(&mut self) {
        if self.timer != 0 {
            unsafe {
                g_source_remove(self.timer);
            }
            self.timer = 0;
        }
    }

    fn stop_tick(&mut self) {
        if self.tick != 0 {
            unsafe {
                gtk_widget_remove_tick_callback(self.area, self.tick);
            }
            self.tick = 0;
        }
    }

    fn dimensions(&self) -> (i32, i32) {
        unsafe {
            (
                gtk_widget_get_width(self.area),
                gtk_widget_get_height(self.area),
            )
        }
    }

    fn fullscreen(&self) -> bool {
        unsafe { gtk_window_is_fullscreen(self.window) != 0 }
    }

    fn move_focus(&mut self, reverse: bool) {
        let (w, h) = self.dimensions();
        let geometry = Geometry::new(w, h, self.state.appearance.menu_open);
        let actions: Vec<_> = geometry
            .keyboard_order()
            .filter(|&action| self.state.enabled(action))
            .collect();
        let current = actions
            .iter()
            .position(|&action| self.state.focus == Some(action));
        let next = match (current, reverse) {
            (Some(i), true) => (i + actions.len() - 1) % actions.len(),
            (Some(i), false) => (i + 1) % actions.len(),
            (None, true) => actions.len() - 1,
            (None, false) => 0,
        };
        self.state.focus = Some(actions[next]);
        self.repaint();
    }

    fn perform(&mut self, action: Action, seek: Option<u64>) {
        let menu_was_open = self.state.appearance.menu_open;
        if action.is_playback() {
            self.state.reveal_bars(Instant::now());
        }
        match action {
            Action::Fullscreen => unsafe {
                if self.fullscreen() {
                    gtk_window_unfullscreen(self.window);
                } else {
                    gtk_window_fullscreen(self.window);
                }
            },
            Action::Open => self.open_dialog(),
            Action::Menu => self.state.appearance.menu_open = !self.state.appearance.menu_open,
            Action::Sleeve => self.state.show_scene(Mode::Sleeve, Instant::now()),
            Action::Constellation => {
                self.state.show_scene(Mode::Constellation, Instant::now());
                self.state.appearance.menu_open = false;
            }
            Action::Ink => self.state.show_scene(Mode::Ink, Instant::now()),
            Action::Pulse => self.state.show_scene(Mode::Pulse, Instant::now()),
            Action::Aura => self.state.show_scene(Mode::Aura, Instant::now()),
            Action::Orbit => self.state.show_scene(Mode::Orbit, Instant::now()),
            Action::Pop => self.state.show_scene(Mode::Pop, Instant::now()),
            Action::Poster => {
                self.state.show_scene(Mode::Poster, Instant::now());
                self.state.appearance.menu_open = false;
            }
            Action::Space => {
                self.state.show_scene(Mode::Space, Instant::now());
                self.state.appearance.menu_open = false;
            }
            Action::Background(choice) => {
                self.state.appearance.background = choice;
            }
            Action::Font(choice) => self.state.appearance.font = choice,
            Action::Artwork => {
                let mode = if self.state.mode.immersive() {
                    Mode::Sleeve
                } else {
                    Mode::Constellation
                };
                self.state.show_scene(mode, Instant::now());
            }
            _ => self.state.control(action, seek),
        }
        if !matches!(
            action,
            Action::Menu
                | Action::Background(_)
                | Action::Font(_)
                | Action::Sleeve
                | Action::Constellation
                | Action::Poster
                | Action::Space
        ) {
            self.state.appearance.menu_open = false;
        }
        if menu_was_open && !self.state.appearance.menu_open && self.state.focus.is_some() {
            self.state.focus = Some(Action::Menu);
        }
        if action.is_playback() && self.state.live() && !menu_was_open && self.state.error.is_none()
        {
            // The player confirms the new position asynchronously. Only release the button now.
            unsafe {
                gtk_widget_queue_draw(self.progress);
            }
            self.repaint_motion(Instant::now(), false);
        } else {
            self.repaint();
        }
    }

    fn open_dialog(&mut self) {
        if !self.dialog.is_null() {
            return;
        }
        unsafe {
            let dialog = gtk_file_chooser_native_new(
                c"Open timed lyrics".as_ptr(),
                self.window,
                0,
                c"Open".as_ptr(),
                c"Cancel".as_ptr(),
            );
            let filter = gtk_file_filter_new();
            gtk_file_filter_set_name(filter, c"Timed lyrics (*.lrc)".as_ptr());
            gtk_file_filter_add_suffix(filter, c"lrc".as_ptr());
            gtk_file_chooser_add_filter(dialog, filter);
            connect!(
                dialog,
                c"response",
                file_response,
                extern "C" fn(Handle, c_int, Handle)
            );
            self.dialog = dialog;
            gtk_native_dialog_show(dialog);
        }
    }
}

macro_rules! connect {
    ($widget:expr, $signal:expr, $callback:expr, $ty:ty) => {
        g_signal_connect_data(
            $widget,
            $signal.as_ptr(),
            core::mem::transmute::<$ty, unsafe extern "C" fn()>($callback),
            ptr::null_mut(),
            None,
            0,
        )
    };
}
use connect;

extern "C" fn animation_tick(_: Handle, _: Handle, _: Handle) -> c_int {
    with_app(|app| {
        let now = Instant::now();
        if app.state.playing(now) != app.was_playing {
            app.repaint();
        } else {
            app.repaint_motion(now, false);
        }
    });
    1
}

extern "C" fn redraw(_: Handle) -> c_int {
    with_app(|app| {
        app.timer = 0;
        let now = Instant::now();
        if app.state.playing(now) != app.was_playing {
            app.repaint();
        } else {
            app.repaint_motion(now, false);
        }
    });
    0
}

extern "C" fn release_buffers(_: Handle) -> c_int {
    with_app(|app| {
        app.release_timer = 0;
        // glibc otherwise holds onto the large temporary allocations from
        // decoding and rescaling album art. Never trim in the animation loop.
        #[cfg(all(target_os = "linux", target_env = "gnu"))]
        unsafe {
            malloc_trim(0);
        }
    });
    0
}

fn wake() {
    unsafe {
        g_idle_add(update, ptr::null_mut());
    }
}

extern "C" fn update(_: Handle) -> c_int {
    with_app(|app| {
        if app.state.process_events() {
            app.repaint();
        }
    });
    0
}

extern "C" fn draw_chrome(_: Handle, cr: Handle, width: c_int, height: c_int, _: Handle) {
    with_app(|app| {
        // Use the same clock sample as the Ink lyrics on a polarity change.
        let now = if app.state.mode == Mode::Ink {
            app.lyric_time
        } else {
            Instant::now()
        };
        let frame = app.state.frame(now, app.fullscreen());
        app.renderer.draw_chrome(cr, width, height, &frame);
        if app.renderer.take_resize_or_reload() {
            app.schedule_buffer_release();
        }
    });
}

extern "C" fn draw_motion(widget: Handle, cr: Handle, _: c_int, _: c_int, _: Handle) {
    with_app(|app| {
        let (width, height) = app.dimensions();
        let layer = app.layer(widget);
        let now = match layer {
            MotionLayer::Lyrics
                if matches!(
                    app.state.mode,
                    Mode::Space | Mode::Poster | Mode::Pop | Mode::Orbit | Mode::Aura | Mode::Pulse
                ) =>
            {
                Instant::now()
            }
            MotionLayer::Lyrics | MotionLayer::Trail => app.lyric_time,
            MotionLayer::Progress | MotionLayer::Header | MotionLayer::Rim(_) => Instant::now(),
        };
        let mut frame = app.state.frame(now, app.fullscreen());
        if matches!(layer, MotionLayer::Progress)
            && let Some(position) = app.scrub_position
        {
            frame.position = position;
        }
        app.renderer.draw_motion(cr, width, height, &frame, layer);
    });
}

extern "C" fn place_layer(
    overlay: Handle,
    widget: Handle,
    allocation: *mut Allocation,
    _: Handle,
) -> c_int {
    with_app(|app| unsafe {
        let geometry = Geometry::new(
            gtk_widget_get_width(overlay),
            gtk_widget_get_height(overlay),
            app.state.appearance.menu_open,
        );
        *allocation = geometry.allocation(app.layer(widget));
    })
    .map_or(0, |_| 1)
}

extern "C" fn close(_: Handle, _: Handle) -> c_int {
    with_app(|app| unsafe {
        g_main_loop_quit(app.main_loop);
    });
    1
}

extern "C" fn fullscreen_changed(_: Handle, _: Handle, _: Handle) {
    with_app(App::repaint);
}

extern "C" fn surface_state(surface: Handle, _: Handle, _: Handle) {
    with_app(|app| {
        app.visible = unsafe { gdk_toplevel_get_state(surface) & 1 == 0 };
        if app.visible {
            app.repaint();
        } else {
            app.stop_timer();
            app.stop_tick();
            app.schedule_buffer_release();
        }
    });
}

extern "C" fn file_response(dialog: Handle, response: c_int, _: Handle) {
    let path = unsafe {
        if response == -3 {
            let file = gtk_file_chooser_get_file(dialog);
            if file.is_null() {
                None
            } else {
                let raw = g_file_get_path(file);
                g_object_unref(file);
                if raw.is_null() {
                    None
                } else {
                    let name = CStr::from_ptr(raw);
                    #[cfg(unix)]
                    let path = PathBuf::from(OsStr::from_bytes(name.to_bytes()));
                    #[cfg(windows)]
                    let path = PathBuf::from(name.to_string_lossy().as_ref());
                    g_free(raw.cast());
                    Some(path)
                }
            }
        } else {
            None
        }
    };
    with_app(|app| {
        app.dialog = ptr::null_mut();
        if let Some(path) = path
            && let Err(error) = app.state.load(&path)
        {
            eprintln!("{error}");
            app.state.error = Some(error);
        }
        app.repaint();
    });
    unsafe {
        gtk_native_dialog_destroy(dialog);
        g_object_unref(dialog);
    }
}

extern "C" fn clicked(_: Handle, _: c_int, x: f64, y: f64, _: Handle) {
    let window_action = with_app(|app| {
        let (w, h) = app.dimensions();
        let geometry = app.input_geometry(w, h);
        let pressed = app.state.pressed.take();
        app.scrub_position = None;
        if pressed == Some(Action::Seek) {
            let seek = (geometry.seek_fraction(x) * app.state.clock.duration as f64) as u64;
            app.perform(Action::Seek, Some(seek));
            return None;
        }
        let Some(action) = geometry
            .hit(x, y)
            .filter(|&action| pressed == Some(action) && app.state.enabled(action))
        else {
            app.state.appearance.menu_open = false;
            app.repaint();
            return None;
        };
        if matches!(action, Action::Close | Action::Minimize) {
            app.repaint();
            return Some((action, app.window));
        }
        app.perform(action, None);
        None
    })
    .flatten();
    apply_window_action(window_action);
}

fn apply_window_action(action: Option<(Action, Handle)>) {
    if let Some((action, window)) = action {
        unsafe {
            if action == Action::Close {
                gtk_window_close(window);
            } else {
                gtk_window_minimize(window);
            }
        }
    }
}

extern "C" fn cancel_press(_: Handle, _: Handle, _: Handle) {
    with_app(|app| {
        app.scrub_position = None;
        if app.state.pressed.take().is_some() {
            app.repaint();
        }
    });
}

extern "C" fn pressed(gesture: Handle, _: c_int, x: f64, y: f64, _: Handle) {
    with_app(|app| {
        let (width, height) = app.dimensions();
        let hit = app.input_geometry(width, height).hit(x, y);
        let old_focus = app.state.focus.take();
        app.state.pressed = hit.filter(|&action| app.state.enabled(action));
        if app.state.pressed == Some(Action::Seek) {
            app.scrub_position = Some(
                (app.input_geometry(width, height).seek_fraction(x)
                    * app.state.clock.duration as f64) as u64,
            );
        }
        if app.state.pressed.is_some() {
            app.state.hover = app.state.pressed;
        }
        if old_focus.is_some() || app.state.pressed == Some(Action::Artwork) {
            app.repaint();
        } else if let Some(action) = app.state.pressed {
            unsafe {
                gtk_widget_queue_draw(if action.is_playback() {
                    app.progress
                } else {
                    app.header_layer
                });
            }
            app.repaint_motion(Instant::now(), false);
        }
        if app.fullscreen() || hit.is_some() {
            return;
        }
        let horizontal = if x < 7. {
            -1
        } else if x > f64::from(width) - 7. {
            1
        } else {
            0
        };
        let vertical = if y < 7. {
            -1
        } else if y > f64::from(height) - 7. {
            1
        } else {
            0
        };
        unsafe {
            let event = gtk_event_controller_get_current_event(gesture);
            if event.is_null() {
                return;
            }
            let surface = gtk_native_get_surface(gtk_widget_get_native(app.window));
            let device = gdk_event_get_device(event);
            let time = gdk_event_get_time(event);
            if horizontal != 0 || vertical != 0 {
                // GdkSurfaceEdge lists the perimeter in row order, skipping the center.
                let index = (vertical + 1) * 3 + horizontal + 1;
                let edge = if index > 4 { index - 1 } else { index };
                gdk_toplevel_begin_resize(surface, edge, device, 1, x, y, time);
            } else if y < TITLE_BAR_HEIGHT {
                gdk_toplevel_begin_move(surface, device, 1, x, y, time);
            }
        }
    });
}

extern "C" fn motion(_: Handle, x: f64, y: f64, _: Handle) {
    with_app(|app| {
        let (w, h) = app.dimensions();
        // Preview locally while dragging. Dispatch just one seek on release.
        if app.state.pressed == Some(Action::Seek) && x >= 0. {
            app.scrub_position = Some(
                (app.input_geometry(w, h).seek_fraction(x) * app.state.clock.duration as f64)
                    as u64,
            );
            unsafe {
                gtk_widget_queue_draw(app.progress);
            }
        }
        let at_edge = app.state.reveal_at_edge(x, y, w, h, Instant::now());
        let hover = app
            .input_geometry(w, h)
            .hit(x, y)
            .filter(|&action| app.state.enabled(action));
        let hover_changed = hover != app.state.hover;
        if hover_changed {
            app.state.hover = hover;
            unsafe {
                gtk_widget_set_cursor_from_name(
                    app.area,
                    if hover.is_some() {
                        c"pointer".as_ptr()
                    } else {
                        ptr::null()
                    },
                );
            }
        }
        if at_edge || hover_changed {
            if hover_changed {
                unsafe {
                    gtk_widget_queue_draw(app.header_layer);
                    gtk_widget_queue_draw(app.progress);
                    if app.state.mode == Mode::Sleeve {
                        gtk_widget_queue_draw(app.chrome);
                    }
                }
            }
            app.repaint_motion(Instant::now(), false);
        }
    });
}

extern "C" fn leave(_: Handle, _: Handle) {
    motion(ptr::null_mut(), -1., -1., ptr::null_mut());
}

extern "C" fn key(_: Handle, value: c_uint, _: c_uint, modifiers: c_uint, _: Handle) -> c_int {
    let (handled, window_action) = with_app(|app| {
        let action = match value {
            0xFF09 | 0xFE20 if modifiers & (4 | 8) == 0 => {
                app.move_focus(value == 0xFE20 || modifiers & 1 != 0);
                return (1, None);
            }
            0xFF0D | 0xFF8D => match app.state.focus.filter(|&action| app.state.enabled(action)) {
                Some(Action::Seek) | None => return (0, None),
                Some(action @ (Action::Close | Action::Minimize)) => {
                    return (1, Some((action, app.window)));
                }
                Some(action) => action,
            },
            0x20 => Action::Toggle,
            0xFFC8 | 0x66 | 0x46 => Action::Fullscreen,
            0xFF1B if app.state.appearance.menu_open => Action::Menu,
            0xFF1B if app.fullscreen() => Action::Fullscreen,
            0x6F | 0x4F if modifiers & 4 != 0 => Action::Open,
            0x6d | 0x4d => Action::Menu,
            0xFF51 if modifiers & 4 != 0 => Action::Prev,
            0xFF53 if modifiers & 4 != 0 => Action::Next,
            0xFF50 => {
                app.perform(Action::Seek, Some(0));
                return (1, None);
            }
            0xFF51 | 0xFF53 => {
                let position = app.state.position(Instant::now());
                let seek = if value == 0xFF51 {
                    position.saturating_sub(5000)
                } else {
                    position.saturating_add(5000).min(app.state.clock.duration)
                };
                app.perform(Action::Seek, Some(seek));
                return (1, None);
            }
            _ => return (0, None),
        };
        app.perform(action, None);
        (1, None)
    })
    .unwrap_or((0, None));
    apply_window_action(window_action);
    handled
}

fn run(state: State) -> Result<(), String> {
    unsafe {
        g_set_prgname(c"noctave".as_ptr());
        g_set_application_name(c"Noctave".as_ptr());
        if gtk_init_check() == 0 {
            return Err(
                "Couldn’t open a desktop display. Run Noctave from your desktop session.".into(),
            );
        }
        let window = gtk_window_new();
        let area = gtk_overlay_new();
        let chrome = gtk_drawing_area_new();
        // Thin retained overlays avoid invalidating an entire desktop-sized
        // drawing area just to move a few pixels of light around its edges.
        let rim = std::array::from_fn(|_| gtk_drawing_area_new());
        let trail = gtk_drawing_area_new();
        let lyrics = gtk_drawing_area_new();
        let progress = gtk_drawing_area_new();
        let header_layer = gtk_drawing_area_new();
        let main_loop = g_main_loop_new(ptr::null_mut(), 0);
        gtk_window_set_title(window, c"Noctave".as_ptr());
        gtk_window_set_icon_name(window, c"noctave".as_ptr());
        gtk_window_set_default_size(window, WIDTH, HEIGHT);
        gtk_window_set_decorated(window, 0);
        gtk_widget_set_size_request(area, MIN_WIDTH, MIN_HEIGHT);
        gtk_window_set_child(window, area);
        gtk_overlay_set_child(area, chrome);
        gtk_drawing_area_set_draw_func(chrome, draw_chrome, ptr::null_mut(), None);
        for layer in rim
            .into_iter()
            .chain([trail, lyrics, progress, header_layer])
        {
            gtk_drawing_area_set_draw_func(layer, draw_motion, ptr::null_mut(), None);
            gtk_widget_set_can_target(layer, 0);
            gtk_overlay_add_overlay(area, layer);
        }
        connect!(
            area,
            c"get-child-position",
            place_layer,
            extern "C" fn(Handle, Handle, *mut Allocation, Handle) -> c_int
        );
        connect!(
            window,
            c"notify::fullscreened",
            fullscreen_changed,
            extern "C" fn(Handle, Handle, Handle)
        );
        connect!(
            window,
            c"close-request",
            close,
            extern "C" fn(Handle, Handle) -> c_int
        );

        let click = gtk_gesture_click_new();
        connect!(
            click,
            c"pressed",
            pressed,
            extern "C" fn(Handle, c_int, f64, f64, Handle)
        );
        connect!(
            click,
            c"released",
            clicked,
            extern "C" fn(Handle, c_int, f64, f64, Handle)
        );
        connect!(
            click,
            c"cancel",
            cancel_press,
            extern "C" fn(Handle, Handle, Handle)
        );
        gtk_widget_add_controller(area, click);
        let pointer = gtk_event_controller_motion_new();
        connect!(
            pointer,
            c"motion",
            motion,
            extern "C" fn(Handle, f64, f64, Handle)
        );
        connect!(
            pointer,
            c"enter",
            motion,
            extern "C" fn(Handle, f64, f64, Handle)
        );
        connect!(pointer, c"leave", leave, extern "C" fn(Handle, Handle));
        gtk_widget_add_controller(area, pointer);
        let keys = gtk_event_controller_key_new();
        connect!(
            keys,
            c"key-pressed",
            key,
            extern "C" fn(Handle, c_uint, c_uint, c_uint, Handle) -> c_int
        );
        gtk_widget_add_controller(window, keys);

        APP.set(Some(App {
            state,
            renderer: Renderer::new(),
            window,
            area,
            chrome,
            rim,
            trail,
            lyrics,
            progress,
            header_layer,
            last_tab: 0.,
            menu_allocated: false,
            was_playing: false,
            last_lyric: None,
            last_progress: Instant::now(),
            scrub_position: None,
            last_dock_visibility: 0.,
            last_header_visibility: 1.,
            was_fullscreen: false,
            last_scene_progress: 0.,
            last_background_frame: None,
            main_loop,
            timer: 0,
            release_timer: 0,
            tick: 0,
            lyric_time: Instant::now(),
            visible: true,
            dialog: ptr::null_mut(),
        }));
        gtk_window_present(window);
        let surface = gtk_native_get_surface(gtk_widget_get_native(window));
        if !surface.is_null() {
            connect!(
                surface,
                c"notify::state",
                surface_state,
                extern "C" fn(Handle, Handle, Handle)
            );
        }
        with_app(App::repaint);
        g_main_loop_run(main_loop);
        if let Some(mut app) = APP.take() {
            app.stop_timer();
            app.stop_tick();
            if app.release_timer != 0 {
                g_source_remove(app.release_timer);
            }
        }
        g_main_loop_unref(main_loop);
    }
    Ok(())
}

fn launch() -> Result<(), String> {
    let mut args = std::env::args_os().skip(1);
    let mut online = true;
    let mut live = None;
    let mut reduced = false;
    let mut mode = Mode::default();
    let mut local = None;
    let mut snapshot = None;
    let mut cover = None;
    while let Some(arg) = args.next() {
        match arg.to_str() {
            Some("--live") => live = Some(true),
            Some("--reduce-motion") => reduced = true,
            Some("--constellation") => mode = Mode::Constellation,
            Some("--aura" | "--voxel" | "--stack") => mode = Mode::Aura,
            Some("--ink") => mode = Mode::Ink,
            Some("--pulse") => mode = Mode::Pulse,
            Some("--orbit") => mode = Mode::Orbit,
            Some("--pop") => mode = Mode::Pop,
            Some("--poster") => mode = Mode::Poster,
            Some("--space") => mode = Mode::Space,
            Some("--offline") => online = false,
            Some("--lrc") => {
                local = Some(PathBuf::from(
                    args.next().ok_or("--lrc needs a file path.")?,
                ))
            }
            Some("--cover") => {
                cover = Some(PathBuf::from(
                    args.next().ok_or("--cover needs an image path.")?,
                ));
            }
            Some("--snapshot") => {
                snapshot = Some(args.next().ok_or("--snapshot needs a PNG path.")?)
            }
            Some("--help" | "-h") => {
                println!(
                    "Noctave — kinetic lyrics for Windows and Linux\n\nUsage: noctave [--live] [--offline] [--lrc FILE] [--cover IMAGE] [--constellation | --space | --poster | --pop | --orbit | --aura | --ink | --pulse] [--reduce-motion]\n       noctave --snapshot FILE.png [--constellation | --space | --poster | --pop | --orbit | --aura | --ink | --pulse]\n\nSpace  Play/pause     ←/→  Seek 5 seconds     F11  Fullscreen\nCtrl+←/→  Previous/next     Home  Seek to start\nCtrl+O Open LRC       M    Appearance menu"
                );
                return Ok(());
            }
            _ => {
                return Err(format!(
                    "Unknown option {}. Try --help.",
                    arg.to_string_lossy()
                ));
            }
        }
    }
    view::register_lyric_fonts();
    let mut state = State::new(reduced);
    state.show_scene(mode, Instant::now());
    state.scene_from = f64::from(mode.immersive());
    state.tab_from = mode.tab_index();
    if let Some(path) = cover {
        use std::io::Read;
        let mut bytes = Vec::new();
        std::fs::File::open(&path)
            .and_then(|file| {
                file.take(view::MAX_COVER as u64 + 1)
                    .read_to_end(&mut bytes)
            })
            .map_err(|err| format!("Cannot read {}: {err}", path.display()))?;
        if bytes.len() > view::MAX_COVER {
            return Err("Cover exceeds 15 MiB.".into());
        }
        state.cover = Some(
            view::Cover::decode(&bytes)
                .ok_or_else(|| format!("Cannot decode cover image {}.", path.display()))?,
        );
    }
    if let Some(path) = snapshot {
        #[cfg(unix)]
        let bytes = path.as_bytes();
        #[cfg(windows)]
        let bytes = path.to_str().ok_or("Invalid snapshot path.")?.as_bytes();
        let path = CString::new(bytes).map_err(|_| "Invalid snapshot path.")?;
        if let Some(path) = local {
            state.load(&path)?;
        } else {
            let timeline = Timeline::demo();
            state.clock.duration = timeline.duration;
            state.clock.rate = 1.;
            state.local = Some(LocalLyrics {
                title: "Afterglow".into(),
                timeline,
                track: None,
            });
            state.clock.position = if mode.immersive() { 19400 } else { 9200 };
        }
        let mut frame = state.frame(state.clock.anchor, false);
        frame.dock_visibility = 1.;
        return Renderer::new()
            .png(&path, WIDTH, HEIGHT, &frame)
            .then_some(())
            .ok_or_else(|| "Couldn’t write the snapshot.".into());
    }
    // Set the renderer before starting GTK or any bridge worker. An explicit
    // GSK_RENDERER setting still takes precedence.
    unsafe {
        g_setenv(c"GSK_RENDERER".as_ptr(), c"cairo".as_ptr(), 0);
    }
    if live.unwrap_or(local.is_none()) {
        state.connect_live(online);
    }
    if let Some(path) = local {
        state.load(&path)?;
    }
    run(state)
}

fn main() -> std::process::ExitCode {
    match launch() {
        Ok(()) => std::process::ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("Noctave: {error}");
            std::process::ExitCode::FAILURE
        }
    }
}

#[cfg(test)]
mod style_tests {
    use super::*;
    use crate::timeline::Line;

    #[test]
    fn every_lyric_style_tracks_the_same_phrase_and_seek_boundaries() {
        let mut state = State::new(true);
        state.online = Timeline::parse("[00:00]<00:00>one two <00:01>three", Some(2000));
        state.clock.duration = 2000;
        state.clock.rate = 1.25;
        let base = state.clock.anchor;
        let at = |ms| base + std::time::Duration::from_millis(ms);
        for mode in [
            Mode::Poster,
            Mode::Constellation,
            Mode::Space,
            Mode::Pop,
            Mode::Orbit,
            Mode::Aura,
            Mode::Ink,
            Mode::Pulse,
        ] {
            state.show_scene(mode, base);
            assert_eq!(state.next_redraw(at(396), false), Some(4));
            for (ms, expected) in [(399, 1), (400, 2), (800, 3), (400, 2), (0, 1)] {
                let cue = state.lyric_visual(at(ms)).unwrap();
                assert_eq!(
                    cue.word.unwrap_or(cue.index),
                    expected,
                    "style {} at {ms}",
                    mode.tab_index()
                );
            }
        }
    }

    #[test]
    fn tab_switch_continues_from_current_pill_position() {
        let mut state = State::new(false);
        let start = state.clock.anchor;
        state.show_scene(Mode::Aura, start);
        let midway = start + std::time::Duration::from_millis(70);
        let position = state.tab_position(midway);
        assert!(position > 0. && position < Mode::Aura.tab_index());
        state.show_scene(Mode::Poster, midway);
        assert!((state.tab_position(midway) - position).abs() < 1e-9);
        assert_eq!(
            state.tab_position(midway + SCENE_ANIMATION),
            Mode::Poster.tab_index()
        );
        state.reduced = true;
        state.show_scene(Mode::Space, midway);
        assert_eq!(state.tab_position(midway), Mode::Space.tab_index());
    }

    #[test]
    fn either_edge_reveals_both_bars_on_the_same_deadline() {
        let mut state = State::new(false);
        let mut now = state.clock.anchor + DOCK_HIDE_DELAY;
        for y in [0., 539.] {
            for bar in [&mut state.header, &mut state.dock] {
                bar.update(now, false, false);
            }
            now += DOCK_ANIMATION;
            assert!(state.reveal_at_edge(360., y, 740, 540, now));
            let deadline = now + DOCK_HIDE_DELAY;
            for bar in [&mut state.header, &mut state.dock] {
                bar.update(now, false, false);
                assert_eq!(bar.hide_after, deadline);
                assert_eq!(bar.visibility(now, false), 0.);
                assert_eq!(bar.visibility(now + DOCK_ANIMATION, false), 1.);
            }
            for (x, y) in [(360., 270.), (-1., -1.), (740., 0.), (0., 540.)] {
                assert!(!state.reveal_at_edge(x, y, 740, 540, deadline));
            }
            assert_eq!(state.header.hide_after, deadline);
            assert_eq!(state.dock.hide_after, deadline);
            now = deadline;
        }
    }

    #[test]
    fn edge_timeout_and_interrupted_transition() {
        let start = Instant::now();
        let mut edge = Dock::new(start);
        let deadline = start + std::time::Duration::from_secs(5);
        edge.update(deadline - std::time::Duration::from_millis(1), false, false);
        assert!(edge.open);
        edge.update(deadline, false, false);
        assert!(!edge.open);
        let midway = deadline + DOCK_ANIMATION / 2;
        let before = edge.visibility(midway, false);
        assert!((before - 0.5).abs() < 1e-6);
        edge.reveal(midway);
        edge.update(midway, false, false);
        assert_eq!(edge.visibility(midway, false), before);
        assert_eq!(edge.visibility(midway + DOCK_ANIMATION, false), 1.);
        let later = midway + DOCK_HIDE_DELAY;
        edge.update(later, true, true);
        assert_eq!(edge.visibility(later, true), 1.);
        edge.update(later, false, true);
        assert_eq!(edge.visibility(later, true), 0.);
    }

    #[test]
    fn switching_styles_isolates_backgrounds_and_deadlines() {
        let mut state = State::new(false);
        let now = state.clock.anchor;
        state.clock.duration = 5000;
        state.clock.rate = 1.;
        state.online = Some(Timeline::new(
            vec![Line::new(0, 5000, "one two".into(), vec![])],
            5000,
        ));
        let at = |ms| now + std::time::Duration::from_millis(ms);
        state.show_scene(Mode::Poster, now);
        assert_eq!(state.background_interval(), Some(view::LIQUID_FRAME_MS));
        state.show_scene(Mode::Constellation, now);
        assert_eq!(state.background_interval(), Some(view::GLOW_FRAME_MS));
        assert_eq!(state.next_redraw(at(500), false), Some(20));
        state.appearance.background = Background::Midnight;
        assert_eq!(state.background_interval(), None);
        assert_eq!(state.next_redraw(at(500), false), Some(1000));
        state.show_scene(Mode::Space, now);
        assert_eq!(
            state.next_redraw(at(0), false),
            Some(view::GLOW_FRAME_MS as u32)
        );
        assert_eq!(state.next_redraw(at(2498), false), Some(2));
        state.show_scene(Mode::Pop, now);
        assert_eq!(state.next_redraw(at(500), false), Some(1000));
        state.show_scene(Mode::Sleeve, now);
        assert_eq!(state.appearance.background, Background::Album);
        state.show_scene(Mode::Constellation, now);
        assert_eq!(state.appearance.background, Background::Midnight);
        state.show_scene(Mode::Poster, now);
        assert_eq!(state.appearance.background, Background::Liquid);
        state.clock.rate = 0.;
        for mode in [
            Mode::Sleeve,
            Mode::Poster,
            Mode::Space,
            Mode::Constellation,
            Mode::Pop,
            Mode::Orbit,
            Mode::Aura,
            Mode::Ink,
            Mode::Pulse,
        ] {
            state.show_scene(mode, now);
            assert_eq!(state.next_redraw(now, true), None);
        }
    }

    #[test]
    fn aura_and_constellation_schedule_estimated_and_explicit_beats() {
        let mut state = State::new(true);
        state.online = Some(Timeline::new(
            vec![Line::new(0, 3000, "one two three".into(), vec![])],
            3000,
        ));
        state.clock.duration = 3000;
        state.clock.rate = 1.;
        let base = state.clock.anchor;
        let at = |ms| base + std::time::Duration::from_millis(ms);
        state.mode = Mode::Aura;
        assert_eq!(state.next_redraw(at(990), false), Some(10));
        for (ms, count) in [(999, 1), (1000, 2), (2500, 3), (10, 1)] {
            assert_eq!(state.lyric_visual(at(ms)).unwrap().index, count);
        }
        state.mode = Mode::Constellation;
        assert_eq!(state.next_redraw(at(990), false), Some(10));
        assert_eq!(state.lyric_visual(at(2500)).unwrap().word, Some(3));
        state.online = Timeline::parse("[00:00]<00:00>one <00:01>two <00:02>three", Some(3000));
        assert_eq!(state.next_redraw(at(990), false), Some(10));
        for (ms, count) in [(999, 1), (1000, 2), (2500, 3), (10, 1)] {
            assert_eq!(state.lyric_visual(at(ms)).unwrap().word, Some(count));
        }
    }

    #[test]
    fn constellation_default_is_local_to_the_mode() {
        let mut state = State::new(false);
        let now = state.clock.anchor;
        state.mode = Mode::Constellation;
        assert_eq!(
            state.frame(now, false).appearance.font,
            view::LyricFont::NewYork
        );
        state.mode = Mode::Space;
        assert_eq!(
            state.frame(now, false).appearance.font,
            view::LyricFont::Default
        );
        state.mode = Mode::Constellation;
        state.appearance.font = view::LyricFont::PromptBlack;
        assert_eq!(
            state.frame(now, false).appearance.font,
            view::LyricFont::PromptBlack
        );
    }

    #[test]
    fn aura_stops_text_after_landing_and_snaps_on_seek() {
        let mut state = State::new(false);
        state.mode = Mode::Aura;
        state.online = Some(Timeline::new(
            vec![Line::new(
                0,
                1000,
                "one two".into(),
                vec![(0, 500, "one".into()), (500, 1000, "two".into())],
            )],
            1000,
        ));
        state.clock.duration = 1000;
        state.clock.rate = 1.;
        let base = state.clock.anchor;
        let at = |ms| base + std::time::Duration::from_millis(ms);
        assert_eq!(state.next_redraw(at(0), false), Some(16));
        assert_eq!(state.lyric_visual(at(190)).unwrap().line_motion, None);
        assert_eq!(state.next_redraw(at(190), false), Some(10));
        state.control(Action::Seek, Some(540));
        assert_eq!(
            state.lyric_visual(state.clock.anchor).unwrap().line_motion,
            None
        );
        assert_eq!(state.next_redraw(state.clock.anchor, false), Some(20));
        state.reduced = true;
        state.control(Action::Seek, Some(0));
        assert_eq!(state.next_redraw(state.clock.anchor, false), Some(500));
        assert_eq!(state.background_interval(), None);
    }

    #[test]
    fn orbit_wakes_for_fast_cues_and_stops_when_paused() {
        let mut state = State::new(false);
        state.mode = Mode::Orbit;
        state.online = Some(Timeline::new(
            vec![Line::new(0, 1000, "one two".into(), vec![])],
            1000,
        ));
        state.clock.duration = 1000;
        state.clock.rate = 1.;
        let base = state.clock.anchor;
        let at = |ms| base + std::time::Duration::from_millis(ms);
        assert_eq!(state.next_redraw(at(0), false), Some(33));
        assert_eq!(state.next_redraw(at(496), false), Some(4));
        assert_eq!(state.lyric_visual(at(500)).unwrap().word, Some(2));
        state.reduced = true;
        assert_eq!(state.next_redraw(at(0), false), Some(500));
        assert_eq!(state.lyric_visual(at(20)).unwrap().line_motion, None);
        state.clock.rate = 0.;
        assert_eq!(state.next_redraw(at(0), false), None);
    }

    #[test]
    fn pop_sleeps_until_cues_or_fade_and_ignores_liquid_timer() {
        let mut state = State::new(false);
        state.mode = Mode::Pop;
        state.appearance.background = Background::Liquid;
        state.online = Some(Timeline::new(
            vec![Line::new(0, 2000, "one two".into(), vec![])],
            2000,
        ));
        state.clock.rate = 1.;
        state.clock.duration = 2000;
        let at = |ms| state.clock.anchor + std::time::Duration::from_millis(ms);
        assert_eq!(state.next_redraw(at(200), false), Some(800));
        assert_eq!(state.lyric_visual(at(999)).unwrap().word, Some(1));
        assert_eq!(state.lyric_visual(at(1000)).unwrap().word, Some(2));
        assert_eq!(state.next_redraw(at(1200), false), Some(560));
        assert!(state.lyric_visual(at(1760)).unwrap().line_motion.is_some());
        assert!(state.lyric_visual(at(2000)).is_none());
    }

    #[test]
    fn poster_sleeps_between_beats_and_clears_at_breaks() {
        let mut state = State::new(false);
        state.mode = Mode::Poster;
        let line = Line::new(100, 2100, "夜  sky".into(), vec![]);
        assert_eq!(&line.text[line.word_beats()[1].bytes.clone()], "sky");
        state.online = Some(Timeline::new(vec![line], 3000));
        state.clock.rate = 1.;
        state.clock.duration = 3000;
        let at = |ms| state.clock.anchor + std::time::Duration::from_millis(ms);
        assert!(state.lyric_visual(at(99)).is_none());
        assert!(state.lyric_visual(at(100)).unwrap().line_motion.is_some());
        assert!(state.lyric_visual(at(400)).unwrap().line_motion.is_none());
        assert_eq!(state.next_redraw(at(400), false), Some(700));
        assert_eq!(state.lyric_visual(at(1100)).unwrap().word, Some(2));
        assert!(state.lyric_visual(at(2100)).is_none());
    }

    #[test]
    fn rapid_poster_uses_exact_onsets_even_after_a_seek() {
        let mut state = State::new(false);
        state.mode = Mode::Poster;
        let line = Line::new(
            0,
            1500,
            "one two three four".into(),
            vec![
                (0, 80, "one".into()),
                (80, 155, "two".into()),
                (155, 256, "three".into()),
                (256, 1500, "four".into()),
            ],
        );
        state.online = Some(Timeline::new(vec![line], 1500));
        state.clock.rate = 1.;
        state.clock.duration = 1500;
        for (at, count, next) in [
            (0, 1, 80),
            (79, 1, 1),
            (80, 2, 75),
            (155, 3, 101),
            (256, 4, 1000),
            (91, 2, 64),
        ] {
            state.clock.position = at;
            let visual = state.lyric_visual(state.clock.anchor).unwrap();
            assert_eq!(visual.word, Some(count));
            assert_eq!(visual.line_motion, None);
            assert_eq!(state.next_redraw(state.clock.anchor, false), Some(next));
        }
    }

    #[test]
    fn reduced_poster_preserves_simultaneous_cues() {
        let mut state = State::new(true);
        state.mode = Mode::Poster;
        let line = Line::new(
            0,
            2000,
            "two beats".into(),
            vec![(300, 1000, "two".into()), (300, 1800, "beats".into())],
        );
        state.online = Some(Timeline::new(vec![line], 2000));
        state.clock.position = 300;
        let visual = state.lyric_visual(state.clock.anchor).unwrap();
        assert_eq!(visual.word, Some(2));
        assert!(visual.line_motion.is_none());
    }

    #[test]
    fn ink_and_pulse_follow_cues_without_redrawing_held_text() {
        let mut state = State::new(false);
        state.online = Timeline::parse("[00:00]<00:00>one two <00:02>three<00:04>", Some(4000));
        state.clock.duration = 4000;
        state.clock.rate = 1.;
        let base = state.clock.anchor;
        let at = |ms| base + std::time::Duration::from_millis(ms);
        for mode in [Mode::Ink, Mode::Pulse] {
            state.mode = mode;
            state.reduced = false;
            assert!(state.lyric_visual(at(50)).unwrap().line_motion.is_some());
            assert!(state.lyric_visual(at(800)).unwrap().line_motion.is_none());
            assert_eq!(state.next_redraw(at(995), false), Some(5));
            assert_eq!(state.lyric_visual(at(1000)).unwrap().word, Some(2));
            state.reduced = true;
            assert_eq!(state.background_interval(), None);
            assert_eq!(state.next_redraw(at(10), false), Some(990));
            assert!(state.lyric_visual(at(1010)).unwrap().line_motion.is_none());
        }
    }
}
