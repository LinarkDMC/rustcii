# RustCII

[![CI](https://github.com/LinarkDMC/rustcii/actions/workflows/ci.yml/badge.svg)](https://github.com/LinarkDMC/rustcii/actions/workflows/ci.yml)
[![License: MIT](https://img.shields.io/badge/license-MIT-blue.svg)](LICENSE)
![Rust 1.70+](https://img.shields.io/badge/rust-1.70%2B-orange.svg)

**Turn words into ASCII art posters, right from your terminal.**

RustCII is a small, fast, **zero-dependency** command-line tool written in Rust. Give it a word or a whole text and it prints a poster built from a built-in bitmap font, with borders, alignment, shadows, colors, scaling and more.

```text
┌──────────────────────────────────────────────────────────────┐
│                                                              │
│  ██      ██  ██████████  ██          ██            ██████    │
│  ██      ██  ██          ██          ██          ██      ██  │
│  ██      ██  ██          ██          ██          ██      ██  │
│  ██████████  ████████    ██          ██          ██      ██  │
│  ██      ██  ██          ██          ██          ██      ██  │
│  ██      ██  ██          ██          ██          ██      ██  │
│  ██      ██  ██████████  ██████████  ██████████    ██████    │
│                                                              │
└──────────────────────────────────────────────────────────────┘
```

## Features

- **Zero dependencies**: builds in seconds, tiny static binary.
- **Built-in 5x7 font** with letters, digits and common punctuation. Lowercase is folded to uppercase and accents are handled (`é` becomes `E`, `ñ` becomes `N`).
- **Automatic word wrapping** to your terminal width (or any `--width`).
- **Layout controls**: fixed width/height, horizontal and vertical alignment, padding, letter spacing, line gap.
- **8 border styles**: `single`, `double`, `rounded`, `heavy`, `ascii`, `stars`, `hash`, `none`.
- **Look controls**: custom fill and background characters, drop shadow, invert, pixel scaling, compact mode.
- **Colors**: ANSI colors cycled per line (`red,yellow,green` or `rainbow`), colored borders. Respects [`NO_COLOR`](https://no-color.org).
- **Captions** under the poster.
- **Pipe-friendly**: reads from arguments, files or stdin; writes to stdout or a file.
- **`--ascii` preset** for strictly 7-bit ASCII output (great for READMEs, source comments and old terminals).

## Installation

### From source

You need a [Rust toolchain](https://rustup.rs) (1.70 or newer).

```sh
git clone https://github.com/LinarkDMC/rustcii.git
cd rustcii
cargo install --path .
```

This installs the `rustcii` binary into `~/.cargo/bin`. To just try it without installing:

```sh
cargo run --release -- "Hello"
```

## Quick start

```sh
rustcii "Hello World"
rustcii --border double --color cyan "Rust\nRocks"
rustcii --ascii --shadow "Party time"
echo "from a pipe" | rustcii --align left
```

Write `\n` inside the text to start a new line. Without any text, RustCII reads from stdin; you can also force that with `-`.

## Examples

**ASCII-only preset with a drop shadow**: `rustcii --ascii --shadow "Rust"`

```text
+----------------------------------------------------+
|                                                    |
|  ########    ##      ##    ########  ##########    |
|  ##......##  ##..    ##..##  ........  ..##......  |
|  ##..    ##..##..    ##..##..            ##..      |
|  ########  ..##..    ##..  ######        ##..      |
|  ##..##....  ##..    ##..    ....##      ##..      |
|  ##..  ##    ##..    ##..        ##..    ##..      |
|  ##..    ##    ######  ..########  ..    ##..      |
|    ..      ..    ......    ........        ..      |
|                                                    |
+----------------------------------------------------+
```

**Several lines, compact pixels, rounded border and a caption**: `rustcii --compact --border rounded --caption "made with RustCII" "Hi\nthere"`

```text
╭─────────────────────────────────╮
│                                 │
│           █   █ █████           │
│           █   █   █             │
│           █   █   █             │
│           █████   █             │
│           █   █   █             │
│           █   █   █             │
│           █   █ █████           │
│                                 │
│  █████ █   █ █████ ████  █████  │
│    █   █   █ █     █   █ █      │
│    █   █   █ █     █   █ █      │
│    █   █████ ████  ████  ████   │
│    █   █   █ █     █ █   █      │
│    █   █   █ █     █  █  █      │
│    █   █   █ █████ █   █ █████  │
│                                 │
│        made with RustCII        │
│                                 │
╰─────────────────────────────────╯
```

**No frame**: `rustcii --border none --compact --padding 0 "Rust"`

```text
████  █   █  ████ █████
█   █ █   █ █       █
█   █ █   █ █       █
████  █   █  ███    █
█ █   █   █     █   █
█  █  █   █     █   █
█   █  ███  ████    █
```

**Fixed size and alignment**: `rustcii --border double --align left --width 40 --height 13 "CLI"`

```text
╔══════════════════════════════════════╗
║                                      ║
║                                      ║
║    ████████  ██          ██████████  ║
║  ██          ██              ██      ║
║  ██          ██              ██      ║
║  ██          ██              ██      ║
║  ██          ██              ██      ║
║  ██          ██              ██      ║
║    ████████  ██████████  ██████████  ║
║                                      ║
║                                      ║
╚══════════════════════════════════════╝
```

**Bigger letters**: `rustcii --scale 2 --compact --border heavy "Hi"`

```text
┏━━━━━━━━━━━━━━━━━━━━━━━━━━┓
┃                          ┃
┃  ██      ██  ██████████  ┃
┃  ██      ██  ██████████  ┃
┃  ██      ██      ██      ┃
┃  ██      ██      ██      ┃
┃  ██      ██      ██      ┃
┃  ██      ██      ██      ┃
┃  ██████████      ██      ┃
┃  ██████████      ██      ┃
┃  ██      ██      ██      ┃
┃  ██      ██      ██      ┃
┃  ██      ██      ██      ┃
┃  ██      ██      ██      ┃
┃  ██      ██  ██████████  ┃
┃  ██      ██  ██████████  ┃
┃                          ┃
┗━━━━━━━━━━━━━━━━━━━━━━━━━━┛
```

## Options

| Option | Description | Default |
| --- | --- | --- |
| `[TEXT]...` | Words to render. `\n` is a line break. `-` reads stdin. | stdin |
| `-f, --file <PATH>` | Read the text from a file | |
| `-o, --output <PATH>` | Write the poster to a file instead of stdout | stdout |
| `-w, --width <N>` | Fixed poster width in columns (1 to 1000) | fit to content |
| `-H, --height <N>` | Fixed poster height in rows (1 to 1000) | fit to content |
| `-a, --align <A>` | `left`, `center`, `right` | `center` |
| `-v, --valign <A>` | `top`, `middle`, `bottom` (needs `--height`) | `middle` |
| `-p, --padding <N>` | Padding of N rows and 2N columns (0 to 10) | `1` |
| `--line-gap <N>` | Blank rows between lines of text (0 to 20) | `1` |
| `-b, --border <STYLE>` | `none`, `single`, `double`, `rounded`, `heavy`, `ascii`, `stars`, `hash` | `single` |
| `-t, --caption <TEXT>` | Small plain-text caption below the poster text | |
| `-s, --scale <N>` | Size multiplier (1 to 8) | `1` |
| `--spacing <N>` | Pixel columns between letters (0 to 10) | `1` |
| `--compact` | One column per pixel instead of two | off |
| `-F, --fill <CHAR>` | Character used for the letters | `█` |
| `--bg <CHAR>` | Character used for the background | space |
| `-d, --shadow` | Add a drop shadow | off |
| `--shadow-char <C>` | Shadow character (implies `--shadow`) | `░` |
| `-i, --invert` | Swap letter and background characters | off |
| `--ascii` | Plain ASCII preset: fill `#`, shadow `.`, `ascii` border | off |
| `-c, --color <LIST>` | Comma-separated colors cycled per line, or `rainbow` | none |
| `--border-color <C>` | Color of the frame | none |
| `--no-color` | Never emit ANSI colors | |
| `--force-color` | Emit colors even when not writing to a terminal | |
| `-h, --help` / `-V, --version` | Help / version | |

Options accept `--name value`, `--name=value` and, for short flags, `-w40`. Use `--` to pass text that starts with a dash: `rustcii -- "-5 degrees"`.

### WidthYOUR_USERNAM

By default the poster shrinks to fit its content, wrapping words at the width given by the `COLUMNS` environment variable, or **80 columns** if it is not set. Many shells do not export `COLUMNS`, so pass `--width "$(tput cols)"` if you want to use your full terminal:

```sh
rustcii --width "$(tput cols)" "Fill the whole terminal"
```

> `--width` fixes the poster to exactly that many columns. If the text cannot fit, RustCII tells you instead of printing a broken poster. Try a smaller `--scale`, `--compact` or `--padding`.

### Colors

`black`, `red`, `green`, `yellow`, `blue`, `magenta`, `cyan`, `white`, `gray`, plus the `bright-*` variants, or `rainbow`. With several colors, each rendered line of text gets the next color in the list:

```sh
rustcii --color red,yellow,green "Go\nGo\nGo"
rustcii --color rainbow --border-color gray "Rainbow"
```

Colors are only emitted when stdout is a terminal (or with `--force-color`), so redirected output stays clean.

### Supported characters

```text
A-Z  0-9  space  ! ? . , - _ : ; ' " + = / ( ) * # @ < > [ ]
```

Anything else is drawn as `?`. Lowercase letters and accented vowels, `ñ` and `ç` are mapped to their base letter. `¿` and `¡` are drawn as `?` and `!`.

## Recipes

```sh
# Save a poster to a file
rustcii --ascii --width 60 --output banner.txt "My Project"

# Use it as a comment banner
rustcii --ascii --border none --compact "TODO" | sed 's/^/\/\/ /'

# Render a file, left aligned, with a caption
rustcii --file notes.txt --align left --caption "my notes"

# Show a message after a long build
make && rustcii --color green "Done!"
```

## Development

```sh
cargo build            # debug build
cargo test             # unit tests (font, parser, renderer)
cargo fmt --all        # format
cargo clippy --all-targets -- -D warnings
cargo build --release  # optimized binary in target/release/rustcii
```

### Project layout

```text
src/
├── main.rs     entry point: input, output, exit codes
├── cli.rs      argument parser, Config and help text
├── font.rs     built-in 5x7 bitmap font
├── render.rs   wrapping, rasterizing, alignment and framing
└── style.rs    alignment, border and color types
```

### How it works

1. Each line of text is word-wrapped, measured in font pixels.
2. Every wrapped line is rasterized into a grid of `ink`, `shadow` and `empty` pixels.
3. Pixels become characters; `--scale` and `--compact` decide how many rows and columns each pixel takes.
4. Lines are aligned, padded, captioned and framed.

### Adding or changing glyphs

Glyphs live in `src/font.rs`. Each glyph is 7 rows of equal length where `#` is ink. The unit tests check that every supported character has a glyph and that its rows have a consistent width.

## Roadmap

- [ ] Additional fonts (slanted, outlined, thin)
- [ ] Gradient and per-letter colors
- [ ] Background fills and patterns
- [ ] More punctuation and symbols
- [ ] Prebuilt binaries via GitHub Releases

## Contributing

Issues and pull requests are welcome. Please run `cargo fmt`, `cargo clippy` and `cargo test` before opening a PR.

## License

[MIT](LICENSE)
