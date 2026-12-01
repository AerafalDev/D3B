use serde_json::json;

use super::*;
use crate::bot::blueprint::{End, Wire};
use crate::bot::json::{read, tests::HARVEST};

fn id(text: &str) -> Id {
    Id(text.to_owned())
}

fn harvest() -> Blueprint {
    read(HARVEST).unwrap_or_else(|error| panic!("{error}"))
}

fn found_in(blueprint: &Blueprint, expected: impl IntoIterator<Item = Problem>) {
    let found = problems(blueprint);
    for problem in expected {
        assert!(found.contains(&problem), "{problem:?} not in {found:?}");
    }
}

#[test]
fn a_whole_blueprint_has_no_problem() {
    assert_eq!(problems(&harvest()), []);
}

#[test]
fn a_malformed_id_is_a_problem_wherever_it_is() {
    let mut blueprint = harvest();
    blueprint.id = id("Automatic harvest");
    blueprint.variables[0].id = id("Zone");
    blueprint.graphs[1].id = id("bank!");
    blueprint.graphs[0].nodes[0].id = id("N1");
    let bad = ["Automatic harvest", "Zone", "bank!", "N1"];
    found_in(&blueprint, bad.map(|bad| Problem::MalformedId { id: id(bad) }));
}

#[test]
fn an_id_given_twice_is_a_problem() {
    let mut blueprint = harvest();
    blueprint.variables[1].id = id("zone");
    blueprint.graphs[1].id = id("events");
    blueprint.graphs[0].nodes[1].id = id("n1");
    let node = Problem::NodeTwice {
        graph: id("events"),
        node: id("n1"),
    };
    let graph = Problem::GraphTwice { graph: id("events") };
    found_in(
        &blueprint,
        [Problem::VariableTwice { variable: id("zone") }, graph, node],
    );
}

/// Events of mine, a pure function with exits and locals, and another function, each with problems.
const MINE: &str = r#"{"schema": 1, "id": "b", "name": "B", "version": 1,
  "variables": [{"id": "n", "name": "N", "type": "number", "default": 0}],
  "events": [{"id": "empty", "name": "Empty", "inputs": [{"id": "zone", "name": "Zone", "type": "zone"},
                                                         {"id": "zone", "name": "Zone", "type": "zone"},
                                                         {"id": "failed", "name": "Failed", "type": "bool"},
                                                         {"id": "then", "name": "Then", "type": "bool"}]},
             {"id": "empty", "name": "Empty again"}, {"id": "full", "name": "Full"}],
  "graphs": [
    {"id": "events", "name": "Events", "nodes": [
      {"id": "e1", "kind": "my_event", "options": {"event": "empty"}},
      {"id": "e2", "kind": "my_event", "options": {"event": "empty"}},
      {"id": "e3", "kind": "my_event", "options": {"event": "gone"}}, {"id": "e4", "kind": "my_event"},
      {"id": "e5", "kind": "my_event", "options": {"event": "full"}},
      {"id": "g", "get": "tries"}]},
    {"id": "f", "name": "F", "function": {"outputs": [{"id": "y", "name": "Y", "type": "number"}],
      "exits": [{"id": "full", "name": "Full"}, {"id": "full", "name": "Full"}, {"id": "done", "name": "Done"},
                {"id": "y", "name": "Y"}],
      "locals": [{"id": "tries", "name": "Tries", "type": "number", "default": "x"},
                 {"id": "n", "name": "N", "type": "number"}, {"id": "done", "name": "Done", "type": "bool"}],
      "pure": true},
     "nodes": [{"id": "in", "kind": "entry"}, {"id": "r", "kind": "result", "inputs": {"y": 1}},
               {"id": "say", "kind": "notify", "inputs": {"text": ""}},
               {"id": "x1", "kind": "return_exit", "options": {"exit": "gone"}}, {"id": "t", "get": "tries"}]},
    {"id": "f2", "name": "F2", "function": {}, "nodes": [{"id": "r2", "kind": "result"}, {"id": "x2", "kind": "return_exit"}]}
  ]}"#;

#[test]
fn events_of_mine_exits_locals_and_pure_functions_have_their_problems() {
    let blueprint = read(MINE).unwrap_or_else(|error| panic!("{error}"));
    let twice = |graph: &str, parameter: &str| Problem::ParameterTwice {
        graph: id(graph),
        parameter: id(parameter),
    };
    let on = |graph: &str, node: &str| (id(graph), id(node));
    let ((g1, e2), (g2, e3), (g3, e4), (g4, g), (g5, say), (g6, x1), (g7, r2), (g8, x2)) = (
        on("events", "e2"),
        on("events", "e3"),
        on("events", "e4"),
        on("events", "g"),
        on("f", "say"),
        on("f", "x1"),
        on("f2", "r2"),
        on("f2", "x2"),
    );
    let expected = [
        twice("empty", "zone"),
        Problem::OwnEventTwice { event: id("empty") },
        twice("f", "full"),
        twice("f", "done"),
        twice("f", "y"),
        twice("f", "n"),
        Problem::DefaultNotOfType { variable: id("tries") },
        Problem::EventTwice { graph: g1, node: e2 },
        Problem::NoSuchEvent {
            graph: g2,
            node: e3,
            event: id("gone"),
        },
        Problem::OptionMissing {
            graph: g3,
            node: e4,
            option: id("event"),
        },
        Problem::NoSuchVariable {
            graph: g4,
            node: g,
            variable: id("tries"),
        },
        Problem::NotPure { graph: g5, node: say },
        Problem::NotPure {
            graph: g6.clone(),
            node: x1.clone(),
        },
        Problem::NoSuchExit {
            graph: g6,
            node: x1,
            exit: id("gone"),
        },
        Problem::OutOfPlace { graph: g7, node: r2 },
        Problem::OptionMissing {
            graph: g8,
            node: x2,
            option: id("exit"),
        },
    ];
    found_in(&blueprint, expected);
    let found = problems(&blueprint);
    let not = [
        twice("empty", "failed"),
        twice("f", "done"),
        Problem::EventTwice {
            graph: id("events"),
            node: id("e3"),
        },
        Problem::EventTwice {
            graph: id("events"),
            node: id("e5"),
        },
    ];
    // An event's input clashes with its node's `then` only, a local with no pin; each event is held once.
    assert_eq!(
        found.iter().filter(|it| not[1..].contains(it)).count(),
        1,
        "the exit `done`, not the local"
    );
    assert!(
        !found.contains(&not[0]) && !found.contains(&not[2]) && !found.contains(&not[3]),
        "{found:?}"
    );
    assert!(found.contains(&twice("empty", "then")));
    let (graph, node) = on("f", "in");
    assert!(
        !found.contains(&Problem::NotPure { graph, node }),
        "a pure function's entry has no flow"
    );
    let (graph, node) = on("f", "t");
    let variable = id("tries");
    assert!(
        !found.contains(&Problem::NoSuchVariable { graph, node, variable }),
        "its own local"
    );
}

#[test]
fn a_function_parameter_given_twice_is_a_problem() {
    let mut blueprint = harvest();
    let bank = |blueprint: &mut Blueprint| blueprint.graphs[1].function.take().unwrap_or_else(|| panic!("a bank"));
    let mut signature = bank(&mut blueprint);
    signature.inputs.push(signature.inputs[0].clone());
    blueprint.graphs[1].function = Some(signature);
    let twice = Problem::ParameterTwice {
        graph: id("empty_at_bank"),
        parameter: id("bank"),
    };
    assert_eq!(problems(&blueprint), [twice]);
    // An output may share an input's id: they are read on either side of the call.
    let mut signature = bank(&mut blueprint);
    signature.outputs.extend(signature.inputs.pop());
    blueprint.graphs[1].function = Some(signature);
    assert_eq!(problems(&blueprint), []);
    // Nor the id of a pin the function's entry, returns and calls have.
    let mut signature = bank(&mut blueprint);
    signature.outputs[0].id = id("reason");
    blueprint.graphs[1].function = Some(signature);
    let reserved = Problem::ParameterTwice {
        graph: id("empty_at_bank"),
        parameter: id("reason"),
    };
    assert_eq!(problems(&blueprint), [reserved]);
}

#[test]
fn a_default_its_type_does_not_hold_is_a_problem() {
    let mut blueprint = harvest();
    blueprint.variables[1].default = json!("ninety");
    let problem = Problem::DefaultNotOfType { variable: id("pods") };
    // `pods` is the bank block's: changed, it is no longer the block's either (ADR 0060).
    assert_eq!(problems(&blueprint), [problem, not_the_blocks()]);
}

/// The bank block's `pods` changed, which is the block's no longer.
fn not_the_blocks() -> Problem {
    Problem::NotTheBlocks { variable: id("pods") }
}

#[test]
fn a_block_s_setting_changed_is_a_problem_and_held_as_declared_is_none() {
    assert_eq!(problems(&harvest()), []);
    for change in [
        |pods: &mut crate::bot::Variable| pods.default = json!(70),
        |pods: &mut crate::bot::Variable| pods.bounds = Some([30, 100]),
        |pods: &mut crate::bot::Variable| pods.per_character = false,
        |pods: &mut crate::bot::Variable| pods.memory = true,
        |pods: &mut crate::bot::Variable| {
            pods.value_type = crate::bot::ValueType::Number;
            pods.bounds = None;
        },
        |pods: &mut crate::bot::Variable| {
            pods.list = true;
            pods.bounds = None;
            pods.default = json!([90]);
        },
    ] {
        let mut blueprint = harvest();
        change(&mut blueprint.variables[1]);
        assert_eq!(problems(&blueprint), [not_the_blocks()]);
    }
}

#[test]
fn a_default_list_or_ranges_its_type_does_not_hold_or_whose_rows_overlap_is_a_problem() {
    let mut blueprint = harvest();
    let harvests = &mut blueprint.variables[2];
    harvests.list = true;
    let not = Problem::DefaultNotOfType {
        variable: id("harvests"),
    };
    assert_eq!(problems(&blueprint), [not]);
    blueprint.variables[2].default = json!([0, 5000]);
    assert_eq!(problems(&blueprint), []);
    blueprint.variables[2].ranges = true;
    let row = |from, to| json!({"from": from, "to": to, "value": [5000]});
    blueprint.variables[2].default = json!([row(1, 50), row(50, 200)]);
    let overlap = Problem::DefaultRangesOverlap {
        variable: id("harvests"),
    };
    assert_eq!(problems(&blueprint), [overlap]);
    blueprint.variables[2].default = json!([row(1, 49), row(50, 200)]);
    assert_eq!(problems(&blueprint), []);
}

#[test]
fn bounds_on_a_list_of_numbers_are_wrong() {
    let mut blueprint = harvest();
    blueprint.variables[1].list = true;
    blueprint.variables[1].default = json!([90]);
    assert_eq!(
        problems(&blueprint),
        [Problem::WrongBounds { variable: id("pods") }, not_the_blocks()]
    );
}

#[test]
fn wrong_bounds_are_a_problem() {
    for (variable, bounds) in [(0, [0, 10]), (1, [50, 40]), (1, [-1, 100]), (1, [10, 101])] {
        let mut blueprint = harvest();
        blueprint.variables[variable].bounds = Some(bounds);
        let problem = Problem::WrongBounds {
            variable: blueprint.variables[variable].id.clone(),
        };
        let expected: Vec<_> = [problem]
            .into_iter()
            .chain((variable == 1).then(not_the_blocks))
            .collect();
        assert_eq!(problems(&blueprint), expected, "{bounds:?}");
    }
}

#[test]
fn a_default_out_of_its_bounds_is_a_problem_at_either_end_and_the_bounds_are_included() {
    let out = || vec![Problem::DefaultOutOfBounds { variable: id("pods") }];
    let cases = [
        (9, [10, 100], out()),
        (100, [10, 99], out()),
        (10, [10, 100], vec![]),
        (100, [10, 100], vec![]),
    ];
    for (default, bounds, expected) in cases.into_iter().chain([(50, [50, 50], vec![]), (0, [0, 100], vec![])]) {
        let mut blueprint = harvest();
        blueprint.variables[1].default = json!(default);
        blueprint.variables[1].bounds = Some(bounds);
        let expected: Vec<_> = expected.into_iter().chain([not_the_blocks()]).collect();
        assert_eq!(problems(&blueprint), expected, "{default} in {bounds:?}");
    }
}

#[test]
fn a_node_on_a_variable_the_blueprint_lacks_is_a_problem() {
    let mut blueprint = harvest();
    blueprint.graphs[0].nodes[1].does = Does::Set(id("bank"));
    let problem = Problem::NoSuchVariable {
        graph: id("events"),
        node: id("n2"),
        variable: id("bank"),
    };
    assert_eq!(problems(&blueprint), [problem]);
}

#[test]
fn a_call_to_no_function_is_a_problem() {
    for callee in ["sit_down", "events"] {
        let mut blueprint = harvest();
        blueprint.graphs[0].nodes[3].does = Does::Call(id(callee));
        let problem = Problem::NoSuchFunction {
            graph: id("events"),
            node: id("n4"),
            function: id(callee),
        };
        assert_eq!(problems(&blueprint), [problem], "{callee}");
    }
}

#[test]
fn a_wire_to_no_node_is_a_problem_at_either_end() {
    let mut blueprint = harvest();
    let wire = |from: &str, to: &str| Wire {
        from: End(id(from), id("then")),
        to: End(id(to), id("run")),
    };
    blueprint.graphs[0].wires.extend([wire("n9", "n3"), wire("n1", "n8")]);
    let at = |node: &str| Problem::WireToNoNode {
        graph: id("events"),
        node: id(node),
    };
    assert_eq!(problems(&blueprint), [at("n9"), at("n8")]);
}

#[test]
fn the_same_wire_twice_is_a_problem() {
    let mut blueprint = harvest();
    let first = blueprint.graphs[0].wires[0].clone();
    blueprint.graphs[0].wires.push(first);
    let problem = Problem::WireTwice {
        graph: id("events"),
        from: id("n1"),
        to: id("n3"),
    };
    assert_eq!(problems(&blueprint), [problem]);
}
