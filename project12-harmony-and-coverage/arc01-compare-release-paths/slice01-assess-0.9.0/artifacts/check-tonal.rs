//! Check the inventory against the published, unmodified Tonal text index.
//! No JavaScript execution or inference about musical behaviour.
use std::{collections::BTreeMap, env, fs};

fn main() {
    let index = fs::read_to_string(env::args().nth(1).expect("path to llms-api.txt")).unwrap();
    assert_eq!(index.lines().next(), Some("# tonal 6.20.2 API"));
    let mut source = BTreeMap::new();
    let mut lines = index.lines().peekable();
    let mut signatures = 0;
    while let Some(line) = lines.next() {
        let Some((name, _)) = line.split_once(['(', '<']) else {
            continue;
        };
        if name.is_empty() || !name.chars().all(|c| c.is_ascii_alphanumeric() || c == '.') {
            continue;
        }
        signatures += 1;
        let legacy = lines
            .peek()
            .is_some_and(|s| s.trim().starts_with("[deprecated]"));
        if let Some(previous) = source.insert(name.to_owned(), legacy) {
            assert_eq!(previous, legacy, "inconsistent overloads for {name}");
        }
    }
    assert_eq!(signatures, 287);
    assert_eq!(source.len(), 284);
    assert_eq!(source.values().filter(|&&v| v).count(), 13);
    let mut inventory = BTreeMap::new();
    let mut rows = BTreeMap::new();
    for row in include_str!("tonal-functions.md")
        .lines()
        .filter(|s| s.starts_with("| "))
    {
        let cells: Vec<_> = row.trim_matches('|').split('|').map(str::trim).collect();
        let [id, ns, names, finding, route, check] = cells[..] else {
            panic!("{row}")
        };
        if id == "ID" {
            continue;
        }
        assert!(
            !names.is_empty() && !route.is_empty() && !check.is_empty(),
            "{id}"
        );
        assert!(
            matches!(
                finding,
                "Sample" | "Partial" | "Diff" | "Gap" | "Review" | "Legacy"
            ),
            "{id}"
        );
        assert!(rows.insert(id, finding).is_none(), "repeated row {id}");
        for function in names.split_whitespace() {
            let key = if ns == "Root" {
                function.to_owned()
            } else {
                format!("{ns}.{function}")
            };
            assert!(
                inventory.insert(key.clone(), finding == "Legacy").is_none(),
                "duplicate {key}"
            );
        }
    }
    for (name, deprecated) in &source {
        assert_eq!(
            inventory.get(name),
            Some(deprecated),
            "missing or mislabelled {name}"
        );
    }
    for name in inventory.keys() {
        assert!(source.contains_key(name), "unknown name {name}");
    }
    println!(
        "{signatures} signatures, {} names (13 deprecated), {} rows",
        inventory.len(),
        rows.len()
    );
    for status in ["Sample", "Partial", "Diff", "Gap", "Review", "Legacy"] {
        println!(
            "{status} rows = {}",
            rows.values().filter(|&&s| s == status).count()
        );
    }
}
