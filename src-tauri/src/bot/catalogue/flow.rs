//! Where the flow goes: branches, loops, the kinds that remember, waits and stops, Retry.

use super::{FAILED, Family::Flow, Kind, REASON, RUN, Side, THEN, Takes, exec, input, of, output, wildcard};
use crate::bot::variable::ValueType::{Bool, Duration, Number, Percentage, Text};

/// This family's kinds, in the picker's order.
#[rustfmt::skip] // One kind per line reads as a table.
pub(super) const KINDS: &[Kind] = &[
    of("if", Flow, &[RUN, input("condition", Bool, None), exec("true", Side::Out), exec("false", Side::Out)], None),
    of("wait", Flow, &[RUN, THEN, input("duration", Duration, Some("60"))], None),
    // Sitting no longer gives life back faster: life comes back alone, out of a fight (the owner, 2026-11-14).
    of("wait_for_life", Flow, &[RUN, THEN, input("life", Percentage, Some("90"))], None),
    of("finish", Flow, &[RUN], None),
    // v2's flow (`docs/bot.md`, "The flow's kinds (v2.3)"): Sequence runs its outputs in turn, its last the rest of the
    // flow; Switch follows the case its value is, or Otherwise.
    Kind { takes: &[Takes::Count { pin: exec("then", Side::Out), least: 2 }], ..of("sequence", Flow, &[RUN], None) },
    Kind { takes: &[Takes::Cases], ..of("switch", Flow, &[RUN, wildcard("value", Side::In, false), exec("otherwise", Side::Out)], None) },
    // The loops (the owner, 2026-11-17): each its body, run again as its flow ends, then Completed; indexes from 1, a
    // list read once as the flow enters; Leave the loop ends the nearest one's body and goes on out of its Completed.
    of("repeat", Flow, &[RUN, input("times", Number, Some("3")), exec("body", Side::Out), output("index", Number), exec("completed", Side::Out)], None),
    of("while", Flow, &[RUN, input("condition", Bool, None), exec("body", Side::Out), exec("completed", Side::Out)], None),
    of("for_each", Flow, &[RUN, wildcard("list", Side::In, true), exec("body", Side::Out), wildcard("element", Side::Out, false), output("index", Number), exec("completed", Side::Out)], None),
    of("leave_loop", Flow, &[RUN], None),
    // The kinds that remember, each its memory for the whole run (the owner, 2026-11-17): Do N times, 1 by default for
    // Do once, re-armed by its second flow input; Alternate, first then second; Pick the least recently picked.
    of("do_n_times", Flow, &[RUN, exec("reset", Side::In), input("times", Number, Some("1")), THEN], None),
    of("alternate", Flow, &[RUN, exec("first", Side::Out), exec("second", Side::Out)], None),
    of("pick", Flow, &[RUN, wildcard("list", Side::In, true), THEN, wildcard("element", Side::Out, false)], None),
    // Waits and stops (the owner, 2026-11-17): Wait until a condition, at most a duration (0 for no limit); Block with a
    // reason; Pause and notify, which pauses the run past itself, so that resuming (step 4) goes on after it.
    of("wait_until", Flow, &[RUN, input("condition", Bool, None), input("longest", Duration, Some("0")), THEN, exec("too_long", Side::Out)], None),
    of("block", Flow, &[RUN, input("reason", Text, None)], None),
    of("pause_notify", Flow, &[RUN, input("text", Text, None), THEN], None),
    // Retry (the owner, 2026-11-17): a node whose body is tried up to N times, the first included; an unlinked Failed
    // inside it starts the next try, and after the last one it goes out of Failed with the reason.
    of("retry", Flow, &[RUN, input("times", Number, Some("3")), exec("try", Side::Out), output("index", Number), THEN, FAILED, REASON], None),
];
