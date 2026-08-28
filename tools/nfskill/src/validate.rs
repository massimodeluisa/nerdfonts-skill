//! `validate`: checks the skill tree and prints one `ERROR:` line per problem.

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

use regex::Regex;
use serde_json::Value;

use crate::{read_text, tsv, Error};

const SKILL_DIR: &str = "skills/nerd-fonts";
const SETS: &str =
    "cod|custom|dev|extra|fa|fae|iec|indent|indentation|linux|md|oct|pl|ple|pom|seti|weather";
const ROOT_DOCS: [&str; 5] = [
    "README.md",
    "AGENTS.md",
    "CONVENTIONS.md",
    "CONTRIBUTING.md",
    "CHANGELOG.md",
];

struct Patterns {
    name: Regex,
    name_line: Regex,
    description_line: Regex,
    glyph: Regex,
    pair: Regex,
    placeholder: Regex,
    link: Regex,
    version: Regex,
    frontmatter: Regex,
}

impl Patterns {
    fn new() -> Self {
        // Invariant: every pattern is a literal that the unit tests compile.
        let compile = |pattern: &str| Regex::new(pattern).expect("literal pattern");
        Self {
            name: compile(r"^[a-z0-9]+(-[a-z0-9]+)*$"),
            name_line: compile(r"(?m)^name: (.*)$"),
            description_line: compile(r"(?m)^description: (.*)$"),
            glyph: compile(&format!(r"\bnf-((?:{SETS})-[a-z0-9_]+)\b")),
            pair: compile(
                r"\|\s*`nf-([a-z0-9_-]+)`\s*\|\s*U\+([0-9A-Fa-f]{4,5})\s*\|\s*([^|\s]*)\s*\|",
            ),
            placeholder: compile(r"\{\{glyph:[^}]*\}\}"),
            link: compile(r"\]\(([^)\s]+)\)"),
            version: compile(r#"(?m)^\s+version: "([^"]+)""#),
            frontmatter: compile(r"(?s)\A---\n(.*?)\n---\n"),
        }
    }
}

pub fn run(root: &Path) -> Result<bool, Error> {
    let patterns = Patterns::new();
    let mut errors = Vec::new();
    let table = check_tsv(root, &mut errors)?;
    check_frontmatter(root, &patterns, &mut errors)?;
    check_manifests(root, &patterns, &mut errors)?;
    check_markdown(root, &patterns, table.as_ref(), &mut errors)?;
    for error in &errors {
        println!("ERROR: {error}");
    }
    if errors.is_empty() {
        println!("OK");
    }
    Ok(errors.is_empty())
}

fn check_tsv(root: &Path, errors: &mut Vec<String>) -> Result<Option<tsv::Table>, Error> {
    let path = root.join(tsv::RELATIVE_PATH);
    if !path.exists() {
        errors.push(format!("{}: missing", tsv::RELATIVE_PATH));
        return Ok(None);
    }
    let (table, problems) = tsv::parse(&read_text(&path)?);
    errors.extend(problems);
    if table.len() != tsv::EXPECTED_ROWS {
        errors.push(format!(
            "glyphs.tsv: {} rows, expected {}",
            table.len(),
            tsv::EXPECTED_ROWS
        ));
    }
    Ok(Some(table))
}

fn check_frontmatter(
    root: &Path,
    patterns: &Patterns,
    errors: &mut Vec<String>,
) -> Result<(), Error> {
    let path = root.join(SKILL_DIR).join("SKILL.md");
    if !path.exists() {
        errors.push(format!("{SKILL_DIR}/SKILL.md: missing"));
        return Ok(());
    }
    check_frontmatter_text(&read_text(&path)?, patterns, errors);
    Ok(())
}

fn check_frontmatter_text(text: &str, patterns: &Patterns, errors: &mut Vec<String>) {
    let Some(caps) = patterns.frontmatter.captures(text) else {
        errors.push("SKILL.md: frontmatter block missing".to_string());
        return;
    };
    let frontmatter = &caps[1];
    match patterns.name_line.captures(frontmatter) {
        None => errors.push("SKILL.md: name missing".to_string()),
        Some(name) => {
            let value = name[1].trim();
            if value != "nerd-fonts" {
                errors.push(format!(
                    "SKILL.md: name {value:?} must equal directory nerd-fonts"
                ));
            }
            if !patterns.name.is_match(value) || value.len() > 64 {
                errors.push(format!(
                    "SKILL.md: name {value:?} violates the Agent Skills name rules"
                ));
            }
        }
    }
    match patterns.description_line.captures(frontmatter) {
        None => errors.push("SKILL.md: description missing".to_string()),
        Some(description) => {
            let value = description[1].trim();
            if matches!(value, "" | "|" | ">" | ">-" | "|-") {
                errors.push("SKILL.md: description must be a single non-empty line".to_string());
            }
            let quoted = value.len() >= 2 && value.starts_with('"') && value.ends_with('"');
            if !quoted && value.contains(": ") {
                errors.push(
                    "SKILL.md: description contains ': ' and must be wrapped in double quotes"
                        .to_string(),
                );
            }
            let content = if quoted {
                &value[1..value.len() - 1]
            } else {
                value
            };
            let length = content.chars().count();
            if !(1..=1024).contains(&length) {
                errors.push(format!(
                    "SKILL.md: description is {length} chars, limit 1024"
                ));
            }
        }
    }
    let lines = text.lines().count();
    if lines >= 500 {
        errors.push(format!("SKILL.md: {lines} lines, must stay under 500"));
    }
}

fn check_manifests(
    root: &Path,
    patterns: &Patterns,
    errors: &mut Vec<String>,
) -> Result<(), Error> {
    let plugin_path = root.join(".claude-plugin/plugin.json");
    let marketplace_path = root.join(".claude-plugin/marketplace.json");
    for path in [&plugin_path, &marketplace_path] {
        if !path.exists() {
            errors.push(format!("{}: missing", path.display()));
            return Ok(());
        }
    }
    let plugin = read_json(&plugin_path)?;
    let marketplace = read_json(&marketplace_path)?;
    if plugin.get("name").and_then(Value::as_str) != Some("nerd-fonts") {
        errors.push("plugin.json: name must be nerd-fonts".to_string());
    }
    let entries = marketplace
        .get("plugins")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default();
    match entries.as_slice() {
        [entry] if entry.get("source").and_then(Value::as_str) == Some("./") => {
            if entry.get("version").is_some() {
                errors
                    .push("marketplace.json: the plugin entry must not pin a version".to_string());
            }
        }
        _ => errors.push(
            "marketplace.json: exactly one plugin entry with source './' expected".to_string(),
        ),
    }
    let skill_path = root.join(SKILL_DIR).join("SKILL.md");
    if skill_path.exists() {
        let text = read_text(&skill_path)?;
        let skill_version = patterns
            .version
            .captures(&text)
            .map(|caps| caps[1].to_string());
        let plugin_version = plugin
            .get("version")
            .and_then(Value::as_str)
            .map(str::to_string);
        if skill_version.is_some() && skill_version != plugin_version {
            errors.push("SKILL.md metadata.version and plugin.json version differ".to_string());
        }
    }
    Ok(())
}

fn read_json(path: &Path) -> Result<Value, Error> {
    serde_json::from_str(&read_text(path)?).map_err(|source| Error::Json {
        path: path.to_path_buf(),
        source,
    })
}

fn markdown_files(root: &Path) -> Result<Vec<PathBuf>, Error> {
    let skill_dir = root.join(SKILL_DIR);
    let mut files = vec![skill_dir.join("SKILL.md"), skill_dir.join("data/README.md")];
    let references = skill_dir.join("references");
    if references.is_dir() {
        let mut found: Vec<PathBuf> = std::fs::read_dir(&references)
            .map_err(|source| Error::Io {
                path: references.clone(),
                source,
            })?
            .filter_map(Result::ok)
            .map(|entry| entry.path())
            .filter(|path| path.extension().is_some_and(|ext| ext == "md"))
            .collect();
        found.sort();
        files.extend(found);
    }
    files.extend(ROOT_DOCS.iter().map(|name| root.join(name)));
    Ok(files.into_iter().filter(|path| path.exists()).collect())
}

fn check_markdown(
    root: &Path,
    patterns: &Patterns,
    table: Option<&tsv::Table>,
    errors: &mut Vec<String>,
) -> Result<(), Error> {
    let skill_dir = root.join(SKILL_DIR);
    for path in markdown_files(root)? {
        let text = read_text(&path)?;
        let label = path
            .strip_prefix(root)
            .unwrap_or(path.as_path())
            .display()
            .to_string();
        check_text(&label, &text, patterns, table, errors);
        if path.starts_with(&skill_dir) {
            check_links(&label, &path, &text, patterns, errors);
        }
    }
    Ok(())
}

/// Content checks that need no file system: em dashes, placeholders, glyph names, glyph pairs.
fn check_text(
    label: &str,
    text: &str,
    patterns: &Patterns,
    table: Option<&tsv::Table>,
    errors: &mut Vec<String>,
) {
    if text.contains('\u{2014}') {
        errors.push(format!("{label}: contains an em dash (U+2014)"));
    }
    if patterns.placeholder.is_match(text) {
        errors.push(format!("{label}: unrendered {{{{glyph:...}}}} placeholder"));
    }
    let Some(table) = table else {
        return;
    };
    let names: BTreeSet<&str> = patterns
        .glyph
        .captures_iter(text)
        .filter_map(|caps| caps.get(1).map(|m| m.as_str()))
        .collect();
    for name in names {
        if !table.contains_key(name) {
            errors.push(format!("{label}: unknown glyph nf-{name}"));
        }
    }
    for caps in patterns.pair.captures_iter(text) {
        let (name, code, glyph) = (&caps[1], &caps[2], &caps[3]);
        let Some(known) = table.get(name) else {
            continue;
        };
        if !known.code.eq_ignore_ascii_case(code) {
            errors.push(format!(
                "{label}: nf-{name} listed as U+{}, tsv says U+{}",
                code.to_uppercase(),
                known.code.to_uppercase()
            ));
        } else if !glyph.is_empty() && !is_single_char(glyph, known.char) {
            errors.push(format!(
                "{label}: glyph cell for nf-{name} does not match U+{}",
                code.to_uppercase()
            ));
        }
    }
}

fn is_single_char(text: &str, expected: char) -> bool {
    let mut chars = text.chars();
    matches!((chars.next(), chars.next()), (Some(c), None) if c == expected)
}

fn check_links(
    label: &str,
    path: &Path,
    text: &str,
    patterns: &Patterns,
    errors: &mut Vec<String>,
) {
    let parent = path.parent().unwrap_or(path);
    for caps in patterns.link.captures_iter(text) {
        let link = &caps[1];
        if link.starts_with("http://")
            || link.starts_with("https://")
            || link.starts_with("mailto:")
            || link.starts_with('#')
        {
            continue;
        }
        let target = parent.join(link.split('#').next().unwrap_or(link));
        if !target.exists() {
            errors.push(format!("{label}: broken link {link}"));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn table() -> tsv::Table {
        let (table, problems) = tsv::parse(
            "name\tcode\tchar\nfa-heart\tf004\t\u{f004}\noct-mark_github\tf408\t\u{f408}\n",
        );
        assert!(problems.is_empty());
        table
    }

    #[test]
    fn accepts_matching_pairs_and_known_names() {
        let mut errors = Vec::new();
        let text = "| `nf-fa-heart` | U+F004 | \u{f004} |\nUse nf-oct-mark_github here.\n";
        check_text("t.md", text, &Patterns::new(), Some(&table()), &mut errors);
        assert!(errors.is_empty(), "{errors:?}");
    }

    #[test]
    fn rejects_bad_pairs_names_placeholders_and_em_dash() {
        let mut errors = Vec::new();
        let text = "\u{2014} {{glyph:fa-heart}} nf-fa-nope\n| `nf-fa-heart` | U+F005 |  |\n| `nf-oct-mark_github` | U+F408 | \u{f004} |\n";
        check_text("t.md", text, &Patterns::new(), Some(&table()), &mut errors);
        assert_eq!(errors.len(), 5, "{errors:?}");
    }

    #[test]
    fn checks_frontmatter_rules() {
        let mut errors = Vec::new();
        let text = "---\nname: Nerd Fonts\ndescription: |\n---\n# Body\n";
        check_frontmatter_text(text, &Patterns::new(), &mut errors);
        assert!(errors.iter().any(|e| e.contains("must equal directory")));
        assert!(errors.iter().any(|e| e.contains("name rules")));
        assert!(errors.iter().any(|e| e.contains("single non-empty line")));
    }

    #[test]
    fn accepts_valid_frontmatter() {
        let mut errors = Vec::new();
        let text = "---\nname: nerd-fonts\ndescription: Use Nerd Fonts glyphs.\n---\n# Body\n";
        check_frontmatter_text(text, &Patterns::new(), &mut errors);
        assert!(errors.is_empty(), "{errors:?}");
    }

    #[test]
    fn rejects_unquoted_description_with_colon() {
        let mut errors = Vec::new();
        let text =
            "---\nname: nerd-fonts\ndescription: Use glyphs. Triggers: icon, glyph\n---\n# Body\n";
        check_frontmatter_text(text, &Patterns::new(), &mut errors);
        assert!(
            errors.iter().any(|e| e.contains("double quotes")),
            "{errors:?}"
        );
        errors.clear();
        let quoted = "---\nname: nerd-fonts\ndescription: \"Use glyphs. Triggers: icon, glyph\"\n---\n# Body\n";
        check_frontmatter_text(quoted, &Patterns::new(), &mut errors);
        assert!(errors.is_empty(), "{errors:?}");
    }
}
