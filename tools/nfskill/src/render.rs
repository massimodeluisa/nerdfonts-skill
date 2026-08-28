//! `render FILE...`: replaces `{{glyph:NAME}}` placeholders with characters from the snapshot.

use std::path::Path;

use regex::{Captures, Regex};

use crate::{read_text, tsv, write_text, Error};

const PLACEHOLDER: &str = r"\{\{glyph:([a-z0-9_-]+)\}\}";

pub fn run(root: &Path, files: &[String]) -> Result<(), Error> {
    if files.is_empty() {
        return Err(Error::Usage);
    }
    let table = tsv::load(root)?;
    for file in files {
        let path = root.join(file);
        let text = read_text(&path)?;
        let rendered = render_text(&text, &table)
            .map_err(|missing| Error::Data(format!("{file}: unknown glyph names {missing:?}")))?;
        write_text(&path, &rendered)?;
        println!("rendered {file}");
    }
    Ok(())
}

/// Replaces placeholders; returns the unknown names if any placeholder cannot be resolved.
pub fn render_text(text: &str, table: &tsv::Table) -> Result<String, Vec<String>> {
    // Invariant: the pattern is a literal that the unit tests compile.
    let pattern = Regex::new(PLACEHOLDER).expect("literal placeholder pattern");
    let mut missing = Vec::new();
    let rendered = pattern.replace_all(text, |caps: &Captures<'_>| match table.get(&caps[1]) {
        Some(glyph) => glyph.char.to_string(),
        None => {
            missing.push(caps[1].to_string());
            caps[0].to_string()
        }
    });
    if missing.is_empty() {
        Ok(rendered.into_owned())
    } else {
        Err(missing)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn table() -> tsv::Table {
        let (table, problems) = tsv::parse("name\tcode\tchar\nfa-heart\tf004\t\u{f004}\n");
        assert!(problems.is_empty());
        table
    }

    #[test]
    fn replaces_known_placeholders() {
        let out = render_text("a {{glyph:fa-heart}} b", &table()).unwrap();
        assert_eq!(out, "a \u{f004} b");
    }

    #[test]
    fn reports_unknown_placeholders() {
        let err = render_text("{{glyph:fa-nope}}", &table()).unwrap_err();
        assert_eq!(err, vec!["fa-nope".to_string()]);
    }
}
