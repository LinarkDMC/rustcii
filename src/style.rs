//! Small value types describing how a poster looks: alignment, borders, colors.

use std::str::FromStr;

/// Horizontal alignment of text inside the poster.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Align {
    Left,
    Center,
    Right,
}

impl FromStr for Align {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s.to_ascii_lowercase().as_str() {
            "left" | "l" => Ok(Align::Left),
            "center" | "centre" | "c" => Ok(Align::Center),
            "right" | "r" => Ok(Align::Right),
            other => Err(format!(
                "unknown alignment '{other}' (expected left, center or right)"
            )),
        }
    }
}

/// Vertical alignment of the content when a fixed height is requested.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum VAlign {
    Top,
    Middle,
    Bottom,
}

impl FromStr for VAlign {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s.to_ascii_lowercase().as_str() {
            "top" | "t" => Ok(VAlign::Top),
            "middle" | "center" | "m" => Ok(VAlign::Middle),
            "bottom" | "b" => Ok(VAlign::Bottom),
            other => Err(format!(
                "unknown vertical alignment '{other}' (expected top, middle or bottom)"
            )),
        }
    }
}

/// The characters used to draw a frame around the poster.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BorderChars {
    pub top_left: char,
    pub top_right: char,
    pub bottom_left: char,
    pub bottom_right: char,
    pub horizontal: char,
    pub vertical: char,
}

impl BorderChars {
    const fn uniform(c: char) -> Self {
        BorderChars {
            top_left: c,
            top_right: c,
            bottom_left: c,
            bottom_right: c,
            horizontal: c,
            vertical: c,
        }
    }
}

/// Available frame styles.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BorderStyle {
    None,
    Single,
    Double,
    Rounded,
    Heavy,
    Ascii,
    Stars,
    Hash,
}

impl BorderStyle {
    /// Returns the frame characters, or `None` when no frame is wanted.
    pub fn chars(self) -> Option<BorderChars> {
        let chars = |tl, tr, bl, br, h, v| BorderChars {
            top_left: tl,
            top_right: tr,
            bottom_left: bl,
            bottom_right: br,
            horizontal: h,
            vertical: v,
        };
        match self {
            BorderStyle::None => None,
            BorderStyle::Single => Some(chars('┌', '┐', '└', '┘', '─', '│')),
            BorderStyle::Double => Some(chars('╔', '╗', '╚', '╝', '═', '║')),
            BorderStyle::Rounded => Some(chars('╭', '╮', '╰', '╯', '─', '│')),
            BorderStyle::Heavy => Some(chars('┏', '┓', '┗', '┛', '━', '┃')),
            BorderStyle::Ascii => Some(chars('+', '+', '+', '+', '-', '|')),
            BorderStyle::Stars => Some(BorderChars::uniform('*')),
            BorderStyle::Hash => Some(BorderChars::uniform('#')),
        }
    }
}

impl FromStr for BorderStyle {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s.to_ascii_lowercase().as_str() {
            "none" | "off" => Ok(BorderStyle::None),
            "single" | "line" => Ok(BorderStyle::Single),
            "double" => Ok(BorderStyle::Double),
            "rounded" | "round" => Ok(BorderStyle::Rounded),
            "heavy" | "bold" => Ok(BorderStyle::Heavy),
            "ascii" => Ok(BorderStyle::Ascii),
            "stars" | "star" => Ok(BorderStyle::Stars),
            "hash" => Ok(BorderStyle::Hash),
            other => Err(format!(
                "unknown border style '{other}' (expected none, single, double, \
                 rounded, heavy, ascii, stars or hash)"
            )),
        }
    }
}

/// An ANSI foreground color (stored as its SGR code).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Color(u8);

impl Color {
    /// Wraps `text` in the escape sequences for this color.
    pub fn paint(self, text: &str) -> String {
        format!("\x1b[{}m{}\x1b[0m", self.0, text)
    }
}

impl FromStr for Color {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let code = match s.trim().to_ascii_lowercase().as_str() {
            "black" => 30,
            "red" => 31,
            "green" => 32,
            "yellow" => 33,
            "blue" => 34,
            "magenta" | "purple" => 35,
            "cyan" => 36,
            "white" => 37,
            "gray" | "grey" | "bright-black" => 90,
            "bright-red" => 91,
            "bright-green" => 92,
            "bright-yellow" => 93,
            "bright-blue" => 94,
            "bright-magenta" => 95,
            "bright-cyan" => 96,
            "bright-white" => 97,
            other => {
                return Err(format!(
                    "unknown color '{other}' (try red, green, yellow, blue, magenta, \
                     cyan, white, gray, bright-red, ... or rainbow)"
                ))
            }
        };
        Ok(Color(code))
    }
}

/// Parses a comma-separated color list such as `red,yellow,green`.
///
/// The special name `rainbow` expands to a six-color spectrum.
pub fn parse_color_list(s: &str) -> Result<Vec<Color>, String> {
    let mut colors = Vec::new();
    for name in s.split(',') {
        if name.trim().eq_ignore_ascii_case("rainbow") {
            colors.extend([31, 33, 32, 36, 34, 35].map(Color));
        } else {
            colors.push(name.parse::<Color>()?);
        }
    }
    Ok(colors)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_alignments() {
        assert_eq!("LEFT".parse::<Align>(), Ok(Align::Left));
        assert_eq!("centre".parse::<Align>(), Ok(Align::Center));
        assert!("diagonal".parse::<Align>().is_err());
    }

    #[test]
    fn border_none_has_no_chars() {
        assert!(BorderStyle::None.chars().is_none());
        assert!(BorderStyle::Double.chars().is_some());
    }

    #[test]
    fn parses_color_lists() {
        let colors = parse_color_list("red, green").unwrap();
        assert_eq!(colors.len(), 2);
        assert_eq!(parse_color_list("rainbow").unwrap().len(), 6);
        assert!(parse_color_list("red,nope").is_err());
    }

    #[test]
    fn paint_wraps_text_in_ansi_codes() {
        let red: Color = "red".parse().unwrap();
        assert_eq!(red.paint("x"), "\x1b[31mx\x1b[0m");
    }
}
