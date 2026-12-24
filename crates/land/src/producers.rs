//! Who produces a data file: the project whose types write it, the item there that carries its schema, and who
//! answers for it - rows of this base (data/producers.json, recorded with `ikb producer`), read so that a file
//! the schema check refuses names where to escalate (decision 2026-12-08-a-refused-schema-escalates-to-its-producer).
//! Read from the copy the plugin was installed with, else the one built in: never the network, for the guard
//! answers a tool call at once.

use serde::Deserialize;
use std::path::Path;

crate::realises!(
    crate::ideas::D_2026_12_08_A_REFUSED_SCHEMA_ESCALATES_TO_ITS_PRODUCER,
    "39f8498fae9697b0"
);

pub const BUILT_IN: &str = include_str!("../../../data/producers.json");

/// One producer row.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct Producer {
    /// The file's name (tables.toml), or the end of its path (oco/backlog.json).
    pub data_file: String,
    /// The producer's repository, OWNER/REPO.
    pub producer: String,
    /// The item in the producer's own base that carries its schema.
    pub item: Option<String>,
    /// Who answers for it, and how to reach them.
    pub owner: String,
    /// `none` when its reader, a tool outside the commons, publishes no schema: the file is not asked.
    #[serde(default)]
    pub schema: Option<String>,
}

impl Producer {
    /// Whether its reader publishes no schema to name (a tool outside the commons).
    pub fn publishes_none(&self) -> bool {
        self.schema.as_deref() == Some("none")
    }
}

/// The producers known: the plugin's copy (CLAUDE_PLUGIN_ROOT), else the built-in one; a copy that cannot be
/// read whole is said on standard error and the built-in one read instead.
pub fn known() -> Vec<Producer> {
    let Some(root) = std::env::var_os("CLAUDE_PLUGIN_ROOT") else {
        return built_in();
    };
    let file = Path::new(&root).join("data/producers.json");
    match std::fs::read_to_string(&file)
        .map_err(anyhow::Error::from)
        .and_then(|t| parse(&t))
    {
        Ok(rows) => rows,
        Err(e) => {
            eprintln!(
                "ideal-agent: {} could not be read ({e:#}); the producers built in are read",
                file.display()
            );
            built_in()
        }
    }
}

fn built_in() -> Vec<Producer> {
    parse(BUILT_IN).expect("data/producers.json is checked by tad and by the tests")
}

/// The rows of a producers file, one JSON object per line; a line that is not one fails, naming its number.
pub fn parse(text: &str) -> anyhow::Result<Vec<Producer>> {
    text.lines()
        .enumerate()
        .filter(|(_, l)| !l.trim().is_empty())
        .map(|(n, l)| serde_json::from_str(l).map_err(|e| anyhow::anyhow!("line {}: {e}", n + 1)))
        .collect()
}

/// The producer of the file at `path` (relative to its repository): the row whose data_file is its name or the
/// end of its path, the longest such row when more than one is.
pub fn of<'k>(known: &'k [Producer], path: &str) -> Option<&'k Producer> {
    known
        .iter()
        .filter(|p| {
            path.strip_suffix(p.data_file.as_str())
                .is_some_and(|rest| rest.is_empty() || rest.ends_with('/'))
        })
        .max_by_key(|p| p.data_file.len())
}

/// Where a refused file is to be escalated, in one sentence.
pub fn escalate(producer: Option<&Producer>, path: &str) -> String {
    let name = path.rsplit('/').next().unwrap_or(path);
    match producer {
        Some(p) => format!(
            "its producer is {}{} - escalate to its owner, {}; the work is theirs, not postponed",
            p.producer,
            p.item
                .as_deref()
                .map(|i| format!(" (item {i})"))
                .unwrap_or_default(),
            p.owner
        ),
        None => format!(
            "its producer is not recorded: find the project whose types write it and record it in \
             grenudi/ideal-agent (`ikb producer --data_file {path} --producer OWNER/REPO --item ID --owner WHO`; \
             its name alone, {name}, when every file so named is theirs), then escalate to its owner"
        ),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_built_in_rows_read_and_name_tad_engine_for_tables_toml() {
        // the rows recorded with `ikb producer` on 2026-12-08, from the producers' items
        let known = parse(BUILT_IN).unwrap();
        let p = of(&known, "tables.toml").expect("tables.toml is recorded");
        assert_eq!(p.producer, "creation-guidelines/tad-engine");
        assert_eq!(p.item.as_deref(), Some("schema-of-the-declaration"));
        assert_eq!(
            of(&known, "bases/x/idealkb.toml").map(|p| p.producer.as_str()),
            Some("grenudi/ideal-knowledge-base")
        );
    }

    #[test]
    fn a_line_that_is_not_a_row_fails_with_its_number() {
        let text = format!(
            "{}\n{{\"data_file\": 1}}\n",
            BUILT_IN.lines().next().unwrap()
        );
        let e = parse(&text).unwrap_err().to_string();
        assert!(e.starts_with("line 2:"), "{e}");
    }

    #[test]
    fn a_name_matches_whole_and_the_longest_row_wins() {
        // two rows of one name, as tad bases' backlog.json and an oco base's oco/backlog.json would be
        let row = |f: &str, p: &str| Producer {
            data_file: f.into(),
            producer: p.into(),
            item: None,
            owner: "o".into(),
            schema: None,
        };
        let known = vec![
            row("backlog.json", "a/one"),
            row("oco/backlog.json", "b/two"),
        ];
        assert_eq!(of(&known, "oco/backlog.json").unwrap().producer, "b/two");
        assert_eq!(of(&known, "data/backlog.json").unwrap().producer, "a/one");
        assert!(of(&known, "mybacklog.json").is_none());
    }

    #[test]
    fn escalation_names_producer_item_and_owner_or_how_to_record_one() {
        let p = Producer {
            data_file: "tables.toml".into(),
            producer: "creation-guidelines/tad-engine".into(),
            item: Some("schema-of-the-declaration".into()),
            owner: "tad-engine's builder".into(),
            schema: None,
        };
        let said = escalate(Some(&p), "tables.toml");
        assert!(said.contains("creation-guidelines/tad-engine (item schema-of-the-declaration)"));
        assert!(said.contains("tad-engine's builder"));
        let unknown = escalate(None, "conf/x.toml");
        assert!(
            unknown.contains("ikb producer --data_file conf/x.toml")
                && unknown.contains("its name alone, x.toml"),
            "{unknown}"
        );
    }
}
