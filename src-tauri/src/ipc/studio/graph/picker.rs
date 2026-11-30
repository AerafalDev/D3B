//! What the picker may add to a graph: each node not placed yet, with its family, step and pins.

use serde::Serialize;
use specta::Type;

use std::collections::BTreeMap;

use crate::bot::{self, Blueprint};

use super::pin::{PinView, pin_views};
use super::{NodeDoes, NodeFamily, family, kind_types};

/// A node the picker may add: what it does, its family, the step from which it runs, and its pins.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct ChoiceView {
    #[serde(flatten)]
    pub does: NodeDoes,
    pub family: Option<NodeFamily>,
    pub from_step: Option<u8>,
    pub pins: Vec<PinView>,
    /// The types its wildcards may take, the first while its node notes none; omitted for any type.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    #[specta(optional)]
    pub types: Vec<String>,
}

/// What the picker may add to `graph`, each as a node not placed yet.
pub(super) fn choices(blueprint: &Blueprint, graph: &bot::Graph) -> Vec<ChoiceView> {
    let choices = bot::choices(blueprint, graph).into_iter().map(|does| {
        let node = bot::Node {
            id: bot::Id(String::new()),
            does,
            inputs: BTreeMap::new(),
            event: None,
            options: bot::Options::default(),
        };
        let (family, from_step) = family(&node);
        ChoiceView {
            does: (&node.does).into(),
            family,
            from_step,
            pins: pin_views(bot::pins(blueprint, graph, &node).unwrap_or_default(), &node.does),
            types: kind_types(&node.does),
        }
    });
    choices.collect()
}
