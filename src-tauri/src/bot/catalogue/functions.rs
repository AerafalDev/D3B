//! A function's entry and returns, a return by a named exit, and a pure function's result.

use super::{Family::Function, Kind, RUN, THEN, Takes, input, of};
use crate::bot::variable::ValueType::Text;

/// This family's kinds, in the picker's order.
#[rustfmt::skip] // One kind per line reads as a table.
pub(super) const KINDS: &[Kind] = &[
    of("entry", Function, &[THEN], None),
    of("return_done", Function, &[RUN], None),
    of("return_failed", Function, &[RUN, input("reason", Text, Some("\"\""))], None),
    // v2's (ADR 0016): a return by a named exit, and a pure function's result.
    Kind { takes: &[Takes::Exit], ..of("return_exit", Function, &[RUN], None) },
    of("result", Function, &[], None),
];
