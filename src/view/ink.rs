use super::*;
use crate::timeline::{Line, Word};

pub(crate) fn ink_enter_ms(beats: &[Word], last: usize, end: u64) -> u64 {
    let span = beats
        .get(last + 1)
        .map_or(end, |b| b.at)
        .saturating_sub(beats[last].at);
    if span < 140 { 0 } else { (span / 2).min(180) }
}
const BLACK: u32 = 0x15141a;
const PAPER: u32 = 0xfffae9;

#[derive(PartialEq, Debug)]
enum Treatment {
    Phrase,
    Bands,
    Headline,
}

struct Cue {
    treatment: Treatment,
    dark: bool,
    glitter: bool,
    from: usize,
    until: usize,
}

// Use sustained endings for the big cuts. Quick pickups stay with their
// phrase, and words with the same onset always share a composition.
fn cue(index: usize, line: &Line, beats: &[Word], count: usize, reduced: bool) -> Cue {
    let last = count - 1;
    let first = beats[..count].partition_point(|b| b.at < beats[last].at);
    let n = beats.len();
    let span = |i: usize| {
        beats
            .get(i + 1)
            .map_or(line.end, |b| b.at)
            .saturating_sub(beats[i].at)
    };
    let hits = if n <= 3 {
        n
    } else if n > 6 && span(n - 1) < 650 {
        0
    } else if span(n - 2) >= 450 && line.text[beats[n - 2].bytes.clone()].chars().count() >= 3 {
        2
    } else {
        1
    };
    let mut start = n - hits;
    while start > 0 && start < n && beats[start - 1].at == beats[start].at {
        start -= 1;
    }
    if first < start {
        let bands = index % 6 == 2 && n >= 4;
        let from = first / 10 * 10;
        return Cue {
            treatment: if bands {
                Treatment::Bands
            } else {
                Treatment::Phrase
            },
            dark: !reduced && !bands && index.is_multiple_of(3),
            glitter: false,
            from,
            until: start.min(from + 10).max(count),
        };
    }
    let mut from = first;
    let mut until = count;
    // Reserve the width of a two-word title before revealing the noun.
    let article = |i: usize| {
        ["a", "an", "the"]
            .iter()
            .any(|a| line.text[beats[i].bytes.clone()].eq_ignore_ascii_case(a))
    };
    if from > start && article(from - 1) {
        from -= 1;
    } else if until < n && article(last) {
        until += 1;
    }
    let dark = if n <= 3 {
        (index + from) % 2 == 1
    } else {
        n - from > 1
    };
    // Avoid rapid reversals for dense lyrics. Reduced motion stays on paper.
    let invert = !reduced && span(last) >= 330;
    let glitter = invert && index % 6 == 2 && n >= 4 && count == n;
    Cue {
        treatment: Treatment::Headline,
        dark: (invert && dark) || glitter,
        glitter,
        from,
        until,
    }
}

pub(crate) fn ink_dark(timeline: &Timeline, position: u64, reduced: bool) -> bool {
    if reduced {
        return false;
    }
    let Some((index, line)) = timeline.at(position) else {
        return true;
    };
    let beats = line.word_beats();
    let count = beats.partition_point(|b| b.at <= position);
    count == 0 || cue(index, line, beats, count, false).dark
}

pub(super) fn ground(c: &Canvas, rect: Rect, dark: bool, alpha: f64) {
    // Rasterize the broad vignette once at low resolution. The title itself
    // is always a vector path at the display's full resolution.
    let backdrop = Surface::image(336, 210);
    backdrop.draw(|c| unsafe {
        cairo_translate(c.0, 168., 105.);
        cairo_scale(c.0, 336., 210.);
        if dark {
            c.radial(
                0.,
                0.,
                0.69,
                &[
                    (0., rgb(0x736e63)),
                    (0.47, rgb(0x514e49)),
                    (0.78, rgb(0x29282a)),
                    (1., rgb(0x161619)),
                ],
            );
        } else {
            c.radial(
                0.,
                0.,
                0.74,
                &[
                    (0., rgb(0xfffdf5)),
                    (0.76, rgb(0xf7f5ed)),
                    (1., rgb(0xeeeae1)),
                ],
            );
        }
        cairo_paint(c.0);
    });
    c.saved(|| unsafe {
        cairo_scale(c.0, rect.w / 336., rect.h / 210.);
        cairo_set_source_surface(c.0, backdrop.0, 0., 0.);
        cairo_pattern_set_extend(cairo_get_source(c.0), 3);
        cairo_pattern_set_filter(cairo_get_source(c.0), CAIRO_FILTER_BILINEAR);
        cairo_paint_with_alpha(c.0, alpha);
    });
}

// A repeatable, screen-sized grain, clipped to the final title after the bands.
fn grain() -> Surface {
    let tile = Surface::image(104, 104);
    tile.draw(|dots| {
        let mut seed = 41_u32;
        let mut noise = || {
            seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
            f64::from(seed) / f64::from(u32::MAX)
        };
        for (ink, n) in [(0x02172f, 2600), (0xaeefff, 1500), (0xffffff, 730)] {
            dots.source(rgba(ink, 0.87));
            unsafe {
                for _ in 0..n {
                    let size = 0.45 + 1.35 * noise();
                    cairo_rectangle(dots.0, 104. * noise(), 104. * noise(), size, size);
                }
                cairo_fill(dots.0);
            }
        }
    });
    let grain = Surface::image(720, 425);
    grain.draw(|c| unsafe {
        c.linear(
            (57.6, 85.),
            (648., 361.25),
            &[
                (0., rgb(0x0a304c)),
                (0.65, rgb(0x248ac1)),
                (1., rgb(0x06487b)),
            ],
        );
        c.paint();
        cairo_set_source_surface(c.0, tile.0, 0., 0.);
        cairo_pattern_set_extend(cairo_get_source(c.0), 1);
        c.paint();
    });
    grain
}

impl Renderer {
    pub(super) fn ink(&mut self, c: &Canvas, area: Rect, f: &Frame<'_>) {
        let Some((index, line)) = f.timeline.and_then(|t| t.at(f.position)) else {
            return;
        };
        let beats = line.word_beats();
        let count = beats.partition_point(|b| b.at <= f.position);
        if count == 0 {
            return;
        }
        let cue = cue(index, line, beats, count, f.reduced);
        let last = count - 1;
        let elapsed = f.position - beats[last].at;
        let enter = ink_enter_ms(beats, last, line.end);
        let drift = if f.reduced || !f.playing || elapsed >= enter {
            0.
        } else {
            (1. - elapsed as f64 / enter as f64).powi(3)
        };
        let color = rgba(if cue.dark { PAPER } else { BLACK }, f.scene_progress);
        let words = |a: usize, b: usize| &line.text[beats[a].bytes.start..beats[b - 1].bytes.end];
        c.saved(|| {
            c.clip(area);
            match cue.treatment {
                Treatment::Headline => {
                    let text = words(cue.from, count).to_uppercase();
                    let fit = words(cue.from, cue.until).to_uppercase();
                    let style = Type::new(14, 160, color);
                    let mut ink = [0; 4];
                    unsafe {
                        pango_layout_get_pixel_extents(
                            self.layout(&fit, style).ptr,
                            &mut ink,
                            ptr::null_mut(),
                        )
                    };
                    let [left, top, w, h] = ink.map(f64::from);
                    if w <= 0. || h <= 0. {
                        return;
                    }
                    let layout = self.layout(&text, style);
                    let sx = (area.w * 0.87 / w).min(area.h * 0.537 / h);
                    let sy = (area.h * 0.698 / h).min(sx * 1.8);
                    let title = |target: &Canvas, zoom: f64, tint: Color| {
                        target.saved(|| unsafe {
                            cairo_translate(target.0, area.mid(), area.y + area.h * 0.5);
                            cairo_scale(target.0, sx * zoom, sy * zoom);
                            layout.kinetic(target, -left - w * 0.5, -top - h * 0.5, tint);
                        });
                    };
                    let zoom = 1. + 1.06 * drift;
                    if cue.dark {
                        // A small blurred copy gives the reverse type its halo.
                        let mask = Surface::image(96, 60);
                        mask.draw(|small| unsafe {
                            cairo_scale(small.0, 96. / area.w, 60. / area.h);
                            cairo_translate(small.0, -area.x, -area.y);
                            title(small, zoom, rgba(0xfff2cc, 0.38 * f.scene_progress));
                        });
                        mask.blur(96, 60);
                        c.saved(|| unsafe {
                            cairo_translate(c.0, area.x, area.y);
                            cairo_scale(c.0, area.w / 96., area.h / 60.);
                            cairo_set_source_surface(c.0, mask.0, 0., 0.);
                            cairo_pattern_set_filter(cairo_get_source(c.0), CAIRO_FILTER_BILINEAR);
                            cairo_paint(c.0);
                        });
                    }
                    if drift > 0. {
                        title(
                            c,
                            zoom + drift * 0.36,
                            (color.0, color.1, color.2, 0.32 * drift * color.3),
                        );
                    }
                    if cue.glitter && f.scene_progress == 1. {
                        c.saved(|| unsafe {
                            cairo_translate(c.0, area.mid(), area.y + area.h * 0.5);
                            cairo_scale(c.0, sx * zoom, sy * zoom);
                            self.layout(&text, style).append_outline(
                                c,
                                -left - w * 0.5,
                                -top - h * 0.5,
                            );
                            cairo_scale(c.0, area.w / (720. * sx), area.h / (425. * sy));
                            let grain = self.ink_grain.get_or_insert_with(grain);
                            cairo_set_source_surface(c.0, grain.0, -360., -212.5);
                            cairo_pattern_set_filter(cairo_get_source(c.0), CAIRO_FILTER_BILINEAR);
                            cairo_fill(c.0);
                        });
                    } else {
                        title(c, zoom, color);
                    }
                }
                Treatment::Bands => {
                    let h = area.h * 0.112;
                    let mut end = count;
                    for row in 0..2 {
                        if end == 0 {
                            break;
                        }
                        let start = beats[..end].partition_point(|b| b.at < beats[end - 1].at);
                        let cy = area.y + area.h * (0.52 - row as f64 * 0.26 + drift * 0.18);
                        let text = words(start, end).to_lowercase();
                        end = start;
                        c.panel(
                            Rect::new(area.x, cy - h / 2., area.w, h),
                            0.,
                            rgba(BLACK, color.3),
                            None,
                        );
                        let style = Type::new(13, (h * 0.8) as i32, rgba(PAPER, color.3));
                        self.centered(
                            c,
                            &text,
                            area.mid(),
                            cy,
                            style.wrap(area.w * 0.94, 1).centered(),
                        );
                    }
                }
                Treatment::Phrase => {
                    let split = if cue.until - cue.from >= 6 {
                        cue.from + (cue.until - cue.from).div_ceil(2)
                    } else {
                        cue.until
                    };
                    for (row, (start, end)) in [(cue.from, split), (split, cue.until)]
                        .into_iter()
                        .enumerate()
                    {
                        if start >= end || start >= count {
                            break;
                        }
                        let face = if cue.dark { 5 } else { 15 };
                        let fit = words(start, end).to_lowercase();
                        let style = Type::new(face, 96, color);
                        let width = f64::from(self.layout(&fit, style).w).max(1.);
                        let scale = (area.h * 0.078 / 96.).min(area.w * 0.82 / width);
                        let text = words(start, end.min(count)).to_lowercase();
                        let layout = self.layout(&text, style);
                        let x = -f64::from(layout.w) * 0.5;
                        let y = -f64::from(layout.h) * 0.5;
                        let cy = area.y
                            + area.h
                                * (0.5
                                    + if count > split {
                                        (row as f64 - 0.5) * 0.097
                                    } else {
                                        0.
                                    });
                        c.saved(|| unsafe {
                            cairo_translate(c.0, area.mid(), cy);
                            cairo_scale(c.0, scale, scale);
                            if last < end && drift > 0. {
                                let mut pos = [0; 4];
                                let offset = line.text
                                    [beats[start].bytes.start..beats[last].bytes.start]
                                    .to_lowercase()
                                    .len();
                                pango_layout_index_to_pos(layout.ptr, offset as i32, &mut pos);
                                let prefix = f64::from(pos[0]) / 1024.;
                                let reveal = (f64::from(layout.w) - prefix) * drift;
                                cairo_translate(c.0, reveal * 0.5, 0.);
                                c.clip(Rect::new(
                                    x - 12.,
                                    y - 12.,
                                    f64::from(layout.w) + 12. - reveal,
                                    f64::from(layout.h) + 24.,
                                ));
                            }
                            layout.kinetic(c, x, y, color);
                        });
                    }
                }
            }
        });
    }
}
