//! Loader for `skills/nerd-fonts/data/glyphs.tsv`.

use std::collections::BTreeMap;
use std::path::Path;

use crate::{read_text, Error};

pub const RELATIVE_PATH: &str = "skills/nerd-fonts/data/glyphs.tsv";
pub const HEADER: &str = "name\tcode\tchar";
pub const EXPECTED_ROWS: usize = 10_995;

/// One named glyph: lowercase hex codepoint and the character itself.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Glyph {
    pub code: String,
    pub char: char,
}

/// Glyphs keyed by name (`md-folder`), sorted by name.
pub type Table = BTreeMap<String, Glyph>;

/// Parses TSV text, collecting every structural problem instead of stopping at the first.
pub fn parse(text: &str) -> (Table, Vec<String>) {
    let mut table = Table::new();
    let mut problems = Vec::new();
    let mut lines = text.lines();
    if lines.next() != Some(HEADER) {
        problems.push("glyphs.tsv: header must be name<TAB>code<TAB>char".to_string());
    }
    let mut previous: Option<String> = None;
    for (index, line) in lines.enumerate() {
        let number = index + 2;
        let fields: Vec<&str> = line.split('\t').collect();
        let [name, code, glyph] = fields.as_slice() else {
            problems.push(format!("glyphs.tsv line {number}: expected 3 fields"));
            continue;
        };
        let Some(parsed) = parse_code(code) else {
            problems.push(format!("glyphs.tsv line {number}: bad code {code:?}"));
            continue;
        };
        let mut chars = glyph.chars();
        match (chars.next(), chars.next()) {
            (Some(c), None) if c == parsed => {}
            _ => problems.push(format!(
                "glyphs.tsv line {number}: char does not match code {code}"
            )),
        }
        if previous.as_deref().is_some_and(|p| p >= *name) {
            problems.push(format!(
                "glyphs.tsv line {number}: rows are not sorted by name"
            ));
        }
        previous = Some((*name).to_string());
        table.insert(
            (*name).to_string(),
            Glyph {
                code: (*code).to_string(),
                char: parsed,
            },
        );
    }
    (table, problems)
}

/// Loads the bundled snapshot; any structural problem is an error.
pub fn load(root: &Path) -> Result<Table, Error> {
    let path = root.join(RELATIVE_PATH);
    let text = read_text(&path)?;
    let (table, problems) = parse(&text);
    if let Some(first) = problems.first() {
        return Err(Error::Data(format!(
            "{first} ({} problems in total)",
            problems.len()
        )));
    }
    Ok(table)
}

fn parse_code(code: &str) -> Option<char> {
    let valid = (4..=5).contains(&code.len())
        && code
            .bytes()
            .all(|byte| matches!(byte, b'0'..=b'9' | b'a'..=b'f'));
    if !valid {
        return None;
    }
    u32::from_str_radix(code, 16).ok().and_then(char::from_u32)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_valid_rows() {
        let text = "name\tcode\tchar\nfa-heart\tf004\t\u{f004}\nmd-folder\tf024b\t\u{f024b}\n";
        let (table, problems) = parse(text);
        assert!(problems.is_empty(), "{problems:?}");
        assert_eq!(table["md-folder"].char, '\u{f024b}');
        assert_eq!(table["fa-heart"].code, "f004");
    }

    #[test]
    fn reports_bad_code_and_mismatched_char() {
        let text = "name\tcode\tchar\nfa-heart\tzz\tx\nmd-x\tf004\tA\n";
        let (_, problems) = parse(text);
        assert_eq!(problems.len(), 2, "{problems:?}");
        assert!(problems[0].contains("bad code"));
        assert!(problems[1].contains("does not match"));
    }

    #[test]
    fn reports_unsorted_rows_and_bad_header() {
        let text = "wrong\nmd-b\tf004\t\u{f004}\nmd-a\tf005\t\u{f005}\n";
        let (_, problems) = parse(text);
        assert!(problems.iter().any(|p| p.contains("header")));
        assert!(problems.iter().any(|p| p.contains("not sorted")));
    }
}
