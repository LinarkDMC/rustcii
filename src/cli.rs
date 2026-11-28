//! Command-line parsing.
//!
//! The parser is hand-written so that RustCII has zero dependencies and
//! compiles in a couple of seconds.

use std::path::PathBuf;

use crate::style::{self, Align, BorderStyle, Color, VAlign};

/// What the user asked the program to do.
pub enum Parsed {
    /// Render a poster with the given configuration.
    Run(Box<Config>),
    /// Print the help text.
    Help,
    /// Print the version.
    Version,
}

/// Every setting that influences how a poster is rendered.
#[derive(Debug, Clone)]
pub struct Config {
    /// Positional words (the text of the poster).
    pub words: Vec<String>,
    /// Read the text from this file instead of the arguments.
    pub file: Option<PathBuf>,
    /// Write the poster to this file instead of stdout.
    pub output: Option<PathBuf>,
    /// Fixed poster width in columns (`None` = fit to content).
    pub width: Option<usize>,
    /// Fixed poster height in rows (`None` = fit to content).
    pub height: Option<usize>,
    pub align: Align,
    pub valign: VAlign,
    pub border: Option<BorderStyle>,
    pub border_color: Option<Color>,
    /// Text colors, cycled per rendered line.
    pub colors: Vec<Color>,
    /// Padding: `padding` rows and `2 * padding` columns.
    pub padding: usize,
    /// Blank pixel columns between letters.
    pub spacing: usize,
    /// Blank rows between lines of text.
    pub line_gap: usize,
    /// Size multiplier for every pixel of the font.
    pub scale: usize,
    /// Use one column per pixel instead of two.
    pub compact: bool,
    pub fill: Option<char>,
    pub bg: char,
    pub shadow: bool,
    pub shadow_char: Option<char>,
    pub invert: bool,
    /// Restrict the output to plain ASCII characters.
    pub ascii: bool,
    pub caption: Option<String>,
    pub no_color: bool,
    pub force_color: bool,
}

impl Default for Config {
    fn default() -> Self {
        Config {
            words: Vec::new(),
            file: None,
            output: None,
            width: None,
            height: None,
            align: Align::Center,
            valign: VAlign::Middle,
            border: None,
            border_color: None,
            colors: Vec::new(),
            padding: 1,
            spacing: 1,
            line_gap: 1,
            scale: 1,
            compact: false,
            fill: None,
            bg: ' ',
            shadow: false,
            shadow_char: None,
            invert: false,
            ascii: false,
            caption: None,
            no_color: false,
            force_color: false,
        }
    }
}

impl Config {
    /// The character used for the "ink" pixels of the letters.
    pub fn fill_char(&self) -> char {
        self.fill.unwrap_or(if self.ascii { '#' } else { '█' })
    }

    /// The character used for the drop shadow.
    pub fn shadow_glyph(&self) -> char {
        self.shadow_char.unwrap_or(if self.ascii { '.' } else { '░' })
    }

    /// The frame style, honoring the `--ascii` preset.
    pub fn border_style(&self) -> BorderStyle {
        self.border.unwrap_or(if self.ascii {
            BorderStyle::Ascii
        } else {
            BorderStyle::Single
        })
    }
}

/// Maps a short flag (`-w`) to its long name (`width`).
fn short_to_long(flag: char) -> Option<&'static str> {
    Some(match flag {
        'w' => "width",
        'H' => "height",
        'a' => "align",
        'v' => "valign",
        'b' => "border",
        'p' => "padding",
        's' => "scale",
        'c' => "color",
        'f' => "file",
        'F' => "fill",
        'o' => "output",
        't' => "caption",
        'd' => "shadow",
        'i' => "invert",
        'h' => "help",
        'V' => "version",
        _ => return None,
    })
}

/// Splits `--name=value`, `-w40` or `-w` into a long option name and an
/// optional inline value.
fn split_option(arg: &str) -> Result<(String, Option<String>), String> {
    if let Some(long) = arg.strip_prefix("--") {
        return Ok(match long.split_once('=') {
            Some((name, value)) => (name.to_string(), Some(value.to_string())),
            None => (long.to_string(), None),
        });
    }

    let mut chars = arg[1..].chars();
    let flag = chars
        .next()
        .ok_or_else(|| format!("invalid option '{arg}'"))?;
    let rest: String = chars.collect();
    let name = short_to_long(flag).ok_or_else(|| {
        format!("unknown option '-{flag}' (use '--' before text that starts with '-')")
    })?;
    let inline = if rest.is_empty() {
        None
    } else {
        Some(rest.strip_prefix('=').unwrap_or(&rest).to_string())
    };
    Ok((name.to_string(), inline))
}

/// Returns the value of an option: either the inline one or the next argument.
fn take_value(
    name: &str,
    inline: Option<String>,
    args: &[String],
    index: &mut usize,
) -> Result<String, String> {
    if let Some(value) = inline {
        return Ok(value);
    }
    match args.get(*index) {
        Some(value) => {
            *index += 1;
            Ok(value.clone())
        }
        None => Err(format!("option '--{name}' needs a value")),
    }
}

/// Fails if a flag that takes no value was given one (`--compact=yes`).
fn no_value(name: &str, inline: &Option<String>) -> Result<(), String> {
    match inline {
        Some(_) => Err(format!("option '--{name}' does not take a value")),
        None => Ok(()),
    }
}

fn parse_num(name: &str, value: &str, min: usize, max: usize) -> Result<usize, String> {
    let number: usize = value
        .trim()
        .parse()
        .map_err(|_| format!("--{name}: '{value}' is not a valid number"))?;
    if number < min || number > max {
        return Err(format!("--{name}: value must be between {min} and {max}"));
    }
    Ok(number)
}

fn parse_char(name: &str, value: &str) -> Result<char, String> {
    let mut chars = value.chars();
    match (chars.next(), chars.next()) {
        (Some(c), None) => Ok(c),
        _ => Err(format!("--{name}: expected exactly one character")),
    }
}

/// Parses the program arguments (without the executable name).
pub fn parse(args: Vec<String>) -> Result<Parsed, String> {
    let mut cfg = Config::default();
    let mut index = 0;
    let mut only_words = false;

    while index < args.len() {
        let arg = args[index].clone();
        index += 1;

        if only_words || arg == "-" || !arg.starts_with('-') {
            cfg.words.push(arg);
            continue;
        }
        if arg == "--" {
            only_words = true;
            continue;
        }

        let (name, inline) = split_option(&arg)?;
        match name.as_str() {
            "help" => {
                no_value(&name, &inline)?;
                return Ok(Parsed::Help);
            }
            "version" => {
                no_value(&name, &inline)?;
                return Ok(Parsed::Version);
            }
            "compact" => {
                no_value(&name, &inline)?;
                cfg.compact = true;
            }
            "shadow" => {
                no_value(&name, &inline)?;
                cfg.shadow = true;
            }
            "invert" => {
                no_value(&name, &inline)?;
                cfg.invert = true;
            }
            "ascii" => {
                no_value(&name, &inline)?;
                cfg.ascii = true;
            }
            "no-color" => {
                no_value(&name, &inline)?;
                cfg.no_color = true;
            }
            "force-color" => {
                no_value(&name, &inline)?;
                cfg.force_color = true;
            }
            "width" => {
                let value = take_value(&name, inline, &args, &mut index)?;
                cfg.width = Some(parse_num("width", &value, 1, 1000)?);
            }
            "height" => {
                let value = take_value(&name, inline, &args, &mut index)?;
                cfg.height = Some(parse_num("height", &value, 1, 1000)?);
            }
            "padding" => {
                let value = take_value(&name, inline, &args, &mut index)?;
                cfg.padding = parse_num("padding", &value, 0, 10)?;
            }
            "spacing" => {
                let value = take_value(&name, inline, &args, &mut index)?;
                cfg.spacing = parse_num("spacing", &value, 0, 10)?;
            }
            "line-gap" => {
                let value = take_value(&name, inline, &args, &mut index)?;
                cfg.line_gap = parse_num("line-gap", &value, 0, 20)?;
            }
            "scale" => {
                let value = take_value(&name, inline, &args, &mut index)?;
                cfg.scale = parse_num("scale", &value, 1, 8)?;
            }
            "align" => {
                let value = take_value(&name, inline, &args, &mut index)?;
                cfg.align = value
                    .parse::<Align>()
                    .map_err(|e| format!("--align: {e}"))?;
            }
            "valign" => {
                let value = take_value(&name, inline, &args, &mut index)?;
                cfg.valign = value
                    .parse::<VAlign>()
                    .map_err(|e| format!("--valign: {e}"))?;
            }
            "border" => {
                let value = take_value(&name, inline, &args, &mut index)?;
                cfg.border = Some(
                    value
                        .parse::<BorderStyle>()
                        .map_err(|e| format!("--border: {e}"))?,
                );
            }
            "border-color" => {
                let value = take_value(&name, inline, &args, &mut index)?;
                cfg.border_color = Some(
                    value
                        .parse::<Color>()
                        .map_err(|e| format!("--border-color: {e}"))?,
                );
            }
            "color" => {
                let value = take_value(&name, inline, &args, &mut index)?;
                cfg.colors =
                    style::parse_color_list(&value).map_err(|e| format!("--color: {e}"))?;
            }
            "fill" => {
                let value = take_value(&name, inline, &args, &mut index)?;
                cfg.fill = Some(parse_char("fill", &value)?);
            }
            "bg" => {
                let value = take_value(&name, inline, &args, &mut index)?;
                cfg.bg = parse_char("bg", &value)?;
            }
            "shadow-char" => {
                let value = take_value(&name, inline, &args, &mut index)?;
                cfg.shadow_char = Some(parse_char("shadow-char", &value)?);
                cfg.shadow = true;
            }
            "caption" => {
                cfg.caption = Some(take_value(&name, inline, &args, &mut index)?);
            }
            "file" => {
                let value = take_value(&name, inline, &args, &mut index)?;
                cfg.file = Some(PathBuf::from(value));
            }
            "output" => {
                let value = take_value(&name, inline, &args, &mut index)?;
                cfg.output = Some(PathBuf::from(value));
            }
            _ => {
                return Err(format!(
                    "unknown option '--{name}' (use '--' before text that starts with '-')"
                ))
            }
        }
    }

    Ok(Parsed::Run(Box::new(cfg)))
}

const HELP: &str = r##"RustCII {version}
Turn words into ASCII art posters, right from your terminal.

USAGE:
    rustcii [OPTIONS] [TEXT]...
    echo "hello" | rustcii [OPTIONS]

ARGS:
    [TEXT]...    Words to turn into a poster. Write \n for a line break.
                 Pass '-' (or no text at all) to read from stdin.

LAYOUT:
    -w, --width <N>         Fixed poster width in columns [default: fit to content]
    -H, --height <N>        Fixed poster height in rows
    -a, --align <A>         left | center | right         [default: center]
    -v, --valign <A>        top | middle | bottom         [default: middle]
    -p, --padding <N>       Padding of N rows and 2N columns [default: 1]
        --line-gap <N>      Blank rows between lines of text [default: 1]
    -b, --border <STYLE>    none | single | double | rounded | heavy |
                            ascii | stars | hash          [default: single]
    -t, --caption <TEXT>    Small plain-text caption under the poster text

LETTERS:
    -s, --scale <N>         Size multiplier, 1 to 8       [default: 1]
        --spacing <N>       Pixel columns between letters [default: 1]
        --compact           One column per pixel instead of two
    -F, --fill <CHAR>       Character used for the letters [default: █]
        --bg <CHAR>         Character used for the background [default: space]
    -d, --shadow            Add a drop shadow
        --shadow-char <C>   Character used for the shadow (implies --shadow)
    -i, --invert            Swap letter and background characters
        --ascii             Plain ASCII preset (fill '#', shadow '.', ascii border)

COLORS:
    -c, --color <LIST>      Comma-separated colors, cycled per line of text,
                            e.g. red,yellow,green or 'rainbow'
        --border-color <C>  Color of the frame
        --no-color          Never emit ANSI colors (also honors NO_COLOR)
        --force-color       Emit ANSI colors even when not writing to a terminal

INPUT / OUTPUT:
    -f, --file <PATH>       Read the text from a file
    -o, --output <PATH>     Write the poster to a file instead of stdout
    -h, --help              Print this help
    -V, --version           Print the version

EXAMPLES:
    rustcii "Hello World"
    rustcii --border double --color cyan "Rust\nRocks"
    rustcii --ascii --shadow --width 60 "Party time"
    rustcii --scale 2 --compact --border none "Big"
    cat notes.txt | rustcii --align left --caption "my notes"

Colors: black red green yellow blue magenta cyan white gray bright-red ...
Unsupported characters are drawn as '?'. Accents are folded (é -> E).
Set COLUMNS (or pass --width) to control the maximum poster width; the
default limit is 80 columns.
"##;

/// Returns the full help text.
pub fn help() -> String {
    HELP.replace("{version}", env!("CARGO_PKG_VERSION"))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn args(list: &[&str]) -> Vec<String> {
        list.iter().map(|s| s.to_string()).collect()
    }

    fn config(list: &[&str]) -> Config {
        match parse(args(list)).expect("arguments should parse") {
            Parsed::Run(cfg) => *cfg,
            _ => panic!("expected a runnable configuration"),
        }
    }

    #[test]
    fn collects_positional_words() {
        let cfg = config(&["hello", "world"]);
        assert_eq!(cfg.words, vec!["hello", "world"]);
    }

    #[test]
    fn parses_long_and_short_options() {
        let cfg = config(&["--width", "40", "-a", "left", "--scale=2", "hi"]);
        assert_eq!(cfg.width, Some(40));
        assert_eq!(cfg.align, Align::Left);
        assert_eq!(cfg.scale, 2);
        assert_eq!(cfg.words, vec!["hi"]);
    }

    #[test]
    fn short_option_accepts_attached_value() {
        let cfg = config(&["-w40", "x"]);
        assert_eq!(cfg.width, Some(40));
    }

    #[test]
    fn double_dash_stops_option_parsing() {
        let cfg = config(&["--", "--not-an-option"]);
        assert_eq!(cfg.words, vec!["--not-an-option"]);
    }

    #[test]
    fn shadow_char_enables_shadow() {
        let cfg = config(&["--shadow-char", ".", "x"]);
        assert!(cfg.shadow);
        assert_eq!(cfg.shadow_glyph(), '.');
    }

    #[test]
    fn ascii_preset_changes_defaults() {
        let cfg = config(&["--ascii", "x"]);
        assert_eq!(cfg.fill_char(), '#');
        assert_eq!(cfg.border_style(), BorderStyle::Ascii);
    }

    #[test]
    fn explicit_border_beats_ascii_preset() {
        let cfg = config(&["--ascii", "--border", "double", "x"]);
        assert_eq!(cfg.border_style(), BorderStyle::Double);
    }

    #[test]
    fn rejects_unknown_options_and_bad_values() {
        assert!(parse(args(&["--nope"])).is_err());
        assert!(parse(args(&["--width"])).is_err());
        assert!(parse(args(&["--width", "abc"])).is_err());
        assert!(parse(args(&["--scale", "99"])).is_err());
        assert!(parse(args(&["--fill", "ab"])).is_err());
        assert!(parse(args(&["--compact=yes"])).is_err());
    }

    #[test]
    fn help_and_version_short_circuit() {
        assert!(matches!(parse(args(&["--help"])), Ok(Parsed::Help)));
        assert!(matches!(parse(args(&["-V"])), Ok(Parsed::Version)));
    }
}
