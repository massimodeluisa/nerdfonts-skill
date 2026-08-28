//! `snapshot GLYPHNAMES_JSON`: prints the TSV snapshot for an upstream `glyphnames.json`.

use std::path::Path;

use serde_json::Value;

use crate::{read_text, tsv, Error};

pub fn run(json_path: &Path) -> Result<(), Error> {
    let text = read_text(json_path)?;
    let value: Value = serde_json::from_str(&text).map_err(|source| Error::Json {
        path: json_path.to_path_buf(),
        source,
    })?;
    if let Some(meta) = value.get("METADATA") {
        eprintln!(
            "glyphnames.json version {} date {}",
            meta["version"], meta["date"]
        );
    }
    print!("{}", to_tsv(&value)?);
    Ok(())
}

/// Converts the JSON object to sorted TSV text with the standard header.
pub fn to_tsv(value: &Value) -> Result<String, Error> {
    let object = value
        .as_object()
        .ok_or_else(|| Error::Data("glyphnames.json: top level is not an object".to_string()))?;
    let mut names: Vec<&String> = object
        .keys()
        .filter(|key| key.as_str() != "METADATA")
        .collect();
    names.sort();
    let mut out = String::from(tsv::HEADER);
    out.push('\n');
    for name in names {
        let entry = &object[name];
        let code = entry
            .get("code")
            .and_then(Value::as_str)
            .ok_or_else(|| Error::Data(format!("{name}: missing code")))?;
        let glyph = entry
            .get("char")
            .and_then(Value::as_str)
            .ok_or_else(|| Error::Data(format!("{name}: missing char")))?;
        out.push_str(&format!("{name}\t{code}\t{glyph}\n"));
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sorts_rows_and_drops_metadata() {
        let json = format!(
            r#"{{"METADATA":{{"version":"3.5.1"}},"md-folder":{{"char":"{}","code":"f024b"}},"fa-heart":{{"char":"{}","code":"f004"}}}}"#,
            '\u{f024b}', '\u{f004}'
        );
        let value: Value = serde_json::from_str(&json).unwrap();
        let expected = format!(
            "name\tcode\tchar\nfa-heart\tf004\t{}\nmd-folder\tf024b\t{}\n",
            '\u{f004}', '\u{f024b}'
        );
        assert_eq!(to_tsv(&value).unwrap(), expected);
    }
}
