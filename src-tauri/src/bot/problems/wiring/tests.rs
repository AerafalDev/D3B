use serde_json::json;

use super::*;
use crate::bot::blueprint::{Node, Wire};
use crate::bot::json::{read, tests::HARVEST};
use crate::bot::problems::problems;

fn id(text: &str) -> Id {
    Id(text.to_owned())
}

/// The problems of the hand-written harvest once `edit` changed it.
fn after(edit: impl FnOnce(&mut Blueprint)) -> Vec<Problem> {
    let mut blueprint = read(HARVEST).unwrap_or_else(|error| panic!("{error}"));
    edit(&mut blueprint);
    problems(&blueprint)
}

fn node(text: &str) -> Node {
    serde_json::from_str(text).unwrap_or_else(|error| panic!("{error}"))
}

fn wire(from: &str, out: &str, to: &str, input: &str) -> Wire {
    Wire {
        from: End(id(from), id(out)),
        to: End(id(to), id(input)),
    }
}

/// The event graph's `[node, pin]`, the place of most of these problems.
fn at(node: &str, pin: &str) -> (Id, Id, Id) {
    (id("events"), id(node), id(pin))
}

#[test]
fn a_kind_this_version_does_not_know_is_one_problem_and_no_more() {
    let found = after(|blueprint| blueprint.graphs[0].nodes[0] = node(r#"{"id": "n1", "kind": "teleport"}"#));
    let (graph, node, kind) = at("n1", "teleport");
    assert_eq!(found, [Problem::UnknownKind { graph, node, kind }]);
}

#[test]
fn an_event_in_a_function_or_an_entry_in_an_event_graph_is_out_of_place() {
    let found = after(|blueprint| {
        blueprint.graphs[1]
            .nodes
            .push(node(r#"{"id": "f1", "kind": "on_start"}"#));
        blueprint.graphs[0].nodes.extend(
            [
                r#"{"id": "e1", "kind": "entry"}"#,
                r#"{"id": "e2", "kind": "return_done"}"#,
            ]
            .map(node),
        );
    });
    let out = |graph: &str, node: &str| Problem::OutOfPlace {
        graph: id(graph),
        node: id(node),
    };
    // The `on_start` in the function is out of place, not held twice.
    assert_eq!(
        found,
        [out("events", "e1"), out("events", "e2"), out("empty_at_bank", "f1")]
    );
}

#[test]
fn a_priority_on_a_node_that_takes_none_is_a_problem() {
    let found = after(|blueprint| {
        blueprint.graphs[0].nodes[0] = node(r#"{"id": "n1", "kind": "on_start", "event": {"priority": 1}}"#);
        blueprint.graphs[0].nodes[1] = node(r#"{"id": "n2", "get": "zone", "event": {"priority": 1}}"#);
    });
    let on = |node: &str| Problem::EventSettingsOnNoEvent {
        graph: id("events"),
        node: id(node),
    };
    assert_eq!(found, [on("n1"), on("n2")]);
}

#[test]
fn a_value_on_no_value_input_or_not_of_its_type_is_a_problem() {
    let found = after(|blueprint| {
        let harvest = &mut blueprint.graphs[0].nodes[2].inputs;
        harvest.extend([
            (id("colour"), json!(1)),
            (id("run"), json!(1)),
            (id("what"), json!("some")),
        ]);
        blueprint.graphs[0].nodes[3].inputs.insert(id("keep"), json!("all"));
    });
    let no = |node, pin| {
        let (graph, node, pin) = at(node, pin);
        Problem::NoSuchInput { graph, node, pin }
    };
    let (graph, node, pin) = at("n3", "what");
    assert_eq!(
        found,
        [
            no("n3", "colour"),
            no("n3", "run"),
            Problem::ValueNotOfType { graph, node, pin },
            no("n4", "keep")
        ]
    );
}

#[test]
fn no_value_typed_on_an_input_is_not_its_value() {
    let found = after(|blueprint| {
        blueprint.graphs[0].wires.pop();
        blueprint.graphs[0].nodes[2]
            .inputs
            .insert(id("zone"), serde_json::Value::Null);
    });
    let (graph, node, pin) = at("n3", "zone");
    assert_eq!(found, [Problem::ValueNotOfType { graph, node, pin }]);
}

#[test]
fn a_wire_to_no_pin_or_the_wrong_way_is_one_problem() {
    let found = after(|blueprint| {
        let wires = [
            wire("n1", "go", "n4", "run"),
            wire("n3", "zone", "n4", "bank"),
            wire("n3", "run", "n1", "then"),
        ];
        blueprint.graphs[0].wires.extend(wires);
    });
    let ((graph, node, pin), wrong) = (at("n1", "go"), |node, pin| {
        let (graph, node, pin) = at(node, pin);
        Problem::WireTheWrongWay { graph, node, pin }
    });
    assert_eq!(
        found,
        [
            Problem::WireToNoPin { graph, node, pin },
            wrong("n3", "zone"),
            wrong("n3", "run")
        ]
    );
}

#[test]
fn a_wire_carries_one_type_and_a_percentage_feeds_a_number() {
    let found = after(|blueprint| {
        let graph = &mut blueprint.graphs[0];
        graph.nodes[3].inputs.clear();
        graph.nodes.extend(
            [
                r#"{"id": "q", "kind": "life_percent"}"#,
                r#"{"id": "s", "kind": "add", "inputs": {"b": 1}}"#,
            ]
            .map(node),
        );
        graph
            .wires
            .extend([wire("n2", "value", "n4", "bank"), wire("q", "value", "s", "a")]);
    });
    let (from, to) = (End(id("n2"), id("value")), End(id("n4"), id("bank")));
    assert_eq!(
        found,
        [Problem::WireOfAnotherType {
            graph: id("events"),
            from,
            to
        }]
    );
}

#[test]
fn a_list_into_a_pin_of_one_value_is_a_wire_of_another_shape() {
    let found = after(|blueprint| blueprint.variables[0].list = true);
    let (from, to) = (End(id("n2"), id("value")), End(id("n3"), id("zone")));
    assert_eq!(
        found,
        [Problem::WireOfAnotherShape {
            graph: id("events"),
            from,
            to
        }]
    );
}

#[test]
fn ranges_typed_whose_rows_overlap_are_a_problem() {
    let found = after(|blueprint| {
        let signature = blueprint.graphs[1].function.as_mut();
        if let Some(signature) = signature {
            signature.inputs[0].ranges = true;
        }
        let row = |from, to| json!({"from": from, "to": to, "value": "nearest"});
        let inputs = &mut blueprint.graphs[0].nodes[3].inputs;
        inputs.insert(id("bank"), json!([row(1, 100), row(100, 200)]));
    });
    let (graph, node, pin) = at("n4", "bank");
    assert_eq!(found, [Problem::RangesOverlap { graph, node, pin }]);
}

/// The harvest with an `=`, noting the type `typed` when given.
fn with_wildcards(typed: Option<&str>, edit: impl FnOnce(&mut Blueprint)) -> Vec<Problem> {
    after(|blueprint| {
        let options = typed
            .map(|it| format!(r#", "options": {{"type": "{it}"}}"#))
            .unwrap_or_default();
        let graph = &mut blueprint.graphs[0];
        graph
            .nodes
            .push(node(&format!(r#"{{"id": "eq", "kind": "equal"{options}}}"#)));
        edit(blueprint);
    })
}

#[test]
fn a_wildcard_carries_the_type_its_node_notes_its_wires_and_values_checked_against_it() {
    let wired = |blueprint: &mut Blueprint| {
        let graph = &mut blueprint.graphs[0];
        graph.wires.push(wire("n2", "value", "eq", "a"));
        graph.nodes[5].inputs.insert(id("b"), json!({"sub_area": 445}));
    };
    assert_eq!(with_wildcards(Some("zone"), wired), []);
    let found = with_wildcards(Some("bank"), |blueprint| {
        wired(blueprint);
        blueprint.graphs[0].nodes[5].inputs.insert(id("b"), json!("nearest"));
    });
    let (from, to) = (End(id("n2"), id("value")), End(id("eq"), id("a")));
    let other = Problem::WireOfAnotherType {
        graph: id("events"),
        from,
        to,
    };
    assert_eq!(found, [other]);
}

#[test]
fn a_wildcard_used_before_its_node_has_a_type_is_said_once_and_a_type_on_no_wildcard_is_no_option() {
    let found = with_wildcards(None, |blueprint| {
        let graph = &mut blueprint.graphs[0];
        graph.wires.push(wire("n2", "value", "eq", "a"));
        graph.nodes[5].inputs.insert(id("b"), json!({"sub_area": 445}));
        graph.nodes[2].options.value_type = Some(crate::bot::ValueType::Zone);
    });
    let (graph, node, option) = at("n3", "type");
    let no = Problem::NoSuchOption { graph, node, option };
    let untyped = Problem::WildcardWithoutType {
        graph: id("events"),
        node: id("eq"),
    };
    assert_eq!(found, [no, untyped]);
    // Neither wired nor given a value, a wildcard needs no type: its inputs need a value, as any input.
    let (graph, node, pin) = at("eq", "a");
    let without = Problem::InputWithoutValue { graph, node, pin };
    let (graph, node, pin) = at("eq", "b");
    let alone = with_wildcards(None, |_| {});
    assert_eq!(alone, [without, Problem::InputWithoutValue { graph, node, pin }]);
}

#[test]
fn an_option_the_kind_does_not_take_or_lacks_is_a_problem() {
    let found = after(|blueprint| {
        let graph = &mut blueprint.graphs[0];
        graph.nodes[2].options.count = std::num::NonZeroU8::new(2);
        graph.nodes[2].options.event = Some(id("empty"));
        graph.nodes[3].options.exit = Some(id("full"));
        let more = [
            r#"{"id": "a1", "kind": "test_add_to", "options": {"type": "zone"}}"#,
            r#"{"id": "a2", "kind": "test_add_to", "options": {"variable": "nothing"}}"#,
            r#"{"id": "a3", "kind": "test_add_to", "options": {"variable": "harvests"}, "inputs": {"amount": 1}}"#,
            r#"{"id": "x", "kind": "test_expression"}"#,
            r#"{"id": "q", "kind": "level", "options": {"cases": [1], "text": "", "expression": "", "variable": "pods"}}"#,
        ];
        graph.nodes.extend(more.map(node));
    });
    let option = |node: &str, option: &str, missing: bool| {
        let (graph, node, option) = at(node, option);
        if missing {
            Problem::OptionMissing { graph, node, option }
        } else {
            Problem::NoSuchOption { graph, node, option }
        }
    };
    let (graph, node, variable) = at("a2", "nothing");
    let without = |node: &str| {
        let (graph, node, pin) = at(node, "amount");
        Problem::InputWithoutValue { graph, node, pin }
    };
    let expected = [
        option("n3", "count", false),
        option("n3", "event", false),
        option("n4", "exit", false),
        option("a1", "type", false),
        option("a1", "variable", true),
        Problem::NoSuchVariable { graph, node, variable },
        option("x", "expression", true),
        option("q", "cases", false),
        option("q", "text", false),
        option("q", "expression", false),
        option("q", "variable", false),
        without("a1"),
        without("a2"),
    ];
    assert_eq!(found, expected);
}

#[test]
fn a_case_of_another_type_or_given_twice_is_a_problem() {
    let switch = |options: &str| {
        after(|blueprint| {
            let text = format!(r#"{{"id": "sw", "kind": "switch", "options": {options}, "inputs": {{"value": 24}}}}"#);
            blueprint.graphs[0].nodes.push(node(&text));
        })
    };
    let (graph, node, pin) = at("sw", "case_2");
    let other = Problem::CaseNotOfType { graph, node, pin };
    let (graph, node, pin) = at("sw", "case_3");
    let twice = Problem::CaseTwice { graph, node, pin };
    assert_eq!(
        switch(r#"{"type": "job", "cases": [24, "bûcheron", 24, 28]}"#),
        [other, twice]
    );
    // Its cases are a use of its wildcard: without a type, that is said once.
    let untyped = Problem::WildcardWithoutType {
        graph: id("events"),
        node: id("sw"),
    };
    assert_eq!(switch(r#"{"cases": [24]}"#), [untyped]);
}

#[test]
fn a_hole_takes_any_value_but_none() {
    let found = after(|blueprint| {
        let text = r#"{"id": "tx", "kind": "text", "options": {"text": "{count} in {zone} by {who}"}, "inputs": {"zone": 445, "who": "Bob"}}"#;
        blueprint.graphs[0].nodes.push(node(text));
        blueprint.graphs[0].wires.push(wire("n2", "value", "tx", "count"));
    });
    let (graph, node, pin) = at("tx", "zone");
    assert_eq!(found, [Problem::ValueNotOfType { graph, node, pin }]);
}

#[test]
fn a_comparison_reads_numbers_until_it_notes_a_type_it_takes() {
    let compare = |options: &str| {
        after(|blueprint| {
            let text =
                format!(r#"{{"id": "ge", "kind": "greater_or_equal", "options": {options}, "inputs": {{"b": 50}}}}"#);
            blueprint.graphs[0].nodes.push(node(&text));
            blueprint.graphs[0]
                .nodes
                .push(node(r#"{"id": "q", "kind": "life_percent"}"#));
            blueprint.graphs[0].wires.push(wire("q", "value", "ge", "a"));
        })
    };
    // A percentage feeds the number it reads by default, as "at least" did.
    assert_eq!(compare("{}"), []);
    assert_eq!(compare(r#"{"type": "percentage"}"#), []);
    let other = compare(r#"{"type": "zone"}"#);
    let not = Problem::TypeNotTaken {
        graph: id("events"),
        node: id("ge"),
    };
    assert_eq!(other.first(), Some(&not), "{other:?}");
}

#[test]
fn the_flow_goes_one_way_and_an_input_has_one_value() {
    let found = after(|blueprint| {
        let graph = &mut blueprint.graphs[0];
        let more = [
            r#"{"id": "n6", "get": "zone"}"#,
            r#"{"id": "q", "kind": "pods_percent"}"#,
            r#"{"id": "r", "kind": "pods_percent"}"#,
        ];
        graph.nodes.extend(more.map(node));
        graph.nodes[3].inputs.clear();
        graph.nodes[2].inputs.insert(id("pods"), json!(80));
        graph
            .wires
            .extend([wire("n1", "then", "n4", "run"), wire("n6", "value", "n3", "zone")]);
        graph
            .wires
            .extend([wire("q", "value", "n3", "pods"), wire("r", "value", "n3", "pods")]);
    });
    let fed = |pin| {
        let (graph, node, pin) = at("n3", pin);
        Problem::InputFedTwice { graph, node, pin }
    };
    let ((graph, node, pin), (in_graph, in_node, in_pin)) = (at("n1", "then"), at("n4", "bank"));
    let twice = Problem::OutputWiredTwice { graph, node, pin };
    let without = Problem::InputWithoutValue {
        graph: in_graph,
        node: in_node,
        pin: in_pin,
    };
    // A value typed and two wires on `pods`: fed twice, said once.
    assert_eq!(found, [twice, fed("zone"), fed("pods"), without]);
}

#[test]
fn an_input_fed_by_a_wire_whose_other_end_is_a_problem_is_not_without_value() {
    let found = after(|blueprint| blueprint.graphs[0].nodes[1] = node(r#"{"id": "n2", "get": "bank"}"#));
    let (graph, node, variable) = at("n2", "bank");
    assert_eq!(found, [Problem::NoSuchVariable { graph, node, variable }]);
}

#[test]
fn leave_the_loop_reached_outside_any_loops_body_is_a_problem_and_inside_one_none() {
    let found = after(|blueprint| {
        let events = &mut blueprint.graphs[0];
        events.nodes.extend(
            [
                r#"{"id": "out", "kind": "leave_loop"}"#,
                r#"{"id": "rep", "kind": "repeat"}"#,
                r#"{"id": "seq", "kind": "sequence"}"#,
                r#"{"id": "inside", "kind": "leave_loop"}"#,
                r#"{"id": "after", "kind": "leave_loop"}"#,
                r#"{"id": "alone", "kind": "leave_loop"}"#,
            ]
            .map(node),
        );
        // A loop's Completed into the Reset of a Do N times inside its body: Reset goes nowhere, the Leave after
        // that Do N times stays inside.
        events.nodes.extend(
            [
                r#"{"id": "fight", "kind": "fight_starts"}"#,
                r#"{"id": "rep2", "kind": "repeat"}"#,
                r#"{"id": "most", "kind": "do_n_times"}"#,
                r#"{"id": "kept", "kind": "leave_loop"}"#,
            ]
            .map(node),
        );
        events.wires.extend([
            wire("fight", "then", "rep2", "run"),
            wire("rep2", "body", "most", "run"),
            wire("most", "then", "kept", "run"),
            wire("rep2", "completed", "most", "reset"),
        ]);
        events.wires.extend([
            wire("n3", "done", "out", "run"),
            wire("n3", "failed", "rep", "run"),
            wire("rep", "body", "seq", "run"),
            wire("seq", "then_1", "inside", "run"),
            wire("rep", "completed", "after", "run"),
        ]);
        let function = &mut blueprint.graphs[1];
        function.nodes.extend(
            [
                r#"{"id": "in", "kind": "entry"}"#,
                r#"{"id": "back", "kind": "leave_loop"}"#,
            ]
            .map(node),
        );
        function.wires.push(wire("in", "then", "back", "run"));
        // A call's exit named `body` is no loop's body.
        let exits = r#"{"exits": [{"id": "body", "name": "Body"}], "inputs": [{"id": "bank", "name": "Bank", "type": "bank"}]}"#;
        function.function = Some(serde_json::from_str(exits).unwrap_or_else(|error| panic!("{error}")));
        let events = &mut blueprint.graphs[0];
        events.nodes.push(node(r#"{"id": "exit", "kind": "leave_loop"}"#));
        events
            .wires
            .extend([wire("n5", "then", "n4", "run"), wire("n4", "body", "exit", "run")]);
    });
    let outside = |graph: &str, node: &str| Problem::LeaveOutsideLoop {
        graph: id(graph),
        node: id(node),
    };
    assert_eq!(
        found,
        [
            outside("events", "out"),
            outside("events", "after"),
            outside("events", "exit"),
            outside("empty_at_bank", "back")
        ]
    );
}

#[test]
fn a_0_typed_as_a_divisor_is_a_problem_and_another_number_none() {
    let found = after(|blueprint| {
        blueprint.graphs[0].nodes.extend(
            [
                r#"{"id": "d", "kind": "divide", "inputs": {"a": 4, "b": 0}}"#,
                r#"{"id": "r", "kind": "remainder", "inputs": {"a": 4, "b": 0}}"#,
                r#"{"id": "ok", "kind": "divide", "inputs": {"a": 4, "b": 2}}"#,
                r#"{"id": "s", "kind": "subtract", "inputs": {"a": 4, "b": 0}}"#,
            ]
            .map(node),
        );
    });
    let zero = |node: &str| Problem::ZeroDivisor {
        graph: id("events"),
        node: id(node),
        pin: id("b"),
    };
    assert_eq!(found, [zero("d"), zero("r")]);
}

#[test]
fn a_list_given_values_with_no_type_is_a_wildcard_without_type() {
    let found = after(|blueprint| {
        let list = r#"{"id": "list", "kind": "make_list", "inputs": {"in_1": 5}}"#;
        blueprint.graphs[0].nodes.push(node(list));
    });
    let untyped = Problem::WildcardWithoutType {
        graph: id("events"),
        node: id("list"),
    };
    assert_eq!(found, [untyped]);
}

#[test]
fn an_index_typed_below_1_is_a_problem_and_1_none() {
    let found = after(|blueprint| {
        blueprint.graphs[0].nodes.extend(
            [
                r#"{"id": "at0", "kind": "element_at", "options": {"type": "number"}, "inputs": {"list": [1], "index": 0}}"#,
                r#"{"id": "at1", "kind": "element_at", "options": {"type": "number"}, "inputs": {"list": [1], "index": 1}}"#,
            ]
            .map(node),
        );
    });
    let below = Problem::IndexBelowOne {
        graph: id("events"),
        node: id("at0"),
        pin: id("index"),
    };
    assert_eq!(found, [below]);
}

#[test]
fn a_node_whose_id_another_holds_is_one_problem() {
    let found = after(|blueprint| blueprint.graphs[0].nodes[4].id = id("n3"));
    assert_eq!(
        found,
        [Problem::NodeTwice {
            graph: id("events"),
            node: id("n3")
        }]
    );
}

#[test]
fn an_event_held_once_at_most_is_a_problem_the_second_time() {
    let found = after(|blueprint| {
        let more = [
            ("n6", "on_start"),
            ("n7", "life_below"),
            ("d1", "died"),
            ("d2", "died"),
            ("a1", "action_failed"),
        ];
        for (id, kind) in
            more.into_iter()
                .chain([("a2", "action_failed"), ("f1", "fight_starts"), ("f2", "fight_starts")])
        {
            blueprint.graphs[0]
                .nodes
                .push(node(&format!(r#"{{"id": "{id}", "kind": "{kind}"}}"#)));
        }
    });
    let twice = |node: &str| Problem::EventTwice {
        graph: id("events"),
        node: id(node),
    };
    assert_eq!(found, [twice("n6"), twice("d2"), twice("a2"), twice("f2")]);
}
