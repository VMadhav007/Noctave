use super::*;
use crate::timeline::Word;
mod symbol;
use symbol::Symbol;

const ROSE: u32 = 0xff778b;
const CRIMSON: u32 = 0xb43c55;
const GAP: f64 = 28.;
const ICON: f64 = 116.;
const STEP: f64 = 148.;

// Precompose one lap of the edge light. Only its offset changes with time.
// The long gradient is smooth, but the thin rim keeps native pixel resolution.
const STRIP_WIDTH: i32 = 1536;

pub(super) fn rim_depth(w: f64, h: f64) -> f64 {
    (27. * (w.min(h) / 640.).max(0.65)).ceil()
}

fn strip(w: f64, h: f64) -> Surface {
    let unit = (w.min(h) / 640.).max(0.65);
    let length = f64::from(STRIP_WIDTH);
    let strip = Surface::image(STRIP_WIDTH, rim_depth(w, h) as i32);
    strip.draw(|c| unsafe {
        let samples = std::array::from_fn::<_, 193, _>(|i| {
            let t = i as f64 / 192.;
            let beam = |center: f64, width: f64| {
                let d = (t - center + 0.5).rem_euclid(1.) - 0.5;
                (-0.5 * (d / width).powi(2)).exp()
            };
            let main = beam(0.28, 0.138);
            let echo = beam(0.56, 0.087);
            let pink = beam(0.235, 0.061) + beam(0.58, 0.045);
            (
                t,
                (
                    1.,
                    0.035 + 0.18 * pink,
                    0.24 + 0.39 * pink,
                    (main + echo + 0.018).min(1.),
                ),
            )
        });
        c.linear((0., 0.), (length, 0.), &samples);
        for (depth, alpha) in [(27., 0.10), (14., 0.17), (7., 0.31), (2.9, 0.94)] {
            c.saved(|| {
                c.clip(Rect::new(0., 0., length, depth * unit));
                if depth < 3. {
                    cairo_paint_with_alpha(c.0, alpha);
                } else {
                    let mask = cairo_pattern_create_linear(0., 0., 0., depth * unit);
                    cairo_pattern_add_color_stop_rgba(mask, 0., 1., 1., 1., alpha);
                    cairo_pattern_add_color_stop_rgba(mask, 1., 1., 1., 1., 0.);
                    cairo_mask(c.0, mask);
                    cairo_pattern_destroy(mask);
                }
            });
        }
    });
    strip
}

impl Renderer {
    pub(super) fn rim(&mut self, c: &Canvas, whole: Rect, position: u64, side: usize) {
        let (w, h) = (whole.w, whole.h);
        let surface = self.pulse_strip.get_or_insert_with(|| strip(w, h));
        let perimeter = 2. * (w + h);
        let (x, y, angle, offset, length) = [
            (0., 0., 0., 0., w),
            (w, 0., FRAC_PI_2, w, h),
            (w, h, PI, w + h, w),
            (0., h, -FRAC_PI_2, 2. * w + h, h),
        ][side];
        let phase = offset / perimeter + (position % 4900) as f64 / 4900.;
        let width = f64::from(STRIP_WIDTH);
        c.saved(|| unsafe {
            cairo_translate(c.0, x, y);
            cairo_rotate(c.0, angle);
            c.clip(Rect::new(0., 0., length, rim_depth(w, h)));
            cairo_scale(c.0, perimeter / width, 1.);
            cairo_set_source_surface(c.0, surface.0, -phase * width, 0.);
            let pattern = cairo_get_source(c.0);
            cairo_pattern_set_extend(pattern, 1);
            cairo_pattern_set_filter(pattern, 3); // CAIRO_FILTER_NEAREST
            cairo_paint(c.0);
        });
    }
}

// Keep the edge animation independent of the text. A held word needs
// no new glyph rasterization between its entrance, sweep and fade.
pub(crate) fn pulse_moving(beats: &[Word], count: usize, position: u64, end: u64) -> bool {
    if count == 0 {
        return false;
    }
    let mut start = count - 1;
    let mut until = count;
    while start > 0 && joined(beats, start) {
        start -= 1;
    }
    while until < beats.len() && joined(beats, until) {
        until += 1;
    }
    let at = beats[start].at;
    let span = beats.get(until).map_or(end, |b| b.at).saturating_sub(at);
    let elapsed = position - at;
    let enter = span.min(500) * 62 / 100;
    let enter = enter.min(265);
    let sweep = span.min(1000);
    (enter >= 65 && elapsed < enter)
        || (span >= 670
            && elapsed <= 690
            && elapsed * 100 >= 30 * sweep
            && elapsed * 100 <= 69 * sweep)
        || (until == page(beats, count).end && span.saturating_sub(elapsed) <= (span / 4).min(115))
}

fn joined(beats: &[Word], i: usize) -> bool {
    beats[i].at == beats[i - 1].at || beats[i].bytes.start == beats[i - 1].bytes.end
}

struct Token<'a> {
    text: &'a str,
    icon: Option<Symbol>,
    width: f64,
    at: u64,
    span: u64,
}

// A page has at most two rows. Don't strand part of a syllable or a
// simultaneous group on the previous page when playback jumps ahead.
fn page(beats: &[Word], count: usize) -> std::ops::Range<usize> {
    let mut from = 0;
    loop {
        let mut end = (from + 8).min(beats.len());
        while end < beats.len() && joined(beats, end) {
            end += 1;
        }
        if count <= end {
            return from..end;
        }
        from = end;
    }
}

impl Renderer {
    pub(super) fn pulse(&mut self, c: &Canvas, area: Rect, f: &Frame<'_>) {
        let Some((_, line)) = f.timeline.and_then(|t| t.at(f.position)) else {
            return;
        };
        let beats = line.word_beats();
        let count = beats.partition_point(|word| word.at <= f.position);
        if count == 0 {
            return;
        }
        let range = page(beats, count);
        let mut words = Vec::new();
        let style = Type::new(12, 128, INK);
        let mut i = range.start;
        while i < range.end {
            let start = i;
            i += 1;
            while i < range.end && joined(beats, i) {
                i += 1;
            }
            let end = beats.get(i).map_or(line.end, |b| b.at);
            // Contiguous syllables share shaping, but the remaining syllables
            // may still be in the future. Only measure and draw the sung prefix.
            let last = if start < count { i.min(count) } else { i };
            let text = &line.text[beats[start].bytes.start..beats[last - 1].bytes.end];
            let icon = Symbol::for_word(text);
            let width = f64::from(self.layout(text, style).w)
                + if icon.is_some() { ICON + 10. } else { 0. };
            words.push(Token {
                text,
                icon,
                width,
                at: beats[start].at,
                span: end.saturating_sub(beats[start].at),
            });
        }
        let visible = words.partition_point(|w| w.at <= f.position);
        let current = &words[visible - 1];
        let duration = (current.span as f64 * 0.62).min(265.);
        let elapsed = (f.position - current.at) as f64;
        let remaining = if f.reduced || !f.playing || duration < 65. {
            0.
        } else {
            (1. - elapsed / duration).max(0.).powi(3)
        };
        let advance = |row: &[Token<'_>]| row.iter().map(|t| t.width + GAP).sum::<f64>() - GAP;
        let split = if words.len() > 4 {
            // Balance the two finished lines, keeping the first a little longer.
            (2..words.len())
                .min_by(|&a, &b| {
                    let cost = |i| (advance(&words[..i]) - advance(&words[i..]) * 1.12).abs();
                    cost(a).total_cmp(&cost(b))
                })
                .unwrap()
        } else {
            words.len()
        };
        let width = advance(&words[..split])
            .max(advance(&words[split..]))
            .max(1.);
        let scale = (area.h * 0.125 / 128.).min(area.w * 0.89 / width);
        let second = if visible <= split {
            0.
        } else if visible == split + 1 {
            1. - remaining
        } else {
            1.
        };
        let emphasis = words
            .iter()
            .enumerate()
            .filter(|(_, w)| w.span >= 670 && w.text.chars().count() >= 3)
            .max_by_key(|(_, w)| w.span.min(1100) + if w.icon.is_some() { 240 } else { 0 })
            .map(|(i, _)| i);
        let last = words.last().unwrap();
        let fade = (last.span / 4).min(115);
        let opacity = f.scene_progress
            * if f.reduced || !f.playing || fade == 0 {
                1.
            } else {
                ((last.at + last.span - f.position) as f64 / fade as f64).min(1.)
            };
        let mut cap = [0; 4];
        unsafe {
            pango_layout_get_pixel_extents(self.layout("H", style).ptr, &mut cap, ptr::null_mut())
        };
        let top = -f64::from(cap[1]) - f64::from(cap[3]) * 0.5;
        c.saved(|| unsafe {
            c.clip(area);
            cairo_translate(c.0, area.mid(), area.y + area.h * 0.5);
            cairo_scale(c.0, scale, scale);
            for (row, start, end) in [(0., 0, split.min(visible)), (1., split, visible)] {
                if start >= end {
                    continue;
                }
                let reserving = if end == visible && end - start > 1 {
                    (current.width + GAP) * remaining
                } else {
                    0.
                };
                let mut x = -0.5 * (advance(&words[start..end]) - reserving);
                let y = (row - 0.5 * second) * STEP;
                for (i, word) in words.iter().enumerate().take(end).skip(start) {
                    let new = i == visible - 1;
                    let t = if new { remaining } else { 0. };
                    let highlight = if emphasis == Some(i) {
                        if f.reduced {
                            1.
                        } else {
                            let p = ((f.position - word.at) as f64 / word.span.min(1000) as f64
                                - 0.30)
                                / 0.39;
                            let p = p.clamp(0., 1.);
                            p * p * (3. - 2. * p)
                        }
                    } else {
                        0.
                    };
                    let layout = self.layout(word.text, style);
                    c.saved(|| {
                        // Pivot at the leading edge. The existing words slide
                        // left as the arriving word lifts and straightens.
                        cairo_translate(c.0, x, y + 47. * t);
                        cairo_rotate(c.0, t * 0.32);
                        cairo_scale(c.0, 1. - 0.29 * t, 1. - 0.12 * t);
                        let alpha = opacity * (1. - 0.78 * t);
                        if let Some(icon) = word.icon {
                            icon.draw(c, 0., -ICON / 2., ICON, rgba(CRIMSON, alpha));
                            cairo_translate(c.0, ICON + 10., 0.);
                        }
                        layout.kinetic(c, 0., top, rgba(ROSE, alpha));
                        if highlight > 0. {
                            let width = f64::from(layout.w) + 14.;
                            let block = Rect::new(
                                width * (1. - highlight) - 7.,
                                -65.,
                                width * highlight,
                                136.,
                            );
                            c.clip(block);
                            c.source(rgba(ROSE, alpha));
                            c.paint();
                            layout.kinetic(c, 0., top, rgba(0x10070b, alpha));
                        }
                    });
                    x += word.width + GAP;
                }
            }
        });
    }
}
