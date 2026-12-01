//! A blueprint's problems: what makes it unable to run, each where the editor can show it (`docs/bot.md`, "In the
//! app": the toolbar lists them). A blueprint with problems still opens, so that nothing of it is lost; it cannot run.
//! Those of its nodes against the catalogue and their pins are `wiring`'s.

mod wiring;

use std::collections::HashSet;

use super::blueprint::{Blueprint, Does, End, Graph, Id};
use super::catalogue::RESERVED;
use super::variable::Variable;

/// What keeps a blueprint from running.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Problem {
    /// An id that is not 1 to 64 lowercase letters, digits, `_` or `-`.
    MalformedId { id: Id },
    /// Two variables with the same id.
    VariableTwice { variable: Id },
    /// Two graphs with the same id.
    GraphTwice { graph: Id },
    /// Two nodes of a graph with the same id.
    NodeTwice { graph: Id, node: Id },
    /// Two inputs, outputs, exits or locals of a function with the same id, or two inputs of an event of mine (its id
    /// as `graph`); one with the id of a pin its entry, returns and calls have (`run`, `then`, `done`, `failed`,
    /// `reason`); an exit with an output's id; a local with a variable's.
    ParameterTwice { graph: Id, parameter: Id },
    /// A variable's default that its type does not hold.
    DefaultNotOfType { variable: Id },
    /// A variable's default of ranges two of whose rows a level reaches at once.
    DefaultRangesOverlap { variable: Id },
    /// Bounds on a type that is no single number, or whose smallest is above its largest, or a percentage's outside 0
    /// to 100.
    WrongBounds { variable: Id },
    /// A variable's default outside its bounds.
    DefaultOutOfBounds { variable: Id },
    /// A variable whose id names a block's setting (ADR 0060) but which is not that setting exactly: its type,
    /// default, bounds and being set per character are the block's, since a character's value under that id is too
    /// (the owner, 2026-12-01).
    NotTheBlocks { variable: Id },
    /// A node that reads or writes a variable the blueprint does not have.
    NoSuchVariable { graph: Id, node: Id, variable: Id },
    /// A node that calls a function the blueprint does not have, or a graph that is no function.
    NoSuchFunction { graph: Id, node: Id, function: Id },
    /// A wire from or to a node its graph does not have.
    WireToNoNode { graph: Id, node: Id },
    /// The same wire twice.
    WireTwice { graph: Id, from: Id, to: Id },
    /// A node of a kind this version does not know: made by a newer D3B, or removed. It is kept as it is.
    UnknownKind { graph: Id, node: Id, kind: Id },
    /// An event in a function, or a function's entry or return in an event graph.
    OutOfPlace { graph: Id, node: Id },
    /// A priority and a mode on a node that takes none.
    EventSettingsOnNoEvent { graph: Id, node: Id },
    /// A value typed on a pin that is no value input of the node.
    NoSuchInput { graph: Id, node: Id, pin: Id },
    /// A value typed that its pin's type does not hold.
    ValueNotOfType { graph: Id, node: Id, pin: Id },
    /// Ranges typed two of whose rows a level reaches at once.
    RangesOverlap { graph: Id, node: Id, pin: Id },
    /// An option the node does not take: a type on a node without wildcards, cases on a node that is no Switch…
    NoSuchOption { graph: Id, node: Id, option: Id },
    /// An option the node's kind needs and it lacks: the variable it changes, an Expression's formula.
    OptionMissing { graph: Id, node: Id, option: Id },
    /// A Switch's case that is no value of its type.
    CaseNotOfType { graph: Id, node: Id, pin: Id },
    /// A Switch's case equal to one before it.
    CaseTwice { graph: Id, node: Id, pin: Id },
    /// A type noted on a node whose kind takes others only: `≥` of zones.
    TypeNotTaken { graph: Id, node: Id },
    /// A wildcard wired or given a value while its node notes no type.
    WildcardWithoutType { graph: Id, node: Id },
    /// A wire from or to a pin its node does not have.
    WireToNoPin { graph: Id, node: Id, pin: Id },
    /// A wire from an input or to an output.
    WireTheWrongWay { graph: Id, node: Id, pin: Id },
    /// A wire between the flow and a value, or between values of two types.
    WireOfAnotherType { graph: Id, from: End, to: End },
    /// A wire between a list or ranges and a pin that takes another shape: one value, a list, ranges.
    WireOfAnotherShape { graph: Id, from: End, to: End },
    /// A flow output wired twice: the flow goes one way.
    OutputWiredTwice { graph: Id, node: Id, pin: Id },
    /// A value input fed by two wires, or by a wire and a value typed.
    InputFedTwice { graph: Id, node: Id, pin: Id },
    /// A value input that no wire feeds, with no value typed and no default.
    InputWithoutValue { graph: Id, node: Id, pin: Id },
    /// An event a blueprint holds once at most (on start, a forced one, each event of mine) held again.
    EventTwice { graph: Id, node: Id },
    /// Two events of mine with the same id.
    OwnEventTwice { event: Id },
    /// A node naming an event of mine the blueprint does not have.
    NoSuchEvent { graph: Id, node: Id, event: Id },
    /// A return by an exit its function does not have.
    NoSuchExit { graph: Id, node: Id, exit: Id },
    /// A node with a flow pin in a pure function: an action, a wait, a Set, a return, a call of a function not pure.
    NotPure { graph: Id, node: Id },
    /// A Leave the loop a flow reaches outside any loop's body.
    LeaveOutsideLoop { graph: Id, node: Id },
    /// A 0 typed as a ÷'s or a remainder's divisor: it would block the character.
    ZeroDivisor { graph: Id, node: Id, pin: Id },
    /// An index typed below 1 on element n°: lists count from 1, so it would block the character.
    IndexBelowOne { graph: Id, node: Id, pin: Id },
}

/// Every problem of `blueprint`: its own in the order of its file, then each graph's nodes and wires, then the events
/// held twice.
pub(crate) fn problems(blueprint: &Blueprint) -> Vec<Problem> {
    let mut found = Vec::new();
    well_formed(&blueprint.id, &mut found);
    let mut variables = HashSet::new();
    for variable in &blueprint.variables {
        well_formed(&variable.id, &mut found);
        if !variables.insert(&variable.id) {
            found.push(Problem::VariableTwice {
                variable: variable.id.clone(),
            });
        }
        found.extend(of_variable(variable));
        if super::blocks::setting_of(variable).is_some_and(|(_, setting)| !super::blocks::conforms(variable, setting)) {
            found.push(Problem::NotTheBlocks {
                variable: variable.id.clone(),
            });
        }
    }
    let mut events = HashSet::new();
    for event in &blueprint.events {
        well_formed(&event.id, &mut found);
        if !events.insert(&event.id) {
            found.push(Problem::OwnEventTwice {
                event: event.id.clone(),
            });
        }
        // Its inputs are its node's outputs, beside its `then` only.
        parameters(&event.id, [ids(&event.inputs)], &[], &["then"], &mut found);
    }
    let mut graphs = HashSet::new();
    for graph in &blueprint.graphs {
        well_formed(&graph.id, &mut found);
        if !graphs.insert(&graph.id) {
            found.push(Problem::GraphTwice {
                graph: graph.id.clone(),
            });
        }
    }
    for graph in &blueprint.graphs {
        of_graph(blueprint, graph, &mut found);
        wiring::of_graph(blueprint, graph, &mut found);
    }
    wiring::once_twice(blueprint, &mut found);
    found
}

/// The ids of `parameters`.
fn ids(parameters: &[super::blueprint::Parameter]) -> Vec<&Id> {
    parameters.iter().map(|it| &it.id).collect()
}

/// The problems of each list of ids in `lists`: malformed, twice in its list, a pin's that it would clash with
/// (`reserved`), or among `taken`.
fn parameters<'a>(
    graph: &Id,
    lists: impl IntoIterator<Item = impl IntoIterator<Item = &'a Id>>,
    taken: &[&Id],
    reserved: &[&str],
    found: &mut Vec<Problem>,
) {
    for list in lists {
        let mut seen = HashSet::new();
        for id in list {
            well_formed(id, found);
            if !seen.insert(id) || reserved.contains(&id.0.as_str()) || taken.contains(&id) {
                found.push(Problem::ParameterTwice {
                    graph: graph.clone(),
                    parameter: id.clone(),
                });
            }
        }
    }
}

fn well_formed(id: &Id, found: &mut Vec<Problem>) {
    if !id.is_well_formed() {
        found.push(Problem::MalformedId { id: id.clone() });
    }
}

fn of_variable(variable: &Variable) -> Option<Problem> {
    let id = variable.id.clone();
    let typed = variable.of_type();
    if !typed.holds(&variable.default) {
        return Some(Problem::DefaultNotOfType { variable: id });
    }
    if typed.overlaps(&variable.default) {
        return Some(Problem::DefaultRangesOverlap { variable: id });
    }
    let [smallest, largest] = variable.bounds?;
    let percentage = variable.value_type == super::variable::ValueType::Percentage;
    let numeric = variable.value_type.is_numeric() && typed.shape == super::variable::Shape::ONE;
    if !numeric || smallest > largest || percentage && (smallest < 0 || largest > 100) {
        return Some(Problem::WrongBounds { variable: id });
    }
    let outside = variable
        .default
        .as_i64()
        .is_some_and(|default| !(smallest..=largest).contains(&default));
    outside.then_some(Problem::DefaultOutOfBounds { variable: id })
}

fn of_graph(blueprint: &Blueprint, graph: &Graph, found: &mut Vec<Problem>) {
    let at = || graph.id.clone();
    if let Some(signature) = &graph.function {
        parameters(
            &graph.id,
            [ids(&signature.inputs), ids(&signature.outputs)],
            &[],
            &RESERVED,
            found,
        );
        // An exit is a flow output of its calls, beside their outputs.
        let exits: Vec<&Id> = signature.exits.iter().map(|it| &it.id).collect();
        parameters(&graph.id, [exits], &ids(&signature.outputs), &RESERVED, found);
        let variables: Vec<&Id> = blueprint.variables.iter().map(|it| &it.id).collect();
        let locals: Vec<&Id> = signature.locals.iter().map(|it| &it.id).collect();
        // A local is no pin: only a variable's id would make a Get mean two things.
        parameters(&graph.id, [locals], &variables, &[], found);
        found.extend(signature.locals.iter().filter_map(of_variable));
    }
    let mut nodes = HashSet::new();
    for node in &graph.nodes {
        well_formed(&node.id, found);
        if !nodes.insert(&node.id) {
            found.push(Problem::NodeTwice {
                graph: at(),
                node: node.id.clone(),
            });
        }
        match &node.does {
            Does::Get(variable) | Does::Set(variable)
                if super::pins::variable_of(blueprint, graph, variable).is_none() =>
            {
                found.push(Problem::NoSuchVariable {
                    graph: at(),
                    node: node.id.clone(),
                    variable: variable.clone(),
                });
            }
            Does::Call(function)
                if !blueprint
                    .graphs
                    .iter()
                    .any(|known| &known.id == function && known.function.is_some()) =>
            {
                found.push(Problem::NoSuchFunction {
                    graph: at(),
                    node: node.id.clone(),
                    function: function.clone(),
                });
            }
            _ => {}
        }
    }
    let mut wires = HashSet::new();
    for wire in &graph.wires {
        for end in [&wire.from, &wire.to] {
            if !nodes.contains(&end.0) {
                found.push(Problem::WireToNoNode {
                    graph: at(),
                    node: end.0.clone(),
                });
            }
        }
        if !wires.insert((&wire.from, &wire.to)) {
            found.push(Problem::WireTwice {
                graph: at(),
                from: wire.from.0.clone(),
                to: wire.to.0.clone(),
            });
        }
    }
}

#[cfg(test)]
mod tests;
