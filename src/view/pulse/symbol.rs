use super::*;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Symbol {
    Heart,
    Person,
    Brain,
    Lost,
    Diamond,
    Bed,
    Speech,
    Moon,
    Sparkle,
    City,
    Music,
    Clock,
    Sun,
    Eye,
    Home,
    Rain,
    Fire,
}

impl Symbol {
    pub(super) fn for_word(word: &str) -> Option<Self> {
        let word = word.trim_matches(|ch: char| !ch.is_alphanumeric());
        Some(match word.to_ascii_lowercase().as_str() {
            "heart" | "hearts" | "love" | "loved" | "loving" => Self::Heart,
            "you" | "your" | "yours" | "yourself" => Self::Person,
            "head" | "mind" | "brain" => Self::Brain,
            "lost" => Self::Lost,
            "diamond" | "diamonds" | "earring" | "earrings" | "jewel" => Self::Diamond,
            "bed" | "sleep" => Self::Bed,
            "tell" | "told" | "talk" | "speak" | "say" | "said" => Self::Speech,
            "night" | "tonight" | "midnight" | "moon" | "moonlight" => Self::Moon,
            "light" | "lights" | "star" | "stars" | "shine" | "glow" | "afterglow" => Self::Sparkle,
            "city" | "skyline" => Self::City,
            "radio" | "music" | "song" | "sing" | "melody" => Self::Music,
            "clock" | "time" | "hours" => Self::Clock,
            "sun" | "sunshine" | "sunlight" | "sunrise" => Self::Sun,
            "eye" | "eyes" => Self::Eye,
            "home" | "house" => Self::Home,
            "rain" | "raining" | "raindrops" => Self::Rain,
            "fire" | "flame" | "flames" | "burn" | "burning" => Self::Fire,
            _ => return None,
        })
    }

    // Use a single fill so overlapping parts stay the same shade while fading.
    pub(super) fn draw(self, c: &Canvas, x: f64, y: f64, size: f64, color: Color) {
        c.saved(|| unsafe {
            let cr = c.0;
            cairo_translate(cr, x, y);
            cairo_scale(cr, size / 24., size / 24.);
            cairo_new_path(cr);
            let start = |x, y| cairo_move_to(cr, x, y);
            let line = |x, y| cairo_line_to(cr, x, y);
            let curve = |a, b, d, e, x, y| cairo_curve_to(cr, a, b, d, e, x, y);
            let disc = |x, y, r| {
                cairo_new_sub_path(cr);
                cairo_arc(cr, x, y, r, 0., TAU);
            };
            let block = |x, y, w, h, r| c.rounded(Rect::new(x, y, w, h), r);
            match self {
                Self::Heart => {
                    start(12., 22.5);
                    curve(10., 21., 0.5, 14.4, 0.5, 8.);
                    curve(0.5, 1.2, 8., -0.5, 12., 4.7);
                    curve(16., -0.5, 23.5, 1.2, 23.5, 8.);
                    curve(23.5, 14.4, 14., 21., 12., 22.5);
                }
                Self::Person => {
                    disc(12., 6.1, 5.5);
                    start(1.3, 21.);
                    curve(1.3, 10.4, 22.7, 10.4, 22.7, 21.);
                    curve(22.7, 22.5, 22., 23., 20.5, 23.);
                    line(3.5, 23.);
                    curve(2., 23., 1.3, 22.5, 1.3, 21.);
                }
                Self::Brain => {
                    for side in [1., -1.] {
                        c.saved(|| {
                            cairo_translate(cr, 12., 0.);
                            cairo_scale(cr, side, 1.);
                            start(0.9, 4.);
                            curve(1., 0., 6., 0., 6.4, 3.7);
                            curve(4.7, 4.1, 4., 5.7, 4.6, 7.4);
                            curve(5.2, 5.2, 7.1, 4.2, 8.9, 5.6);
                            curve(10., 6.4, 10., 8.1, 9.8, 9.);
                            curve(12.6, 10.4, 11.9, 15.3, 8.6, 15.9);
                            curve(8.7, 13.5, 6.7, 11.6, 4., 12.3);
                            curve(7., 13.4, 8., 16.3, 6.5, 19.);
                            curve(5., 22.1, 0.9, 22., 0.9, 18.3);
                        });
                    }
                }
                Self::Lost => {
                    start(3.4, 0.8);
                    line(23.2, 20.6);
                    line(21.3, 22.5);
                    line(1.5, 2.7);
                    start(10.5, 5.6);
                    line(22., 1.4);
                    curve(23.3, 1., 23.9, 1.5, 23.5, 3.);
                    line(19.8, 14.9);
                    line(15., 10.1);
                    line(20., 5.);
                    line(13.6, 8.7);
                    start(4.9, 8.4);
                    line(0.6, 10.1);
                    curve(-0.3, 10.6, 0.1, 11.5, 1.2, 11.9);
                    line(8., 14.1);
                    line(10.8, 22.3);
                    curve(11.1, 23.4, 12.1, 23.5, 12.6, 22.4);
                    line(14.5, 18.);
                }
                Self::Diamond => {
                    cairo_translate(cr, 12., 12.);
                    cairo_rotate(cr, PI * 0.25);
                    block(-9., -9., 18., 18., 3.);
                }
                Self::Bed => {
                    block(2., 3.5, 20., 2.6, 1.3);
                    for x in [2., 19.5] {
                        block(x, 4.5, 2.5, 6., 1.);
                        block(x, 17., 2.5, 4., 1.);
                    }
                    block(5.5, 7.2, 6., 3.3, 1.);
                    block(12.5, 7.2, 6., 3.3, 1.);
                    block(0.5, 11.7, 23., 6.8, 2.);
                }
                Self::Speech => {
                    block(0.5, 2., 23., 16.5, 5.);
                    start(5.4, 17.);
                    line(13., 17.);
                    line(6.3, 22.3);
                    curve(5.7, 22.8, 5.4, 22.6, 5.4, 21.6);
                }
                Self::Moon => {
                    start(14., 0.8);
                    curve(7., 7., 14., 18.3, 23., 14.);
                    curve(21., 24.6, 6., 26.4, 1.8, 15.7);
                    curve(-1.1, 8.6, 4.6, -0.2, 14., 0.8);
                }
                Self::Sparkle => {
                    for (x, y, r) in [(9.5, 13., 9.5), (19., 5., 4.6), (20., 19., 3.3)] {
                        let h = r * 0.21;
                        start(x, y - r);
                        curve(x + h, y - h, x + h, y - h, x + r, y);
                        curve(x + h, y + h, x + h, y + h, x, y + r);
                        curve(x - h, y + h, x - h, y + h, x - r, y);
                        curve(x - h, y - h, x - h, y - h, x, y - r);
                    }
                }
                Self::City => {
                    for (x, y) in [(0.5, 9.), (8.5, 2.), (16.5, 6.)] {
                        block(x, y, 7., 22. - y, 1.);
                        for i in 0..2 {
                            cairo_rectangle(cr, x + 4.8, y + 2. + 4. * f64::from(i), -2.6, 2.);
                        }
                    }
                }
                Self::Music => {
                    disc(4.9, 19., 4.1);
                    disc(18., 16., 4.1);
                    start(6., 5.);
                    line(22.1, 1.);
                    line(22.1, 16.);
                    line(19., 16.);
                    line(19., 7.);
                    line(9., 9.4);
                    line(9., 19.);
                    line(6., 19.);
                }
                Self::Clock => {
                    disc(12., 12., 11.);
                    start(10.8, 5.);
                    line(10.8, 12.6);
                    line(16.3, 16.2);
                    line(17.6, 14.2);
                    line(13.2, 11.3);
                    line(13.2, 5.);
                }
                Self::Sun => {
                    disc(12., 12., 6.5);
                    cairo_translate(cr, 12., 12.);
                    for _ in 0..8 {
                        block(-1.3, -12., 2.6, 4.1, 1.3);
                        cairo_rotate(cr, TAU / 8.);
                    }
                }
                Self::Eye => {
                    start(0.4, 12.);
                    curve(6., 22.7, 18., 22.7, 23.6, 12.);
                    curve(18., 1.3, 6., 1.3, 0.4, 12.);
                    disc(12., 12., 5.3);
                    disc(12., 12., 3.);
                }
                Self::Home => {
                    start(0.5, 11.);
                    line(12., 1.);
                    line(23.5, 11.);
                    line(21., 11.);
                    line(21., 22.);
                    line(14.5, 22.);
                    line(14.5, 15.);
                    line(9.5, 15.);
                    line(9.5, 22.);
                    line(3., 22.);
                    line(3., 11.);
                }
                Self::Rain => {
                    disc(5., 10.5, 4.5);
                    disc(11., 8., 6.8);
                    disc(18.5, 10., 5.);
                    block(5., 9., 13.5, 6., 0.);
                    for x in [6., 12., 18.] {
                        block(x - 1.4, 16.8, 2.8, 5.5, 1.4);
                    }
                }
                Self::Fire => {
                    start(9.5, 23.3);
                    curve(1.8, 21., 0.7, 13., 5.6, 7.);
                    curve(5.7, 9.1, 6.2, 10., 7., 10.6);
                    curve(11., 8., 12., 3.6, 10.8, 0.);
                    curve(14.6, 1.8, 17.8, 5.5, 17.4, 11.);
                    curve(18.5, 10.3, 19.3, 9., 19.5, 7.6);
                    curve(23.1, 13.6, 21.7, 21.2, 14.1, 23.3);
                    curve(17., 20., 14.5, 15., 12., 13.);
                    curve(12., 17., 6., 18.8, 9.5, 23.3);
                }
            }
            c.source(color);
            cairo_fill(cr);
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn symbols_match_whole_words_and_ignore_edge_punctuation() {
        assert_eq!(Symbol::for_word("“YOU!”"), Some(Symbol::Person));
        assert_eq!(Symbol::for_word("Earrings…"), Some(Symbol::Diamond));
        assert_eq!(Symbol::for_word("love"), Some(Symbol::Heart));
        for word in ["", "…", "young", "loverly", "you’re", "火"] {
            assert_eq!(Symbol::for_word(word), None);
        }
    }
}
