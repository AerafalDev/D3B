//! The problems of a graph's nodes against the catalogue and their pins: a kind unknown or out of its place, values
//! typed on pins that do not take them, wires between pins that do not exist, go the wrong way or carry another type or
//! shape, a wildcard used before its node notes its type, an input fed twice or by nothing, a flow output wired twice.
//! A node whose pins are unknown is reported once, never again through its wires.

use std::collections::{HashMap, HashSet};

use super::Problem;
use crate::bot::blueprint::{Blueprint, Does, End, Graph, Id, Node};
use crate::bot::catalogue::Takes;
use crate::bot::catalogue::{self, Carries, Family, Side};
use crate::bot::pins::{NodePin, has_wildcards, pins, uses_wildcards};
use crate::bot::variable::{Shape, Type};

/// The problems of `graph`'s nodes and wires, after those `problems` finds itself.
pub(crate) fn of_graph(blueprint: &Blueprint, graph: &Graph, found: &mut Vec<Problem>) {
    let at = |node: &Id| (graph.id.clone(), node.clone());
    let mut known: HashMap<&Id, Vec<NodePin>> = HashMap::new();
    let mut ids = HashSet::new();
    // A node whose id another holds is its own problem: which of them a wire means is unknown.
    let twice: HashSet<&Id> = graph
        .nodes
        .iter()
        .map(|node| &node.id)
        .filter(|id| !ids.insert(*id))
        .collect();
    for node in &graph.nodes {
        let takes_settings = match &node.does {
            Does::Kind(id) => match catalogue::kind(&id.0) {
                None => {
                    let (graph, node) = at(&node.id);
                    found.push(Problem::UnknownKind {
                        graph,
                        node,
                        kind: id.clone(),
                    });
                    continue;
                }
                Some(kind) => {
                    let in_function = graph.function.is_some();
                    let pure = graph.function.as_ref().is_some_and(|signature| signature.pure);
                    // A pure function's result is its own, in no other graph.
                    if (kind.family == Family::Event && in_function)
                        || (kind.family == Family::Function && !in_function)
                        || (kind.id == "result" && !pure)
                    {
                        let (graph, node) = at(&node.id);
                        found.push(Problem::OutOfPlace { graph, node });
                    }
                    kind.event.is_some_and(|role| role.settings)
                }
            },
            _ => false,
        };
        if node.event.is_some() && !takes_settings {
            let (graph, node) = at(&node.id);
            found.push(Problem::EventSettingsOnNoEvent { graph, node });
        }
        let Some(node_pins) = pins(blueprint, graph, node).filter(|_| !twice.contains(&node.id)) else {
            continue;
        };
        of_options(blueprint, graph, node, found);
        // A pure function computes values only: no node of it has a flow pin, as no action or wait has none.
        let pure = graph.function.as_ref().is_some_and(|signature| signature.pure);
        if pure && node_pins.iter().any(|pin| pin.carries == Carries::Exec) {
            let (graph, node) = at(&node.id);
            found.push(Problem::NotPure { graph, node });
        }
        // Wired or given a value, an untyped wildcard is said once for its node; its wires are not looked at. A kind
        // with a type by default has none untyped.
        let untyped = node_pins.iter().any(|pin| matches!(pin.carries, Carries::Wildcard(_)));
        if untyped && uses_wildcards(graph, node) {
            let (graph, node) = at(&node.id);
            found.push(Problem::WildcardWithoutType { graph, node });
        }
        for (pin, value) in &node.inputs {
            let (graph, node) = at(&node.id);
            let pin = pin.clone();
            match find(&node_pins, &pin, Side::In).map(|found| found.carries) {
                None | Some(Carries::Exec) => found.push(Problem::NoSuchInput { graph, node, pin }),
                // No value, `null`, is a variable's default only: a node's input has a value or says none.
                Some(Carries::Value(typed)) if value.is_null() || !typed.holds(value) => {
                    found.push(Problem::ValueNotOfType { graph, node, pin });
                }
                Some(Carries::Value(typed)) if typed.overlaps(value) => {
                    found.push(Problem::RangesOverlap { graph, node, pin });
                }
                // Typed there, a hole's value is text; any other comes by a wire.
                Some(Carries::Any) if !value.is_string() => found.push(Problem::ValueNotOfType { graph, node, pin }),
                // A value on a wildcard of no type is its node's problem, said above.
                Some(Carries::Value(_) | Carries::Wildcard(_) | Carries::Any) => {}
            }
        }
        known.insert(&node.id, node_pins);
    }
    wires(graph, &known, found);
    leaves_outside_loops(graph, &known, found);
    zero_divisors(graph, found);
    indexes_below_one(graph, found);
    for node in &graph.nodes {
        let Some(node_pins) = known.get(&node.id) else { continue };
        for pin in node_pins
            .iter()
            .filter(|pin| pin.side == Side::In && pin.carries.is_value())
        {
            let id = Id(pin.id.clone());
            // Fed by any wire, even one whose other end is a problem of its own.
            let wired = graph.wires.iter().any(|wire| wire.to.0 == node.id && wire.to.1 == id);
            if !wired && !node.inputs.contains_key(&id) && pin.default.is_none() {
                let (graph, node) = at(&node.id);
                found.push(Problem::InputWithoutValue { graph, node, pin: id });
            }
        }
    }
}

/// Each ÷ or remainder given a 0 typed as its divisor `b`, which would block the character when read.
fn zero_divisors(graph: &Graph, found: &mut Vec<Problem>) {
    for node in &graph.nodes {
        let divides = matches!(&node.does, Does::Kind(kind) if kind.0 == "divide" || kind.0 == "remainder");
        if divides && node.inputs.get(&Id("b".to_owned())).and_then(serde_json::Value::as_i64) == Some(0) {
            found.push(Problem::ZeroDivisor {
                graph: graph.id.clone(),
                node: node.id.clone(),
                pin: Id("b".to_owned()),
            });
        }
    }
}

/// Each element n° given an index typed below 1, which no list holds.
fn indexes_below_one(graph: &Graph, found: &mut Vec<Problem>) {
    for node in &graph.nodes {
        let at = matches!(&node.does, Does::Kind(kind) if kind.0 == "element_at");
        let index = node
            .inputs
            .get(&Id("index".to_owned()))
            .and_then(serde_json::Value::as_i64);
        if at && index.is_some_and(|index| index < 1) {
            found.push(Problem::IndexBelowOne {
                graph: graph.id.clone(),
                node: node.id.clone(),
                pin: Id("index".to_owned()),
            });
        }
    }
}

/// The kinds whose output `body` is a loop's, which Leave the loop ends.
const LOOPS: [&str; 3] = ["repeat", "while", "for_each"];

/// Each Leave the loop a flow reaches from where it starts (an event, a function's entry: a node without a flow input)
/// without entering a loop's body, the flow output `body`: it would leave no loop. One no flow reaches is no problem;
/// through a Sequence or a node that waits inside a body, it is still inside. A function's flow is its own: its loops
/// are none of its caller's.
fn leaves_outside_loops(graph: &Graph, known: &HashMap<&Id, Vec<NodePin>>, found: &mut Vec<Problem>) {
    let flow_in = |id: &Id| {
        let pins = known.get(id).map(Vec::as_slice).unwrap_or_default();
        pins.iter()
            .any(|pin| pin.side == Side::In && pin.carries == Carries::Exec)
    };
    let mut reached: Vec<&Id> = graph
        .nodes
        .iter()
        .map(|node| &node.id)
        .filter(|id| known.contains_key(id) && !flow_in(id))
        .collect();
    let mut seen: HashSet<&Id> = reached.iter().copied().collect();
    while let Some(at) = reached.pop() {
        // A loop's body only: a call's exit may be named `body` too.
        let looping = graph
            .nodes
            .iter()
            .any(|node| &node.id == at && matches!(&node.does, Does::Kind(kind) if LOOPS.contains(&kind.0.as_str())));
        for wire in graph
            .wires
            .iter()
            .filter(|wire| &wire.from.0 == at && !(looping && wire.from.1.0 == "body"))
        {
            let exec = known.get(at).is_some_and(|pins| {
                pins.iter()
                    .any(|pin| pin.id == wire.from.1.0 && pin.side == Side::Out && pin.carries == Carries::Exec)
            });
            // Into a Reset, the flow re-arms its node and goes nowhere (Do N times').
            if exec && wire.to.1.0 != "reset" && seen.insert(&wire.to.0) {
                reached.push(&wire.to.0);
            }
        }
    }
    for node in &graph.nodes {
        if matches!(&node.does, Does::Kind(kind) if kind.0 == "leave_loop") && seen.contains(&node.id) {
            found.push(Problem::LeaveOutsideLoop {
                graph: graph.id.clone(),
                node: node.id.clone(),
            });
        }
    }
}

/// The problems of `node`'s options: one its kind does not take, a variable it lacks or does not name, a case of
/// another type than the node's or given twice. A wildcard's type missing is said with its wires.
fn of_options(blueprint: &Blueprint, of_graph: &Graph, node: &Node, found: &mut Vec<Problem>) {
    let graph = &of_graph.id;
    let kind = match &node.does {
        Does::Kind(id) => catalogue::kind(&id.0),
        _ => None,
    };
    if let (Some(kind), Some(noted)) = (kind, node.options.value_type)
        && !kind.types.is_empty()
        && !kind.types.contains(&noted)
    {
        let (graph, node) = (graph.clone(), node.id.clone());
        found.push(Problem::TypeNotTaken { graph, node });
    }
    let takes = |option: fn(&Takes) -> bool| kind.is_some_and(|kind| kind.takes.iter().any(option));
    let options = &node.options;
    let given = [
        ("type", options.value_type.is_some(), has_wildcards(node)),
        (
            "count",
            options.count.is_some(),
            takes(|it| matches!(it, Takes::Count { .. })),
        ),
        ("cases", !options.cases.is_empty(), takes(|it| *it == Takes::Cases)),
        ("text", options.text.is_some(), takes(|it| *it == Takes::Text)),
        (
            "expression",
            options.expression.is_some(),
            takes(|it| *it == Takes::Expression),
        ),
        (
            "variable",
            options.variable.is_some(),
            takes(|it| *it == Takes::Variable),
        ),
        ("event", options.event.is_some(), takes(|it| *it == Takes::Event)),
        ("exit", options.exit.is_some(), takes(|it| *it == Takes::Exit)),
    ];
    let at = || (graph.clone(), node.id.clone());
    for (option, present, taken) in given {
        let option = Id(option.to_owned());
        let (graph, node) = at();
        if present && !taken {
            found.push(Problem::NoSuchOption { graph, node, option });
        } else if !present && taken && matches!(option.0.as_str(), "variable" | "expression" | "event" | "exit") {
            found.push(Problem::OptionMissing { graph, node, option });
        }
    }
    if let Some(variable) = options.variable.as_ref().filter(|_| takes(|it| *it == Takes::Variable))
        && crate::bot::pins::variable_of(blueprint, of_graph, variable).is_none()
    {
        let (graph, node) = at();
        let variable = variable.clone();
        found.push(Problem::NoSuchVariable { graph, node, variable });
    }
    if let Some(event) = options.event.as_ref().filter(|_| takes(|it| *it == Takes::Event))
        && !blueprint.events.iter().any(|it| &it.id == event)
    {
        let (graph, node) = at();
        let event = event.clone();
        found.push(Problem::NoSuchEvent { graph, node, event });
    }
    let exits = of_graph.function.iter().flat_map(|signature| &signature.exits);
    if let Some(exit) = options.exit.as_ref().filter(|_| takes(|it| *it == Takes::Exit))
        && !exits.into_iter().any(|it| &it.id == exit)
    {
        let (graph, node) = at();
        let exit = exit.clone();
        found.push(Problem::NoSuchExit { graph, node, exit });
    }
    let Some(of) = options.value_type.filter(|_| takes(|it| *it == Takes::Cases)) else {
        return;
    };
    for (at_case, case) in options.cases.iter().enumerate() {
        let (graph, node) = at();
        let pin = Id(format!("case_{}", at_case + 1));
        if case.is_null() || !Type::new(of, Shape::ONE).holds(case) {
            found.push(Problem::CaseNotOfType { graph, node, pin });
        } else if options.cases[..at_case].contains(case) {
            found.push(Problem::CaseTwice { graph, node, pin });
        }
    }
}

/// The wires' problems.
fn wires(graph: &Graph, known: &HashMap<&Id, Vec<NodePin>>, found: &mut Vec<Problem>) {
    let (mut seen, mut flows, mut fed) = (HashSet::new(), HashSet::new(), HashSet::new());
    for wire in &graph.wires {
        // A wire given twice is its own problem; a node not in the graph, or whose pins are unknown, already one.
        let (Some(from_pins), Some(to_pins)) = (known.get(&wire.from.0), known.get(&wire.to.0)) else {
            continue;
        };
        if !seen.insert((&wire.from, &wire.to)) {
            continue;
        }
        // One problem per wire: its far end is not looked at once its near end is one.
        let Some(from) = end(graph, from_pins, &wire.from, Side::Out, found) else {
            continue;
        };
        let Some(to) = end(graph, to_pins, &wire.to, Side::In, found) else {
            continue;
        };
        let wildcard = |carries| matches!(carries, Carries::Wildcard(_));
        if !wildcard(from.carries) && !wildcard(to.carries) && !from.carries.feeds(to.carries) {
            let shapes = match (from.carries, to.carries) {
                (Carries::Value(out), Carries::Value(input)) => out.shape != input.shape,
                _ => false,
            };
            let (graph, from, to) = (graph.id.clone(), wire.from.clone(), wire.to.clone());
            found.push(if shapes {
                Problem::WireOfAnotherShape { graph, from, to }
            } else {
                Problem::WireOfAnotherType { graph, from, to }
            });
        }
        if from.carries == Carries::Exec && !flows.insert(&wire.from) {
            let (graph, node, pin) = (graph.id.clone(), wire.from.0.clone(), wire.from.1.clone());
            found.push(Problem::OutputWiredTwice { graph, node, pin });
        }
        if to.carries.is_value() {
            let typed = graph
                .nodes
                .iter()
                .any(|node| node.id == wire.to.0 && node.inputs.contains_key(&wire.to.1));
            // Fed twice, said once: by its first wire when a value is typed, else by its second.
            let first = fed.insert(&wire.to);
            if first == typed {
                let (graph, node, pin) = (graph.id.clone(), wire.to.0.clone(), wire.to.1.clone());
                found.push(Problem::InputFedTwice { graph, node, pin });
            }
        }
    }
}

/// The pin `end` names on its `side`, or its problem: a pin of the other side, or none.
fn end<'p>(graph: &Graph, pins: &'p [NodePin], end: &End, side: Side, found: &mut Vec<Problem>) -> Option<&'p NodePin> {
    let pin = find(pins, &end.1, side);
    if pin.is_none() {
        let (graph, node, pin) = (graph.id.clone(), end.0.clone(), end.1.clone());
        let other = if side == Side::In { Side::Out } else { Side::In };
        found.push(if find(pins, &pin, other).is_some() {
            Problem::WireTheWrongWay { graph, node, pin }
        } else {
            Problem::WireToNoPin { graph, node, pin }
        });
    }
    pin
}

fn find<'p>(pins: &'p [NodePin], id: &Id, side: Side) -> Option<&'p NodePin> {
    pins.iter().find(|pin| pin.side == side && pin.id == id.0)
}

/// Each event a blueprint may hold once that it holds again.
pub(crate) fn once_twice(blueprint: &Blueprint, found: &mut Vec<Problem>) {
    let mut seen = HashSet::new();
    // An event in a function is out of place, a problem of its own.
    for graph in blueprint.graphs.iter().filter(|graph| graph.function.is_none()) {
        for node in &graph.nodes {
            let Does::Kind(id) = &node.does else { continue };
            let once = catalogue::kind(&id.0)
                .and_then(|kind| kind.event)
                .is_some_and(|role| role.once);
            // An event of mine is held once per event it names; one naming none is a problem of its own.
            let mine = (id.0 == "my_event").then_some(node.options.event.as_ref()).flatten();
            let held = mine.map_or(id, |event| event);
            if (once || mine.is_some()) && !seen.insert((id, held)) {
                found.push(Problem::EventTwice {
                    graph: graph.id.clone(),
                    node: node.id.clone(),
                });
            }
        }
    }
}

#[cfg(test)]
mod tests;
