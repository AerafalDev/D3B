//! What the character does in the game, each ending Done or Failed, marked with the step that makes it run.

use super::{DONE, FAILED, Family::Action, Kind, REASON, RUN, input, of, output};
use crate::bot::variable::ValueType::{Bank, Items, Number, Percentage, Text, Zone};

/// This family's kinds, in the picker's order.
#[rustfmt::skip] // One kind per line reads as a table.
pub(super) const KINDS: &[Kind] = &[
    of("go_to_zone", Action, &[RUN, DONE, FAILED, REASON, input("zone", Zone, None)], Some(4)),
    of("harvest_until", Action, &[RUN, DONE, FAILED, REASON, input("zone", Zone, None), input("what", Items, Some("\"all\"")), input("pods", Percentage, Some("90")), output("count", Number)], Some(5)),
    of("go_to_bank", Action, &[RUN, DONE, FAILED, REASON, input("bank", Bank, Some("\"nearest\""))], Some(5)),
    of("deposit_all_but", Action, &[RUN, DONE, FAILED, REASON, input("keep", Items, Some("\"none\""))], Some(5)),
    of("hunt_until", Action, &[RUN, DONE, FAILED, REASON, input("zone", Zone, None), input("pods", Percentage, Some("90"))], Some(6)),
    of("notify", Action, &[RUN, DONE, input("text", Text, None)], None),
];
