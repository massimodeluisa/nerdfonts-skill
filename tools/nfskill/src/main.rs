//! Repository tooling for the nerd-fonts agent skill.
//!
//! Subcommands: `snapshot`, `validate`, `render`, `icons`, `sets`. Run from the repository root.

mod icons;
mod render;
mod sets;
mod snapshot;
mod tsv;
mod validate;

use std::fmt;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

const USAGE: &str =
    "usage: nfskill <snapshot GLYPHNAMES_JSON | validate | render FILE... | icons SPEC OUTPUT | sets>";

/// Errors that stop a subcommand.
#[derive(Debug)]
pub enum Error {
    /// A file could not be read or written.
    Io {
        path: PathBuf,
        source: std::io::Error,
    },
    /// A JSON document could not be parsed.
    Json {
        path: PathBuf,
        source: serde_json::Error,
    },
    /// Input data violated an invariant.
    Data(String),
    /// The command line was wrong.
    Usage,
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Error::Io { path, source } => write!(f, "{}: {source}", path.display()),
            Error::Json { path, source } => write!(f, "{}: {source}", path.display()),
            Error::Data(message) => f.write_str(message),
            Error::Usage => f.write_str(USAGE),
        }
    }
}

impl std::error::Error for Error {}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match run(&args) {
        Ok(true) => ExitCode::SUCCESS,
        Ok(false) => ExitCode::FAILURE,
        Err(error) => {
            eprintln!("error: {error}");
            ExitCode::FAILURE
        }
    }
}

/// Dispatches a subcommand; `Ok(false)` means validation found problems.
fn run(args: &[String]) -> Result<bool, Error> {
    let root = Path::new(".");
    match args.first().map(String::as_str) {
        Some("snapshot") => {
            let json = args.get(1).ok_or(Error::Usage)?;
            snapshot::run(Path::new(json))?;
            Ok(true)
        }
        Some("validate") => validate::run(root),
        Some("render") => {
            render::run(root, &args[1..])?;
            Ok(true)
        }
        Some("icons") => {
            let (spec, output) = match (args.get(1), args.get(2)) {
                (Some(spec), Some(output)) => (spec, output),
                _ => return Err(Error::Usage),
            };
            icons::run(root, Path::new(spec), Path::new(output))?;
            Ok(true)
        }
        Some("sets") => {
            sets::run(root)?;
            Ok(true)
        }
        _ => Err(Error::Usage),
    }
}

/// Reads a UTF-8 text file, attaching the path to any error.
pub fn read_text(path: &Path) -> Result<String, Error> {
    std::fs::read_to_string(path).map_err(|source| Error::Io {
        path: path.to_path_buf(),
        source,
    })
}

/// Writes a text file, attaching the path to any error.
pub fn write_text(path: &Path, text: &str) -> Result<(), Error> {
    std::fs::write(path, text).map_err(|source| Error::Io {
        path: path.to_path_buf(),
        source,
    })
}
