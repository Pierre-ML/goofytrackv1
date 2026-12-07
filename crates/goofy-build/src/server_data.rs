//! What the build tells the server: the ids of the tracks it draws the Track of the Week among, the ids of the
//! mod's circuits, and a check of its catalogue of garage items against the script that lists them.

use std::fs;
use std::path::Path;

use anyhow::{Context, Result};
use serde_json::Value;

use crate::{files, js, paths};

/// Writes a list of ids the way the server's files have it (`JSON.stringify(ids, null, 1)` and a newline), only when
/// it changes (the files are committed, and the update script pulls over them).
pub fn write_ids(file: &Path, ids: &[String]) -> Result<()> {
    let new = Value::from(ids.to_vec());
    let kept: Option<Value> = fs::read_to_string(file).ok().and_then(|text| serde_json::from_str(&text).ok());
    if kept.as_ref().map(js::stringify) != Some(js::stringify(&new)) {
        files::write(file, format!("{}\n", js::stringify_indent(&new, 1)))?;
    }
    Ok(())
}

/// What a garage list of `apex-rarity.js` holds: the rarity of each item, in order.
#[derive(Debug, PartialEq)]
pub struct RarityList {
    pub kind: String,
    pub rarities: Vec<String>,
}

/// Reads the lists of items out of `apex-rarity.js` (`const ITEMS = { pattern: PATTERNS, ... }` and the lists
/// themselves, one item by line: `{ fr: '...', en: '...', rarity: 'common' }`).
pub fn rarity_lists(script: &str) -> Vec<RarityList> {
    let items = script
        .lines()
        .find(|line| line.trim_start().starts_with("const ITEMS = {"))
        .unwrap_or("");
    let pairs = regex::Regex::new(r"(\w+):\s*([A-Z]+)").expect("a valid pattern");
    let rarity = regex::Regex::new(r"rarity:\s*'(\w+)'").expect("a valid pattern");
    let inner = items.split_once('{').map(|(_, rest)| rest).unwrap_or("");
    pairs
        .captures_iter(inner)
        .map(|pair| {
            let list = format!("const {} = [", &pair[2]);
            let mut rarities = Vec::new();
            let mut inside = false;
            for line in script.lines() {
                if inside {
                    if line.trim() == "];" {
                        break;
                    }
                    if line.trim_start().starts_with("{ fr:") {
                        rarities.push(rarity.captures(line).map(|c| c[1].to_string()).unwrap_or_default());
                    }
                } else if line.trim_start().starts_with(&list) {
                    inside = true;
                }
            }
            RarityList {
                kind: pair[1].to_string(),
                rarities,
            }
        })
        .collect()
}

/// The problems between the server's catalogue of items (`catalogue.json`) and the script that lists them: an
/// item the script does not have, or has with another rarity, or one the catalogue does not have.
/// The catalogue used to be written by running the script; it is now kept as a file, so the build only checks it.
pub fn catalogue_problems(catalogue: &Value, lists: &[RarityList]) -> Vec<String> {
    let mut problems = Vec::new();
    let mut seen = vec![0usize; lists.len()];
    for item in catalogue.as_array().map(Vec::as_slice).unwrap_or_default() {
        let id = item["id"].as_str().unwrap_or("");
        let found = id.split_once(':').and_then(|(kind, index)| {
            let at = lists.iter().position(|list| list.kind == kind)?;
            let index: usize = index.parse().ok()?;
            Some((at, index))
        });
        match found.and_then(|(at, index)| lists[at].rarities.get(index).map(|rarity| (at, rarity))) {
            None => problems.push(format!("\"{id}\" is not in apex-rarity.js")),
            Some((at, rarity)) => {
                seen[at] += 1;
                if item["rarity"].as_str() != Some(rarity.as_str()) {
                    problems.push(format!(
                        "\"{id}\" is {} in the catalogue and {rarity} in apex-rarity.js",
                        item["rarity"]
                    ));
                }
            }
        }
    }
    for (list, seen) in lists.iter().zip(seen) {
        if seen < list.rarities.len() {
            problems.push(format!(
                "apex-rarity.js has {} {} items, the catalogue {seen}",
                list.rarities.len(),
                list.kind
            ));
        }
    }
    problems
}

/// Warns about what the catalogue and apex-rarity.js do not agree on.
pub fn check_catalogue() -> Result<()> {
    let file = paths::catalogue_json();
    let text = match fs::read_to_string(&file) {
        Ok(text) => text,
        Err(_) => {
            eprintln!("warning: {} not found: the server's catalogue is not checked", file.display());
            return Ok(());
        }
    };
    let catalogue: Value = serde_json::from_str(&text).with_context(|| format!("{} is not valid JSON", file.display()))?;
    let script = files::read_text(&paths::rarity_script())?;
    for problem in catalogue_problems(&catalogue, &rarity_lists(&script)) {
        eprintln!("warning: {}: {problem}", file.display());
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    const SCRIPT: &str = "  const PATTERNS = [\n    { fr: 'A', en: 'A', rarity: 'common' },\n    { fr: 'B', en: 'B', rarity: 'rare', unlock: 'x' },\n  ];\n  const BODIES = [\n    // note\n    { fr: 'C', en: 'C', rarity: 'mythic' },\n  ];\n  const ITEMS = { pattern: PATTERNS, body: BODIES };\n";

    #[test]
    fn the_lists_are_read_from_the_script() {
        let lists = rarity_lists(SCRIPT);
        assert_eq!(
            lists,
            vec![
                RarityList {
                    kind: "pattern".into(),
                    rarities: vec!["common".into(), "rare".into()]
                },
                RarityList {
                    kind: "body".into(),
                    rarities: vec!["mythic".into()]
                }
            ]
        );
    }

    #[test]
    fn a_catalogue_that_matches_has_no_problem() {
        let catalogue =
            json!([{"id": "pattern:0", "rarity": "common"}, {"id": "pattern:1", "rarity": "rare"}, {"id": "body:0", "rarity": "mythic"}]);
        assert!(catalogue_problems(&catalogue, &rarity_lists(SCRIPT)).is_empty());
    }

    #[test]
    fn the_differences_are_reported() {
        let catalogue =
            json!([{"id": "pattern:0", "rarity": "rare"}, {"id": "pattern:5", "rarity": "common"}, {"id": "wing:0", "rarity": "common"}]);
        let problems = catalogue_problems(&catalogue, &rarity_lists(SCRIPT));
        assert_eq!(problems.len(), 5);
        assert!(problems[0].contains("pattern:0"));
        assert!(problems.iter().any(|p| p.contains("\"wing:0\" is not in")));
        assert!(problems.iter().any(|p| p.contains("has 1 body items, the catalogue 0")));
    }

    #[test]
    fn ids_are_written_only_when_they_change() {
        let dir = std::env::temp_dir().join("goofy-build-test-ids");
        let _ = fs::remove_dir_all(&dir);
        let file = dir.join("data/ids.json");
        write_ids(&file, &["a".into(), "b".into()]).unwrap();
        assert_eq!(fs::read_to_string(&file).unwrap(), "[\n \"a\",\n \"b\"\n]\n");
        // a file with the same ids is left as it is, whatever its layout
        fs::write(&file, "[\"a\",\"b\"]").unwrap();
        write_ids(&file, &["a".into(), "b".into()]).unwrap();
        assert_eq!(fs::read_to_string(&file).unwrap(), "[\"a\",\"b\"]");
        write_ids(&file, &["a".into()]).unwrap();
        assert_eq!(fs::read_to_string(&file).unwrap(), "[\n \"a\"\n]\n");
        fs::remove_dir_all(&dir).unwrap();
    }
}
