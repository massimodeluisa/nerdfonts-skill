//! `sets`: prints codepoint ranges and counts per set prefix from the snapshot.

use std::collections::BTreeMap;
use std::path::Path;

use crate::{tsv, Error};

pub fn run(root: &Path) -> Result<(), Error> {
    let table = tsv::load(root)?;
    print!("{}", summarize(&table));
    Ok(())
}

/// One line per prefix, `prefix: U+LO to U+HI (count)`, then the total.
pub fn summarize(table: &tsv::Table) -> String {
    let mut ranges: BTreeMap<&str, (u32, u32, usize)> = BTreeMap::new();
    for (name, glyph) in table {
        let prefix = name.split('-').next().unwrap_or(name.as_str());
        let code = u32::from(glyph.char);
        let entry = ranges.entry(prefix).or_insert((code, code, 0));
        entry.0 = entry.0.min(code);
        entry.1 = entry.1.max(code);
        entry.2 += 1;
    }
    let mut out = String::new();
    for (prefix, (low, high, count)) in &ranges {
        out.push_str(&format!(
            "{prefix}: U+{low:04X} to U+{high:04X} ({count})\n"
        ));
    }
    out.push_str(&format!("total {}\n", table.len()));
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn summarizes_ranges_per_prefix() {
        let (table, _) = tsv::parse(
            "name\tcode\tchar\nfa-check\tf00c\t\u{f00c}\nfa-heart\tf004\t\u{f004}\nmd-folder\tf024b\t\u{f024b}\n",
        );
        assert_eq!(
            summarize(&table),
            "fa: U+F004 to U+F00C (2)\nmd: U+F024B to U+F024B (1)\ntotal 3\n"
        );
    }
}
