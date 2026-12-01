//! What a kind of node does when the flow reaches it, behind one trait (ADR 0017), and what it may use while it runs:
//! its inputs, pulled through their wires, its outputs, its own counter, the clock and the observed state. The engine
//! knows no kind; each brings its behaviour.

use std::collections::{BTreeMap, HashMap};
use std::time::Instant;

use serde_json::Value;

use super::frame::{Body, Call, Slot};
use super::knows::Knows;
use super::program::Program;
use super::random::Random;
use super::values::{self, Trace};
use super::variables::Variables;
use crate::bot::Type;
use crate::game::View;

/// The behaviour of a kind of node.
pub(crate) trait Behaviour: Sync {
    /// Whether a flow starts at its node: the main one, or a function's.
    fn starts(&self) -> Option<Starts> {
        None
    }

    /// The flow reached its node, or comes back to it.
    fn run(&self, cx: &mut Cx<'_>, resume: Resume) -> Result<Step, Fault> {
        let _ = (cx, resume);
        Err(Fault::NoFlow)
    }

    /// The value of its output `pin`, for a node without flow, read when the node that uses it runs.
    fn value(&self, cx: &mut Cx<'_>, pin: &str) -> Result<Value, Fault> {
        let _ = cx;
        Err(Fault::NoValue { pin: pin.to_owned() })
    }
}

/// Where a flow starts.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Starts {
    /// The main flow, "On start".
    Main,
    /// A function's flow, when it is called.
    Call,
    /// Another event's flow, which (26) runs by its priority and mode; nothing starts it before.
    Event,
}

/// Why the flow is at a node.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Resume {
    /// It came in through its flow input `pin` (empty where a flow starts), or comes back to the node at work after an
    /// interruption: it starts over, as actions are goal-shaped.
    Enter { pin: String },
    /// The node waits, and the clock or the observed state may have changed.
    Tick,
    /// The chain it ran ended.
    ChainEnded,
    /// Leave the loop was reached in the chain it ran.
    Left,
    /// The try it ran failed with this reason, its Failed linked to nothing.
    Failed(String),
}

/// What the node does next.
#[derive(Debug, Clone, PartialEq)]
pub(crate) enum Step {
    /// The flow goes out of `pin`; one wired to nothing ends the chain.
    Go(String),
    /// It failed: the flow goes out of `failed` with the reason, and blocks the character if nothing is wired there.
    Failed(String),
    /// It runs the chain out of `pin`, a body of `body`'s, and is resumed when that ends.
    Chain { pin: String, body: Body },
    /// It waits on the observed state, or on the clock until then at the latest; `ends` is when it ends on its own at
    /// the latest, which the status line says (B9): a Wait's end, a Wait until's longest, an action's stall.
    Wait {
        until: Option<Instant>,
        ends: Option<Instant>,
    },
    /// The function ends by this exit, giving back its outputs.
    Return {
        exit: Exit,
        outputs: BTreeMap<String, Value>,
    },
    /// Leave the nearest loop.
    Leave,
    /// The run pauses on the node at work, which the run's resume runs again (Pause and notify's).
    Pause,
    /// The run is finished.
    Finish,
    /// The character is blocked with this reason.
    Block(String),
}

impl Step {
    pub(crate) fn go(pin: &str) -> Self {
        Self::Go(pin.to_owned())
    }
}

/// How a function ended, which its call follows.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Exit {
    Done,
    Failed(String),
    /// One of its named exits.
    Named(String),
}

/// A value that cannot be had, or a node used against its kind: the character blocks with it, never a panic.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub(crate) enum Fault {
    #[error("the input {pin} has no value")]
    Missing { pin: String },
    #[error("the output {pin} of {node} is read before its node ran")]
    NotGiven { node: String, pin: String },
    #[error("the node has no value {pin}")]
    NoValue { pin: String },
    #[error("the node takes no flow")]
    NoFlow,
    #[error("the input {pin} is not of its type")]
    NotOfType { pin: String },
    #[error("a number too large")]
    TooLarge,
    #[error("values that read one another")]
    Circle,
    #[error("Leave the loop outside a loop")]
    NotInALoop,
    #[error("the variable {variable} does not take this value")]
    Refused { variable: String },
    #[error("the {what} is not seen yet")]
    NotSeen { what: String },
    #[error("the list {pin} is empty")]
    Empty { pin: String },
    #[error("the input {pin} divides by 0")]
    DividedByZero { pin: String },
    #[error("no element {index} in a list of {length}")]
    OutOfList { index: i64, length: usize },
}

/// What a node may use while it runs.
pub(crate) struct Cx<'a> {
    pub(super) program: &'a Program,
    pub(super) graph: usize,
    pub(super) node: usize,
    /// How many values deep the read is: those the node at work reads are traced.
    pub(super) depth: u32,
    /// The values computed for the node at work, by node and pin: each once, however many inputs read it.
    pub(super) read: HashMap<(usize, String), Value>,
    /// The deepest node without flow whose value could not be had: what the character blocks on.
    pub(super) failed_at: Option<usize>,
    pub(super) call: &'a mut Call,
    pub(super) variables: &'a mut Variables,
    pub(super) kept: &'a mut HashMap<(usize, usize), Slot>,
    pub(super) random: &'a mut Random,
    pub(super) trace: &'a mut Trace,
    pub(super) notices: &'a mut Vec<Notice>,
    pub(super) view: &'a View,
    pub(super) knows: &'a dyn Knows,
    pub(super) now: Instant,
}

impl Cx<'_> {
    /// The value of input `pin`, through its wire, its typed value or its pin's default; what the node at work reads
    /// is kept in the trace.
    pub(crate) fn input(&mut self, pin: &str) -> Result<Value, Fault> {
        let value = values::pull(self, pin)?;
        if self.depth == 0 {
            let code = &self.program.graphs[self.graph];
            self.trace
                .keep(&code.id, &code.nodes[self.node].id, pin, &value, self.now);
        }
        Ok(value)
    }

    /// Input `pin` as a whole number.
    pub(crate) fn number(&mut self, pin: &str) -> Result<i64, Fault> {
        let value = self.input(pin)?;
        value.as_i64().ok_or_else(|| Fault::NotOfType { pin: pin.to_owned() })
    }

    /// Input `pin` as yes or no.
    pub(crate) fn condition(&mut self, pin: &str) -> Result<bool, Fault> {
        let value = self.input(pin)?;
        value.as_bool().ok_or_else(|| Fault::NotOfType { pin: pin.to_owned() })
    }

    /// The exit the node at work returns by, as its options name it.
    pub(crate) fn named(&self) -> Option<String> {
        self.program.graphs[self.graph].nodes[self.node].named.clone()
    }

    /// The node's flow outputs, in its pins' order.
    pub(crate) fn outs(&self) -> &[String] {
        &self.program.graphs[self.graph].nodes[self.node].outs
    }

    /// The type of input `pin`, as its wire brings it or its own pin carries it; none for a hole typed, which is text.
    pub(crate) fn type_of(&self, pin: &str) -> Option<Type> {
        self.program.graphs[self.graph].nodes[self.node].types.get(pin).copied()
    }

    /// The node's template, a Text's.
    pub(crate) fn template(&self) -> Option<&str> {
        self.program.graphs[self.graph].nodes[self.node].text.as_deref()
    }

    /// The node's cases, Switch's.
    pub(crate) fn cases(&self) -> &[Value] {
        &self.program.graphs[self.graph].nodes[self.node].cases
    }

    /// The node's value inputs, in its pins' order.
    pub(crate) fn inputs(&self) -> Vec<String> {
        let code = &self.program.graphs[self.graph].nodes[self.node];
        code.inputs.iter().map(|(pin, _)| pin.clone()).collect()
    }

    /// Gives output `pin`, which the nodes it feeds read from now on.
    pub(crate) fn give(&mut self, pin: &str, value: Value) {
        self.call.outputs.insert((self.node, pin.to_owned()), value);
    }

    /// The node's own counter, kept for this call (the whole run in an event graph), empty at first.
    pub(crate) fn slot(&mut self) -> &mut Slot {
        self.call.slots.entry(self.node).or_default()
    }

    /// What the node keeps for the whole run, in a function called many times too (the owner, 2026-11-17), empty at
    /// first.
    pub(crate) fn kept(&mut self) -> &mut Slot {
        self.kept.entry((self.graph, self.node)).or_default()
    }

    /// A whole number from `low` to `high`, both included, from the run's random source.
    pub(crate) fn draw(&mut self, low: i64, high: i64) -> i64 {
        self.random.between(low, high)
    }

    /// Keeps in the trace the value `pin` of the node at work gives, whatever the depth it is read at: a random
    /// node's, so the debugger shows each draw as the value it gave.
    pub(crate) fn traced(&mut self, pin: &str, value: Value) -> Value {
        let code = &self.program.graphs[self.graph];
        self.trace
            .keep(&code.id, &code.nodes[self.node].id, pin, &value, self.now);
        value
    }

    pub(crate) fn now(&self) -> Instant {
        self.now
    }

    pub(crate) fn view(&self) -> &View {
        self.view
    }

    pub(crate) fn knows(&self) -> &dyn Knows {
        self.knows
    }

    /// Tells the player `text`: Notify's, kept until the run's notices are taken.
    pub(crate) fn notify(&mut self, text: &str) {
        if self.notices.len() == Notice::KEPT {
            self.notices.remove(0);
        }
        self.notices.push(Notice {
            text: text.to_owned(),
            at: self.now,
        });
    }
}

/// A text Notify told the player.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Notice {
    pub(crate) text: String,
    pub(crate) at: Instant,
}

impl Notice {
    /// How many wait to be taken (settled alone): a Notify in a fast loop drops the oldest.
    pub(crate) const KEPT: usize = 100;
}
