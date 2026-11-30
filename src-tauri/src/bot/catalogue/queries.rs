//! What the game is, read when the node that uses it runs.

use super::{Family::Query, Kind, input, of, output};
use crate::bot::variable::ValueType::{Items, Job, Number, Percentage};

/// This family's kinds, in the picker's order.
#[rustfmt::skip] // One kind per line reads as a table.
pub(super) const KINDS: &[Kind] = &[
    of("life_percent", Query, &[output("value", Percentage)], None),
    of("pods_percent", Query, &[output("value", Percentage)], None),
    // The items a profession harvests, from the data's skills (3.7.13.17, `artifacts/studies/items.md`, verified):
    // `job-harvest` reads its setting through it (the owner, 2026-11-14).
    of("job_resources", Query, &[input("job", Job, None), output("value", Items)], None),
    of("level", Query, &[output("value", Number)], None),
];
