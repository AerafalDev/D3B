//! A blueprint's problems as the editor shows them, each with its node, its pin and what is wrong.

use serde::Serialize;
use specta::Type;

use crate::bot::{self, Problem};

/// A problem of a blueprint (`bot::Problem`), its kind for the interface to word, and where it is: its graph, its node
/// and pin, and the id it names as `subject`: the variable, function, kind, parameter or malformed id; for a wire to no
/// node, that node; for a wire twice or of another type, the node it goes to, its source being `node` (and `pin`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
pub struct ProblemView {
    pub kind: ProblemKind,
    pub graph: Option<String>,
    pub node: Option<String>,
    pub pin: Option<String>,
    pub subject: Option<String>,
}

/// The kinds of `bot::Problem`, by name.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub enum ProblemKind {
    MalformedId,
    VariableTwice,
    GraphTwice,
    NodeTwice,
    ParameterTwice,
    DefaultNotOfType,
    DefaultRangesOverlap,
    WrongBounds,
    DefaultOutOfBounds,
    NotTheBlocks,
    NoSuchVariable,
    NoSuchFunction,
    WireToNoNode,
    WireTwice,
    UnknownKind,
    OutOfPlace,
    EventSettingsOnNoEvent,
    NoSuchInput,
    ValueNotOfType,
    RangesOverlap,
    NoSuchOption,
    OptionMissing,
    CaseNotOfType,
    CaseTwice,
    TypeNotTaken,
    WildcardWithoutType,
    WireToNoPin,
    WireTheWrongWay,
    WireOfAnotherType,
    WireOfAnotherShape,
    OutputWiredTwice,
    InputFedTwice,
    InputWithoutValue,
    EventTwice,
    OwnEventTwice,
    NoSuchEvent,
    NoSuchExit,
    NotPure,
    LeaveOutsideLoop,
    ZeroDivisor,
    IndexBelowOne,
}

impl From<&Problem> for ProblemView {
    fn from(problem: &Problem) -> Self {
        use ProblemKind as K;
        let text = |id: &bot::Id| Some(id.0.clone());
        let (kind, graph, node, pin, subject) = match problem {
            Problem::MalformedId { id } => (K::MalformedId, None, None, None, text(id)),
            Problem::VariableTwice { variable } => (K::VariableTwice, None, None, None, text(variable)),
            Problem::GraphTwice { graph } => (K::GraphTwice, text(graph), None, None, None),
            Problem::NodeTwice { graph, node } => (K::NodeTwice, text(graph), text(node), None, None),
            Problem::ParameterTwice { graph, parameter } => {
                (K::ParameterTwice, text(graph), None, None, text(parameter))
            }
            Problem::DefaultNotOfType { variable } => (K::DefaultNotOfType, None, None, None, text(variable)),
            Problem::DefaultRangesOverlap { variable } => (K::DefaultRangesOverlap, None, None, None, text(variable)),
            Problem::WrongBounds { variable } => (K::WrongBounds, None, None, None, text(variable)),
            Problem::DefaultOutOfBounds { variable } => (K::DefaultOutOfBounds, None, None, None, text(variable)),
            Problem::NotTheBlocks { variable } => (K::NotTheBlocks, None, None, None, text(variable)),
            Problem::NoSuchVariable { graph, node, variable } => {
                (K::NoSuchVariable, text(graph), text(node), None, text(variable))
            }
            Problem::NoSuchFunction { graph, node, function } => {
                (K::NoSuchFunction, text(graph), text(node), None, text(function))
            }
            Problem::WireToNoNode { graph, node } => (K::WireToNoNode, text(graph), None, None, text(node)),
            Problem::WireTwice { graph, from, to } => (K::WireTwice, text(graph), text(from), None, text(to)),
            Problem::UnknownKind { graph, node, kind } => (K::UnknownKind, text(graph), text(node), None, text(kind)),
            Problem::OutOfPlace { graph, node } => (K::OutOfPlace, text(graph), text(node), None, None),
            Problem::EventSettingsOnNoEvent { graph, node } => {
                (K::EventSettingsOnNoEvent, text(graph), text(node), None, None)
            }
            Problem::NoSuchInput { graph, node, pin } => (K::NoSuchInput, text(graph), text(node), text(pin), None),
            Problem::ValueNotOfType { graph, node, pin } => {
                (K::ValueNotOfType, text(graph), text(node), text(pin), None)
            }
            Problem::RangesOverlap { graph, node, pin } => (K::RangesOverlap, text(graph), text(node), text(pin), None),
            Problem::NoSuchOption { graph, node, option } => {
                (K::NoSuchOption, text(graph), text(node), None, text(option))
            }
            Problem::OptionMissing { graph, node, option } => {
                (K::OptionMissing, text(graph), text(node), None, text(option))
            }
            Problem::CaseNotOfType { graph, node, pin } => (K::CaseNotOfType, text(graph), text(node), text(pin), None),
            Problem::CaseTwice { graph, node, pin } => (K::CaseTwice, text(graph), text(node), text(pin), None),
            Problem::TypeNotTaken { graph, node } => (K::TypeNotTaken, text(graph), text(node), None, None),
            Problem::WildcardWithoutType { graph, node } => {
                (K::WildcardWithoutType, text(graph), text(node), None, None)
            }
            Problem::WireToNoPin { graph, node, pin } => (K::WireToNoPin, text(graph), text(node), text(pin), None),
            Problem::WireTheWrongWay { graph, node, pin } => {
                (K::WireTheWrongWay, text(graph), text(node), text(pin), None)
            }
            Problem::WireOfAnotherType { graph, from, to } => (
                K::WireOfAnotherType,
                text(graph),
                text(&from.0),
                text(&from.1),
                text(&to.0),
            ),
            Problem::WireOfAnotherShape { graph, from, to } => (
                K::WireOfAnotherShape,
                text(graph),
                text(&from.0),
                text(&from.1),
                text(&to.0),
            ),
            Problem::OutputWiredTwice { graph, node, pin } => {
                (K::OutputWiredTwice, text(graph), text(node), text(pin), None)
            }
            Problem::InputFedTwice { graph, node, pin } => (K::InputFedTwice, text(graph), text(node), text(pin), None),
            Problem::InputWithoutValue { graph, node, pin } => {
                (K::InputWithoutValue, text(graph), text(node), text(pin), None)
            }
            Problem::EventTwice { graph, node } => (K::EventTwice, text(graph), text(node), None, None),
            Problem::OwnEventTwice { event } => (K::OwnEventTwice, None, None, None, text(event)),
            Problem::NoSuchEvent { graph, node, event } => (K::NoSuchEvent, text(graph), text(node), None, text(event)),
            Problem::NoSuchExit { graph, node, exit } => (K::NoSuchExit, text(graph), text(node), None, text(exit)),
            Problem::NotPure { graph, node } => (K::NotPure, text(graph), text(node), None, None),
            Problem::LeaveOutsideLoop { graph, node } => (K::LeaveOutsideLoop, text(graph), text(node), None, None),
            Problem::ZeroDivisor { graph, node, pin } => (K::ZeroDivisor, text(graph), text(node), text(pin), None),
            Problem::IndexBelowOne { graph, node, pin } => (K::IndexBelowOne, text(graph), text(node), text(pin), None),
        };
        Self {
            kind,
            graph,
            node,
            pin,
            subject,
        }
    }
}
