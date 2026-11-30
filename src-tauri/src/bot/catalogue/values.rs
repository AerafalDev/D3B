//! The values computed from their inputs when read (`docs/bot.md`, "The values (v2.4)").

use super::{Family::Value, Kind, ORDERED, Side, Takes, input, of, output, wildcard};
use crate::bot::variable::ValueType::{Bool, Duration, Number, Percentage, Text};

/// This family's kinds, in the picker's order.
#[rustfmt::skip] // One kind per line reads as a table.
pub(super) const KINDS: &[Kind] = &[
    // v1's "at least", now any two values compared in order (ADR 0016): numbers, percentages, durations, times.
    Kind { types: ORDERED, ..of("greater_or_equal", Value, &[wildcard("a", Side::In, false), wildcard("b", Side::In, false), output("value", Bool)], None) },
    of("minutes", Value, &[input("minutes", Number, Some("1")), output("value", Duration)], None),
    of("add", Value, &[input("a", Number, None), input("b", Number, None), output("value", Number)], None),
    // The comparisons, logic and Choose (the owner, 2026-11-17): `=` and `≠` of any one type; the order of numbers,
    // percentages, durations and times; AND and OR of N inputs; Choose reading only the side it takes.
    of("equal", Value, &[wildcard("a", Side::In, false), wildcard("b", Side::In, false), output("value", Bool)], None),
    of("not_equal", Value, &[wildcard("a", Side::In, false), wildcard("b", Side::In, false), output("value", Bool)], None),
    Kind { types: ORDERED, ..of("less", Value, &[wildcard("a", Side::In, false), wildcard("b", Side::In, false), output("value", Bool)], None) },
    Kind { types: ORDERED, ..of("less_or_equal", Value, &[wildcard("a", Side::In, false), wildcard("b", Side::In, false), output("value", Bool)], None) },
    Kind { types: ORDERED, ..of("greater", Value, &[wildcard("a", Side::In, false), wildcard("b", Side::In, false), output("value", Bool)], None) },
    Kind { types: ORDERED, ..of("between", Value, &[wildcard("value", Side::In, false), wildcard("low", Side::In, false), wildcard("high", Side::In, false), output("value", Bool)], None) },
    Kind { takes: &[Takes::Count { pin: input("in", Bool, None), least: 2 }], ..of("and", Value, &[output("value", Bool)], None) },
    Kind { takes: &[Takes::Count { pin: input("in", Bool, None), least: 2 }], ..of("or", Value, &[output("value", Bool)], None) },
    of("not", Value, &[input("value", Bool, None), output("value", Bool)], None),
    of("choose", Value, &[input("condition", Bool, None), wildcard("if_true", Side::In, false), wildcard("if_false", Side::In, false), wildcard("value", Side::Out, false)], None),
    // Arithmetic of whole numbers only (the owner, 2026-11-17), two inputs each; ÷ and % of round down, a remainder is
    // never negative (settled alone); a duration by N seconds, as by N minutes.
    of("subtract", Value, &[input("a", Number, None), input("b", Number, None), output("value", Number)], None),
    of("multiply", Value, &[input("a", Number, None), input("b", Number, None), output("value", Number)], None),
    of("divide", Value, &[input("a", Number, None), input("b", Number, Some("1")), output("value", Number)], None),
    of("remainder", Value, &[input("a", Number, None), input("b", Number, Some("2")), output("value", Number)], None),
    of("min", Value, &[input("a", Number, None), input("b", Number, None), output("value", Number)], None),
    of("max", Value, &[input("a", Number, None), input("b", Number, None), output("value", Number)], None),
    of("clamp", Value, &[input("value", Number, None), input("low", Number, None), input("high", Number, None), output("value", Number)], None),
    of("percent_of", Value, &[input("percent", Number, Some("50")), input("of", Number, None), output("value", Number)], None),
    of("seconds", Value, &[input("seconds", Number, Some("30")), output("value", Duration)], None),
    // Randomness, numbers only (the owner, 2026-11-17: no random duration node, which would look like the humanlike
    // timings `CLAUDE.md` refuses); each draw from the run's fresh seed, kept in the trace.
    of("random_number", Value, &[input("low", Number, Some("1")), input("high", Number, Some("6")), output("value", Number)], None),
    of("chance", Value, &[input("percent", Percentage, Some("50")), output("value", Bool)], None),
    of("random_element", Value, &[wildcard("list", Side::In, true), wildcard("element", Side::Out, false)], None),
    // The lists (the owner, 2026-11-17): one made of its inputs (at least 1, "+"), its length, contains, element n°
    // from 1, first, position of (0 when absent), and `=` of two lists by their order.
    Kind { takes: &[Takes::Count { pin: wildcard("in", Side::In, false), least: 1 }], ..of("make_list", Value, &[wildcard("value", Side::Out, true)], None) },
    of("length", Value, &[wildcard("list", Side::In, true), output("value", Number)], None),
    of("contains", Value, &[wildcard("list", Side::In, true), wildcard("element", Side::In, false), output("value", Bool)], None),
    of("element_at", Value, &[wildcard("list", Side::In, true), input("index", Number, Some("1")), wildcard("element", Side::Out, false)], None),
    of("first", Value, &[wildcard("list", Side::In, true), wildcard("element", Side::Out, false)], None),
    of("position_of", Value, &[wildcard("list", Side::In, true), wildcard("element", Side::In, false), output("value", Number)], None),
    // Text and Join (the owner, 2026-11-17): a template whose `{holes}` are inputs of any value, each read by its words,
    // a game thing by its name; Join, a list's elements one after another, its separator ", " by default.
    Kind { takes: &[Takes::Text], ..of("text", Value, &[output("value", Text)], None) },
    of("join", Value, &[wildcard("list", Side::In, true), input("separator", Text, Some("\", \"")), output("value", Text)], None),
    of("equal_lists", Value, &[wildcard("a", Side::In, true), wildcard("b", Side::In, true), output("value", Bool)], None),
];
