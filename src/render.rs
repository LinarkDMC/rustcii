//! Poster layout and rendering.
//!
//! The pipeline is:
//!
//! 1. split the text into lines and word-wrap each one to the available width,
//! 2. rasterize every wrapped line into a grid of pixels (ink / shadow / empty),
//! 3. turn pixels into characters (scaling them as requested),
//! 4. align the lines, add padding, caption and frame.

use std::fmt;

use crate::cli::Config;
use crate::font::{self, GLYPH_HEIGHT};
use crate::style::{Align, Color, VAlign};

/// Width used when neither `--width` nor the `COLUMNS` variable is available.
const FALLBACK_WIDTH: usize = 80;

/// Everything that can go wrong while building a poster.
#[derive(Debug, PartialEq, Eq)]
pub enum RenderError {
    /// There was nothing to draw.
    EmptyText,
    /// The text does not fit in the requested width.
    TooNarrow,
    /// The content does not fit in the requested height.
    TooShort { needed: usize, available: usize },
}

impl fmt::Display for RenderError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            RenderError::EmptyText => write!(f, "there is no text to render"),
            RenderError::TooNarrow => write!(
                f,
                "the poster is too narrow for this text; try a larger --width, \
                 a smaller --scale, --compact or less --padding"
            ),
            RenderError::TooShort { needed, available } => write!(
                f,
                "the poster needs at least {needed} rows but --height is {available}"
            ),
        }
    }
}

impl std::error::Error for RenderError {}

/// A single pixel of the rasterized text.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Cell {
    Empty,
    Shadow,
    Ink,
}

/// Knows which character to draw for each kind of pixel and how big a pixel is.
struct Pen {
    ink: char,
    empty: char,
    shadow: char,
    px_cols: usize,
    px_rows: usize,
}

impl Pen {
    fn from_config(cfg: &Config) -> Self {
        let fill = cfg.fill_char();
        let (ink, empty) = if cfg.invert {
            (cfg.bg, fill)
        } else {
            (fill, cfg.bg)
        };
        let px_cols = if cfg.compact {
            cfg.scale
        } else {
            cfg.scale * 2
        };
        Pen {
            ink,
            empty,
            shadow: cfg.shadow_glyph(),
            px_cols,
            px_rows: cfg.scale,
        }
    }

    /// Converts a pixel grid into text rows, applying the scale.
    fn paint(&self, cells: &[Vec<Cell>]) -> Vec<String> {
        let mut rows = Vec::with_capacity(cells.len() * self.px_rows);
        for cell_row in cells {
            let mut line = String::new();
            for cell in cell_row {
                let ch = match cell {
                    Cell::Empty => self.empty,
                    Cell::Shadow => self.shadow,
                    Cell::Ink => self.ink,
                };
                for _ in 0..self.px_cols {
                    line.push(ch);
                }
            }
            for _ in 0..self.px_rows {
                rows.push(line.clone());
            }
        }
        rows
    }
}

/// A rendered line of text: its rows and their width in columns.
struct Block {
    rows: Vec<String>,
    width: usize,
}

/// One output row, before the frame is added.
struct Row {
    left: usize,
    body: String,
    right: usize,
    color: Option<Color>,
}

fn blank_row(inner: usize) -> Row {
    Row {
        left: inner,
        body: String::new(),
        right: 0,
        color: None,
    }
}

fn aligned_row(body: &str, width: usize, inner: usize, align: Align, color: Option<Color>) -> Row {
    let free = inner.saturating_sub(width);
    let left = match align {
        Align::Left => 0,
        Align::Center => free / 2,
        Align::Right => free,
    };
    Row {
        left,
        body: body.to_string(),
        right: free - left,
        color,
    }
}

/// The maximum poster width when `--width` is not given.
pub fn default_width() -> usize {
    std::env::var("COLUMNS")
        .ok()
        .and_then(|value| value.trim().parse::<usize>().ok())
        .filter(|width| *width > 0)
        .unwrap_or(FALLBACK_WIDTH)
}

/// Width of `text` in font pixels, including letter spacing and shadow.
fn pixel_width(text: &str, spacing: usize, shadow: bool) -> usize {
    let mut letters = 0;
    let mut total = 0;
    for c in text.chars() {
        total += font::glyph_width(c);
        letters += 1;
    }
    if letters == 0 {
        return 0;
    }
    total + spacing * (letters - 1) + usize::from(shadow)
}

/// Draws `text` into a grid of pixels.
fn rasterize(text: &str, spacing: usize, shadow: bool) -> Vec<Vec<Cell>> {
    let width = pixel_width(text, spacing, shadow);
    let extra = usize::from(shadow && width > 0);
    let height = GLYPH_HEIGHT + extra;
    let mut cells = vec![vec![Cell::Empty; width]; height];

    let mut x0 = 0;
    for c in text.chars() {
        let glyph = font::glyph(c);
        for (y, row) in glyph.iter().enumerate() {
            for (x, pixel) in row.chars().enumerate() {
                if pixel == '#' {
                    cells[y][x0 + x] = Cell::Ink;
                }
            }
        }
        x0 += font::glyph_width(c) + spacing;
    }

    if extra == 1 {
        for y in 0..GLYPH_HEIGHT {
            for x in 0..width - 1 {
                if cells[y][x] == Cell::Ink && cells[y + 1][x + 1] == Cell::Empty {
                    cells[y + 1][x + 1] = Cell::Shadow;
                }
            }
        }
    }
    cells
}

/// Greedy word wrap measured in font pixels. Words that are too long on their
/// own are broken between letters. Always returns at least one line.
fn wrap_words(line: &str, max_px: usize, spacing: usize, shadow: bool) -> Vec<String> {
    let fits = |text: &str| pixel_width(text, spacing, shadow) <= max_px;
    let mut lines = Vec::new();
    let mut current = String::new();

    for word in line.split_whitespace() {
        let candidate = if current.is_empty() {
            word.to_string()
        } else {
            format!("{current} {word}")
        };
        if fits(&candidate) {
            current = candidate;
            continue;
        }
        if !current.is_empty() {
            lines.push(std::mem::take(&mut current));
        }
        if fits(word) {
            current = word.to_string();
            continue;
        }
        for ch in word.chars() {
            let mut extended = current.clone();
            extended.push(ch);
            if !current.is_empty() && !fits(&extended) {
                lines.push(std::mem::take(&mut current));
                current.push(ch);
            } else {
                current = extended;
            }
        }
    }

    if !current.is_empty() || lines.is_empty() {
        lines.push(current);
    }
    lines
}

/// Greedy word wrap for the plain-text caption, measured in columns.
fn wrap_plain(text: &str, limit: usize) -> Vec<String> {
    let mut lines = Vec::new();
    let mut current = String::new();

    for word in text.split_whitespace() {
        let mut word = word.to_string();
        loop {
            let word_len = word.chars().count();
            let current_len = current.chars().count();
            let separator = usize::from(current_len > 0);

            if current_len + separator + word_len <= limit {
                if separator == 1 {
                    current.push(' ');
                }
                current.push_str(&word);
                break;
            }
            if current_len > 0 {
                lines.push(std::mem::take(&mut current));
                continue;
            }
            // Nothing on the line yet and the word is still too long: split it.
            let head: String = word.chars().take(limit).collect();
            let tail: String = word.chars().skip(limit).collect();
            lines.push(head);
            word = tail;
            if word.is_empty() {
                break;
            }
        }
    }

    if !current.is_empty() {
        lines.push(current);
    }
    lines
}

/// Renders a complete poster as a string (without a trailing newline).
///
/// `use_color` decides whether ANSI escape sequences are emitted at all.
pub fn render_poster(cfg: &Config, text: &str, use_color: bool) -> Result<String, RenderError> {
    let text = text.trim_end();
    if text.trim().is_empty() {
        return Err(RenderError::EmptyText);
    }

    let border = cfg.border_style().chars();
    let border_w = usize::from(border.is_some());
    let pad_x = cfg.padding * 2;
    let pad_y = cfg.padding;

    // Available space for the content.
    let limit = cfg.width.unwrap_or_else(default_width);
    let inner_limit = limit
        .checked_sub(2 * border_w + 2 * pad_x)
        .filter(|width| *width > 0)
        .ok_or(RenderError::TooNarrow)?;

    let pen = Pen::from_config(cfg);
    let max_px = inner_limit / pen.px_cols;

    // Wrap and rasterize every line of text.
    let mut blocks = Vec::new();
    for source in text.lines() {
        for piece in wrap_words(source, max_px, cfg.spacing, cfg.shadow) {
            let px = pixel_width(&piece, cfg.spacing, cfg.shadow);
            if px > max_px {
                return Err(RenderError::TooNarrow);
            }
            let cells = rasterize(&piece, cfg.spacing, cfg.shadow);
            blocks.push(Block {
                rows: pen.paint(&cells),
                width: px * pen.px_cols,
            });
        }
    }

    let caption_lines = match &cfg.caption {
        Some(caption) => wrap_plain(caption, inner_limit),
        None => Vec::new(),
    };

    // Final content width: fixed, or as wide as the widest element.
    let inner = match cfg.width {
        Some(_) => inner_limit,
        None => blocks
            .iter()
            .map(|block| block.width)
            .chain(caption_lines.iter().map(|line| line.chars().count()))
            .max()
            .unwrap_or(0)
            .max(1),
    };

    // Build the content rows.
    let mut content: Vec<Row> = Vec::new();
    for _ in 0..pad_y {
        content.push(blank_row(inner));
    }
    for (index, block) in blocks.iter().enumerate() {
        if index > 0 {
            for _ in 0..cfg.line_gap {
                content.push(blank_row(inner));
            }
        }
        let color = if use_color && !cfg.colors.is_empty() {
            Some(cfg.colors[index % cfg.colors.len()])
        } else {
            None
        };
        for body in &block.rows {
            content.push(aligned_row(body, block.width, inner, cfg.align, color));
        }
    }
    if !caption_lines.is_empty() {
        content.push(blank_row(inner));
        for line in &caption_lines {
            let width = line.chars().count();
            content.push(aligned_row(line, width, inner, cfg.align, None));
        }
    }
    for _ in 0..pad_y {
        content.push(blank_row(inner));
    }

    // Distribute extra rows when a fixed height was requested.
    let mut top_extra = 0;
    let mut bottom_extra = 0;
    if let Some(height) = cfg.height {
        let available = height.saturating_sub(2 * border_w);
        if content.len() > available {
            return Err(RenderError::TooShort {
                needed: content.len() + 2 * border_w,
                available: height,
            });
        }
        let free = available - content.len();
        top_extra = match cfg.valign {
            VAlign::Top => 0,
            VAlign::Middle => free / 2,
            VAlign::Bottom => free,
        };
        bottom_extra = free - top_extra;
    }

    // Assemble the final lines, adding padding and the frame.
    let paint_border = |text: String| -> String {
        match (use_color, cfg.border_color) {
            (true, Some(color)) => color.paint(&text),
            _ => text,
        }
    };
    let side = border
        .map(|chars| paint_border(chars.vertical.to_string()))
        .unwrap_or_default();
    let pad = " ".repeat(pad_x);
    let emit = |row: &Row| -> String {
        let body = match row.color {
            Some(color) if !row.body.is_empty() => color.paint(&row.body),
            _ => row.body.clone(),
        };
        format!(
            "{side}{pad}{}{body}{}{pad}{side}",
            " ".repeat(row.left),
            " ".repeat(row.right)
        )
    };

    let total_width = inner + 2 * pad_x;
    let mut lines: Vec<String> = Vec::new();
    if let Some(chars) = border {
        let bar = chars.horizontal.to_string().repeat(total_width);
        lines.push(paint_border(format!(
            "{}{}{}",
            chars.top_left, bar, chars.top_right
        )));
    }

    let blank_line = emit(&blank_row(inner));
    for _ in 0..top_extra {
        lines.push(blank_line.clone());
    }
    for row in &content {
        lines.push(emit(row));
    }
    for _ in 0..bottom_extra {
        lines.push(blank_line.clone());
    }

    if let Some(chars) = border {
        let bar = chars.horizontal.to_string().repeat(total_width);
        lines.push(paint_border(format!(
            "{}{}{}",
            chars.bottom_left, bar, chars.bottom_right
        )));
    } else {
        for line in &mut lines {
            *line = line.trim_end().to_string();
        }
    }

    Ok(lines.join("\n"))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn cfg() -> Config {
        Config::default()
    }

    #[test]
    fn pixel_width_of_single_glyph() {
        assert_eq!(pixel_width("A", 1, false), 5);
        assert_eq!(pixel_width("", 1, false), 0);
    }

    #[test]
    fn pixel_width_includes_spacing_and_shadow() {
        assert_eq!(pixel_width("AB", 1, false), 11);
        assert_eq!(pixel_width("AB", 2, true), 13);
    }

    #[test]
    fn rasterize_draws_ink_and_shadow() {
        let cells = rasterize("I", 1, true);
        assert_eq!(cells.len(), GLYPH_HEIGHT + 1);
        assert_eq!(cells[0].len(), 6);
        assert_eq!(cells[0][0], Cell::Ink);
        assert_eq!(cells[1][1], Cell::Shadow);
    }

    #[test]
    fn wrap_words_breaks_between_words() {
        assert_eq!(wrap_words("AB CD EF", 11, 1, false), vec!["AB", "CD", "EF"]);
    }

    #[test]
    fn wrap_words_breaks_long_words() {
        assert_eq!(wrap_words("ABCDE", 11, 1, false), vec!["AB", "CD", "E"]);
    }

    #[test]
    fn wrap_words_keeps_blank_lines() {
        assert_eq!(wrap_words("", 11, 1, false), vec![""]);
    }

    #[test]
    fn wrap_plain_respects_limit() {
        assert_eq!(wrap_plain("aaa bbb ccc", 7), vec!["aaa bbb", "ccc"]);
        assert_eq!(wrap_plain("abcdef", 4), vec!["abcd", "ef"]);
    }

    #[test]
    fn empty_text_is_rejected() {
        assert_eq!(
            render_poster(&cfg(), "  \n ", false),
            Err(RenderError::EmptyText)
        );
    }

    #[test]
    fn framed_poster_is_a_perfect_rectangle() {
        let out = render_poster(&cfg(), "Hi there", false).unwrap();
        let widths: Vec<usize> = out.lines().map(|line| line.chars().count()).collect();
        assert!(widths.windows(2).all(|pair| pair[0] == pair[1]));
        assert!(out.starts_with('┌'));
        assert!(out.ends_with('┘'));
    }

    #[test]
    fn fixed_width_is_respected() {
        let mut config = cfg();
        config.width = Some(50);
        let out = render_poster(&config, "Hi", false).unwrap();
        assert!(out.lines().all(|line| line.chars().count() == 50));
    }

    #[test]
    fn fixed_height_is_respected() {
        let mut config = cfg();
        config.height = Some(20);
        let out = render_poster(&config, "Hi", false).unwrap();
        assert_eq!(out.lines().count(), 20);
    }

    #[test]
    fn too_small_height_is_an_error() {
        let mut config = cfg();
        config.height = Some(5);
        assert!(matches!(
            render_poster(&config, "Hi", false),
            Err(RenderError::TooShort { .. })
        ));
    }

    #[test]
    fn too_small_width_is_an_error() {
        let mut config = cfg();
        config.width = Some(8);
        assert_eq!(
            render_poster(&config, "Hi", false),
            Err(RenderError::TooNarrow)
        );
    }

    #[test]
    fn ascii_preset_emits_only_ascii() {
        let mut config = cfg();
        config.ascii = true;
        config.shadow = true;
        let out = render_poster(&config, "Hello", false).unwrap();
        assert!(out.is_ascii());
    }

    #[test]
    fn scale_multiplies_the_glyph_height() {
        let mut config = cfg();
        config.border = Some(crate::style::BorderStyle::None);
        config.padding = 0;
        config.scale = 2;
        let out = render_poster(&config, "A", false).unwrap();
        assert_eq!(out.lines().count(), GLYPH_HEIGHT * 2);
    }

    #[test]
    fn colors_are_only_emitted_when_enabled() {
        let mut config = cfg();
        config.colors = vec!["red".parse().unwrap()];
        let plain = render_poster(&config, "Hi", false).unwrap();
        let colored = render_poster(&config, "Hi", true).unwrap();
        assert!(!plain.contains('\x1b'));
        assert!(colored.contains("\x1b[31m"));
    }

    #[test]
    fn caption_is_rendered_below_the_text() {
        let mut config = cfg();
        config.caption = Some("made with rustcii".to_string());
        let out = render_poster(&config, "Hi", false).unwrap();
        assert!(out.contains("made with rustcii"));
    }
}
