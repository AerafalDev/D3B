//! The fake host's blueprints (U7, the owner, 2026-12-01): D3B's own blueprints as the Library lists them and the
//! editor draws them, and what a node of each kind takes beyond its pins, which `cargo test` writes to
//! `src/host/given-blueprints.json`, as it writes `src/bindings.ts`, so that `bun run dev` shows them without the back
//! end. They are ours, not the client's; the file is never edited.

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;

    use serde_json::{Value, json};

    use super::super::{blueprints, graph};
    use crate::bot::{self, Does, Id, Takes};

    /// What a node of `kind` takes beyond its pins, as `NodeView` says it: the pins its "+" adds, cases, a text.
    fn extras(kind: &str) -> Value {
        let takes = bot::kind(kind).map_or(&[][..], |it| it.takes);
        let mut extras = serde_json::Map::new();
        if let Some(adds) = graph::adds(&Does::Kind(Id(kind.to_owned()))) {
            extras.insert("adds".into(), json!(adds));
        }
        if takes.contains(&Takes::Cases) {
            extras.insert("takesCases".into(), json!(true));
        }
        if takes.contains(&Takes::Text) {
            extras.insert("takesText".into(), json!(true));
        }
        Value::Object(extras)
    }

    #[test]
    fn the_fake_hosts_blueprints_are_current() {
        let list = blueprints::list(None).unwrap_or_else(|error| panic!("D3B's blueprints do not read: {error:?}"));
        let given = bot::given().unwrap_or_else(|error| panic!("D3B's blueprints do not read: {error}"));
        let graphs: Vec<_> = given.iter().map(graph::graphs).collect();
        // Every kind the pickers offer, each once.
        let kinds: BTreeMap<String, Value> = json!(graphs)
            .as_array()
            .into_iter()
            .flatten()
            .flat_map(|blueprint| blueprint["graphs"].as_array().into_iter().flatten())
            .flat_map(|graph| graph["choices"].as_array().into_iter().flatten())
            .filter_map(|choice| choice["kind"].as_str())
            .map(|kind| (kind.to_owned(), extras(kind)))
            .collect();
        let json = serde_json::to_string(&json!({ "list": list, "graphs": graphs, "kinds": kinds }))
            .unwrap_or_else(|error| panic!("the fake host's blueprints do not write as JSON: {error}"));
        std::fs::write("../src/host/given-blueprints.json", json + "\n")
            .unwrap_or_else(|error| panic!("src/host/given-blueprints.json could not be written: {error}"));
    }
}
