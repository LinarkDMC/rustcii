//! RustCII: turn words into ASCII art posters, right from your terminal.

mod cli;
mod font;
mod render;
mod style;

use std::fs;
use std::io::{self, IsTerminal, Read, Write};
use std::process::ExitCode;

use cli::{Config, Parsed};

/// Errors reported to the user, with the exit code they map to.
enum AppError {
    /// Wrong command-line usage (exit code 2).
    Usage(String),
    /// Anything else that went wrong at runtime (exit code 1).
    Failure(String),
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match run(args) {
        Ok(()) => ExitCode::SUCCESS,
        Err(AppError::Usage(message)) => {
            eprintln!("rustcii: {message}");
            eprintln!("Try 'rustcii --help' for more information.");
            ExitCode::from(2)
        }
        Err(AppError::Failure(message)) => {
            eprintln!("rustcii: {message}");
            ExitCode::from(1)
        }
    }
}

fn run(args: Vec<String>) -> Result<(), AppError> {
    let cfg = match cli::parse(args).map_err(AppError::Usage)? {
        Parsed::Help => {
            println!("{}", cli::help());
            return Ok(());
        }
        Parsed::Version => {
            println!("rustcii {}", env!("CARGO_PKG_VERSION"));
            return Ok(());
        }
        Parsed::Run(cfg) => cfg,
    };

    let text = read_input(&cfg)?;
    let poster = render::render_poster(&cfg, &text, color_enabled(&cfg))
        .map_err(|error| AppError::Failure(error.to_string()))?;

    match &cfg.output {
        Some(path) => fs::write(path, format!("{poster}\n")).map_err(|error| {
            AppError::Failure(format!("cannot write '{}': {error}", path.display()))
        }),
        None => write_stdout(&poster),
    }
}

/// Gets the poster text from `--file`, the arguments or stdin.
fn read_input(cfg: &Config) -> Result<String, AppError> {
    if let Some(path) = &cfg.file {
        if !cfg.words.is_empty() {
            return Err(AppError::Usage(
                "give either TEXT or --file, not both".to_string(),
            ));
        }
        return fs::read_to_string(path).map_err(|error| {
            AppError::Failure(format!("cannot read '{}': {error}", path.display()))
        });
    }

    let wants_stdin = cfg.words.is_empty() || (cfg.words.len() == 1 && cfg.words[0] == "-");
    if !wants_stdin {
        // Allow a literal "\n" typed in the shell to act as a line break.
        return Ok(cfg.words.join(" ").replace("\\n", "\n"));
    }

    let stdin = io::stdin();
    if cfg.words.is_empty() && stdin.is_terminal() {
        return Err(AppError::Usage(
            "no text given (pass some words, use --file, or pipe text in)".to_string(),
        ));
    }
    let mut buffer = String::new();
    stdin
        .lock()
        .read_to_string(&mut buffer)
        .map_err(|error| AppError::Failure(format!("cannot read stdin: {error}")))?;
    Ok(buffer)
}

/// Colors are used only on a terminal (or when forced), and never when the
/// user opted out via `--no-color` or the `NO_COLOR` convention.
fn color_enabled(cfg: &Config) -> bool {
    if cfg.no_color || std::env::var_os("NO_COLOR").is_some_and(|value| !value.is_empty()) {
        return false;
    }
    cfg.force_color || (cfg.output.is_none() && io::stdout().is_terminal())
}

/// Prints to stdout, treating a closed pipe (`rustcii ... | head`) as success.
fn write_stdout(poster: &str) -> Result<(), AppError> {
    let mut stdout = io::stdout().lock();
    match writeln!(stdout, "{poster}") {
        Ok(()) => Ok(()),
        Err(error) if error.kind() == io::ErrorKind::BrokenPipe => Ok(()),
        Err(error) => Err(AppError::Failure(format!("cannot write to stdout: {error}"))),
    }
}
