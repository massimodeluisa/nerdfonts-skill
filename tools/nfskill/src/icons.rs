//! `icons SPEC OUTPUT`: generates `references/common-icons.md` from the spec's appendix A.

use std::collections::HashSet;
use std::path::Path;

use regex::Regex;

use crate::{read_text, tsv, write_text, Error};

const GROUP: &str = r"(?m)^(.+?) \((\d+)\):\n(.+?)$";
const INTRO: &str = "# Common icons\n\nData: Nerd Fonts v3.5.1 (`../data/glyphs.tsv`), retrieved 2026-08-28. Source: upstream `glyphnames.json`. These names cover everyday CLI, prompt, editor, git, language, OS, web and status needs; the full set is in [`../data/glyphs.tsv`](../data/glyphs.tsv).\n";

pub fn run(root: &Path, spec: &Path, output: &Path) -> Result<(), Error> {
    let table = tsv::load(root)?;
    let text = read_text(spec)?;
    let appendix = text
        .split("## Appendix A")
        .nth(1)
        .and_then(|rest| rest.split("## Appendix B").next())
        .ok_or_else(|| Error::Data("spec: appendix A not found".to_string()))?;
    let (markdown, rows) = build(appendix, &table)
        .map_err(|missing| Error::Data(format!("unknown glyph names {missing:?}")))?;
    write_text(output, &markdown)?;
    println!("rows {rows}");
    Ok(())
}

/// Builds the Markdown; returns the names missing from the table if any.
pub fn build(appendix: &str, table: &tsv::Table) -> Result<(String, usize), Vec<String>> {
    // Invariant: the pattern is a literal that the unit tests compile.
    let group = Regex::new(GROUP).expect("literal group pattern");
    let mut out = String::from(INTRO);
    let mut rows = 0;
    let mut missing = Vec::new();
    for caps in group.captures_iter(appendix) {
        out.push_str(&format!(
            "\n## {}\n\n| Name | Codepoint | Glyph |\n|------|-----------|-------|\n",
            &caps[1]
        ));
        let mut seen = HashSet::new();
        for name in caps[3].split_whitespace() {
            if !seen.insert(name) {
                continue;
            }
            match table.get(name) {
                Some(glyph) => {
                    out.push_str(&format!(
                        "| `nf-{name}` | U+{} | {} |\n",
                        glyph.code.to_uppercase(),
                        glyph.char
                    ));
                    rows += 1;
                }
                None => missing.push(name.to_string()),
            }
        }
    }
    if missing.is_empty() {
        Ok((out, rows))
    } else {
        Err(missing)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn builds_grouped_tables() {
        let (table, _) =
            tsv::parse("name\tcode\tchar\nfa-heart\tf004\t\u{f004}\nmd-folder\tf024b\t\u{f024b}\n");
        let appendix = "Status (2):\nfa-heart md-folder fa-heart\n\nOther (1):\nmd-folder\n";
        let (markdown, rows) = build(appendix, &table).unwrap();
        assert_eq!(rows, 3);
        assert!(markdown.contains("## Status\n"));
        assert!(markdown.contains("| `nf-md-folder` | U+F024B | \u{f024b} |"));
    }

    #[test]
    fn reports_missing_names() {
        let (table, _) = tsv::parse("name\tcode\tchar\nfa-heart\tf004\t\u{f004}\n");
        let err = build("Group (1):\nfa-nope\n", &table).unwrap_err();
        assert_eq!(err, vec!["fa-nope".to_string()]);
    }
}
