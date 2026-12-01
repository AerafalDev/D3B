//! The world graph's criteria, answered on what D3B knows of the character (the owner, 2026-12-01: answer the codes
//! D3B knows, as `main` D71 did, every other one closing its transition).
//!
//! The syntax is the client's, as `main` measured it on 3.7.12.12 (D71) and the graph of 3.7.14.18 shows it (1,000 of
//! its 31,422 transitions hold one, 628 distinct): conditions of a two-letter code, an operator and a value, grouped by
//! brackets and joined by `&` or `|`, never both in one group; at times a `#` before a group, whose conditions are on
//! the cell, or a context in square brackets. A criterion answers met, unmet or unknown: a group of `&` is unmet as
//! soon as one condition is, a group of `|` met as soon as one is, and what is left unknown. A code D3B does not know,
//! an operator other than `=`, `!`, `>` and `<`, a value that is not a number, or a context, answers unknown.
//!
//! The codes D3B answers, their meaning `main`'s reading of the client's classes (inferred, not measured on the
//! server): `PL` the character's level; `PO` an object held, `PO=item` at least one, `PO!item` none, `PO>item,n` more
//! than n; `PJ` and `Pj` a profession, `PJ=job` had, `PJ>job,level` above a level; `Pm`, `PB` and `Po` the map,
//! sub-area and area acted on; `PC` the cell acted from, met while a path is planned on no cell yet (D71, D73).

use std::collections::HashMap;

use crate::game::View;

/// What a criterion answers.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Answer {
    Met,
    Unmet,
    Unknown,
}

impl Answer {
    fn of(met: bool) -> Self {
        if met { Self::Met } else { Self::Unmet }
    }
}

/// What D3B knows of the character, which the codes are answered on; `None` where it does not know.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(crate) struct Facts {
    pub level: Option<i64>,
    /// How many of each item it holds, worn or not.
    pub items: Option<HashMap<i64, i64>>,
    /// Each profession's level.
    pub jobs: Option<HashMap<i64, i64>>,
}

impl Facts {
    /// What `view` says of the character: its level, the items its inventory holds and its professions' levels, each
    /// unknown until read.
    pub(crate) fn of(view: &View) -> Self {
        let items = view.inventory.as_ref().map(|inventory| {
            let mut items = HashMap::new();
            for stack in inventory.stacks.values() {
                *items.entry(i64::from(stack.item)).or_insert(0) += i64::from(stack.quantity);
            }
            items
        });
        let jobs = view.jobs.as_ref().map(|jobs| {
            jobs.jobs
                .iter()
                .map(|(job, known)| (i64::from(*job), i64::from(known.level)))
                .collect()
        });
        Self {
            level: view.who.as_ref().map(|who| i64::from(who.level)),
            items,
            jobs,
        }
    }
}

/// Where a criterion is answered: the map its transition leaves (D71), its sub-area and area when known, and the cell
/// acted from, none while a path is planned.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub(crate) struct At {
    pub map: Option<i64>,
    pub sub_area: Option<i64>,
    pub area: Option<i64>,
    pub cell: Option<i64>,
}

/// A criterion read once: a condition, or a group joined by `&` or `|`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Criterion {
    Condition {
        code: String,
        operator: char,
        arguments: Vec<String>,
    },
    All(Vec<Criterion>),
    Any(Vec<Criterion>),
    /// What D3B cannot read: a context, a group mixing `&` and `|`, text it does not parse.
    Unreadable,
}

impl Criterion {
    /// The criterion `text` reads as.
    pub(crate) fn read(text: &str) -> Self {
        let chars: Vec<char> = text.chars().filter(|c| !c.is_whitespace()).collect();
        let count = |wanted: char| chars.iter().filter(|c| **c == wanted).count();
        // A bracket never closed, or closing nothing: the text is not the client's syntax.
        if count('(') != count(')') || count('[') != count(']') {
            return Self::Unreadable;
        }
        let mut at = 0;
        let criterion = group(&chars, &mut at);
        if at == chars.len() { criterion } else { Self::Unreadable }
    }

    /// What it answers on `facts` at `at`.
    pub(crate) fn answer(&self, facts: &Facts, at: At) -> Answer {
        match self {
            Self::Condition {
                code,
                operator,
                arguments,
            } => condition(facts, at, code, *operator, arguments),
            Self::All(parts) => {
                let answers: Vec<Answer> = parts.iter().map(|part| part.answer(facts, at)).collect();
                if answers.contains(&Answer::Unmet) {
                    Answer::Unmet
                } else if answers.iter().all(|answer| *answer == Answer::Met) {
                    Answer::Met
                } else {
                    Answer::Unknown
                }
            }
            Self::Any(parts) => {
                let answers: Vec<Answer> = parts.iter().map(|part| part.answer(facts, at)).collect();
                if answers.contains(&Answer::Met) {
                    Answer::Met
                } else if answers.iter().all(|answer| *answer == Answer::Unmet) {
                    Answer::Unmet
                } else {
                    Answer::Unknown
                }
            }
            Self::Unreadable => Answer::Unknown,
        }
    }
}

/// A group from `at`: terms joined by one kind of joint, up to a closing bracket or the end.
fn group(chars: &[char], at: &mut usize) -> Criterion {
    let mut parts = vec![term(chars, at)];
    let mut joint = None;
    while let Some(&next) = chars.get(*at) {
        if next != '&' && next != '|' {
            break;
        }
        if joint.is_some_and(|joint| joint != next) {
            return Criterion::Unreadable;
        }
        joint = Some(next);
        *at += 1;
        parts.push(term(chars, at));
    }
    match (joint, parts.len()) {
        (_, 1) => parts.pop().unwrap_or(Criterion::Unreadable),
        (Some('|'), _) => Criterion::Any(parts),
        _ => Criterion::All(parts),
    }
}

/// A term from `at`: a bracketed group, a `#` group, or a condition.
fn term(chars: &[char], at: &mut usize) -> Criterion {
    match chars.get(*at) {
        Some('#') => {
            *at += 1;
            term(chars, at)
        }
        Some('(') => {
            *at += 1;
            let inner = group(chars, at);
            if chars.get(*at) == Some(&')') {
                *at += 1;
                inner
            } else {
                Criterion::Unreadable
            }
        }
        Some('[') => {
            // A context D3B does not read: skipped to its end, the term after it read and left unknown; never closed,
            // the whole criterion is unreadable.
            while chars.get(*at).is_some_and(|c| *c != ']') {
                *at += 1;
            }
            if *at < chars.len() {
                *at += 1;
                let _ = term(chars, at);
            }
            Criterion::Unreadable
        }
        _ => condition_text(chars, at),
    }
}

/// A condition from `at`: two letters, an operator, and a value up to a joint or a bracket.
fn condition_text(chars: &[char], at: &mut usize) -> Criterion {
    let start = *at;
    while chars.get(*at).is_some_and(|c| !matches!(c, '&' | '|' | '(' | ')')) {
        *at += 1;
    }
    let text = &chars[start..*at];
    if text.len() < 3 || !text[0].is_ascii_alphabetic() || !text[1].is_ascii_alphabetic() {
        return Criterion::Unreadable;
    }
    let value: String = text[3..].iter().collect();
    Criterion::Condition {
        code: text[..2].iter().collect(),
        operator: text[2],
        arguments: value.split(',').map(str::to_owned).collect(),
    }
}

/// What the condition `code operator arguments` answers on `facts` at `at`.
fn condition(facts: &Facts, at: At, code: &str, operator: char, arguments: &[String]) -> Answer {
    match code {
        "PL" => compare(facts.level, operator, arguments),
        "PO" => held(facts.items.as_ref(), operator, arguments),
        "PJ" | "Pj" => held(facts.jobs.as_ref(), operator, arguments),
        "Pm" => compare(at.map, operator, arguments),
        "PB" => compare(at.sub_area, operator, arguments),
        "Po" => compare(at.area, operator, arguments),
        // On no cell yet, a path being planned: met, the walk then going to the cells it names (D71, D73).
        "PC" if at.cell.is_none() => Answer::Met,
        "PC" => compare(at.cell, operator, arguments),
        _ => Answer::Unknown,
    }
}

/// A known value against the one argument.
fn compare(known: Option<i64>, operator: char, arguments: &[String]) -> Answer {
    let (Some(value), [wanted]) = (known, arguments) else {
        return Answer::Unknown;
    };
    wanted
        .parse()
        .map_or(Answer::Unknown, |wanted| compared(value, operator, wanted))
}

fn compared(value: i64, operator: char, wanted: i64) -> Answer {
    match operator {
        '=' => Answer::of(value == wanted),
        '!' => Answer::of(value != wanted),
        '>' => Answer::of(value > wanted),
        '<' => Answer::of(value < wanted),
        _ => Answer::Unknown,
    }
}

/// How many of the id the first argument names `counts` holds, against the second argument, or alone whether it holds
/// any (`=`) or none (`!`).
fn held(counts: Option<&HashMap<i64, i64>>, operator: char, arguments: &[String]) -> Answer {
    let Some(counts) = counts else { return Answer::Unknown };
    let Some(Ok(id)) = arguments.first().map(|id| id.parse::<i64>()) else {
        return Answer::Unknown;
    };
    let count = counts.get(&id).copied().unwrap_or(0);
    match arguments {
        [_, wanted] => wanted
            .parse()
            .map_or(Answer::Unknown, |wanted| compared(count, operator, wanted)),
        [_] => match operator {
            '=' => Answer::of(count > 0),
            '!' => Answer::of(count == 0),
            _ => Answer::Unknown,
        },
        _ => Answer::Unknown,
    }
}

#[cfg(test)]
mod tests;
