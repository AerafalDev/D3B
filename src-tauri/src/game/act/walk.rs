//! The walk on the map (step 4, ADR 0021): to the nearest of some cells, in one walk or more, its outcome read on the
//! server's last word (lessons, "A walk's outcome is the server's last word"). Measured by the C# version on 3.7.12.12
//! and checked on the owner's captures: the server shows the walk 28 to 147 ms after the request, the client confirms
//! it once arrived, 0.38 to 2.9 s after, and the server answers the confirmation; a walk from another cell than the
//! character's is refused, naming the cell it stands on (`main` D69).

use std::collections::VecDeque;
use std::fmt;
use std::sync::Arc;
use std::time::{Duration, Instant};

use super::reflexes::last_rank;
use super::{Act, Deadline, Interruption, Outcome, Poll};
use crate::game::path::cell_path::{CellPath, PathError, Turn};
use crate::game::path::ground::Ground;
use crate::game::path::walks::{aside, walks};
use crate::game::{Context, View};
use crate::protocol::Request;
use crate::protocol::game::MapMovementRequest;

/// Why a walk did not arrive, typed (ADR 0021).
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum WalkRefused {
    /// The character is in a fight: its walks are the fight's.
    InFight,
    /// The character is on another map than the walk's, or none is known.
    OtherMap { on: Option<i64> },
    /// The character's cell is not known yet.
    CellUnknown,
    /// No walk reaches a cell asked.
    NoWay(PathError),
    /// The server refused it, the character standing on the cell it names; `shown` when it had shown the walk first
    /// (`main` D517: refused, confirmed or not).
    Refused { at: Option<i32>, shown: bool },
    /// A map was named while it went: a map action's cell crossed (`main` D73).
    MapChanged { to: i64 },
    /// The walk was confirmed with the character elsewhere than its end: the server cut it (`main` D89).
    Elsewhere { at: Option<i32> },
}

impl fmt::Display for WalkRefused {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InFight => f.write_str("the character is in a fight"),
            Self::OtherMap { on: Some(map) } => write!(f, "the character is on map {map}"),
            Self::OtherMap { on: None } => f.write_str("the character's map is not known"),
            Self::CellUnknown => f.write_str("the character's cell is not known"),
            Self::NoWay(error) => write!(f, "{error}"),
            Self::Refused { at: Some(cell), .. } => {
                write!(f, "the server refused the walk, the character on cell {cell}")
            }
            Self::Refused { at: None, .. } => f.write_str("the server refused the walk"),
            Self::MapChanged { to } => write!(f, "the walk changed maps, to {to}"),
            Self::Elsewhere { at: Some(cell) } => write!(f, "the walk ended on cell {cell}, not its end"),
            Self::Elsewhere { at: None } => f.write_str("the walk ended elsewhere than its end"),
        }
    }
}

/// The deadlines of a walk (ADR 0028, the game's own table): the server shows it within 150 ms (`main` D69: 28 to
/// 147 ms), the client confirms it once arrived, a step at most 186 ms running and 491 ms walking (D69), and the
/// server answers the confirmation in 30 ms: half a second to be shown, then 1 s and half a second a step.
const TO_BE_SHOWN: Duration = Duration::from_millis(500);
const TO_ARRIVE: Duration = Duration::from_secs(1);
const PER_STEP: Duration = Duration::from_millis(500);
const MEASURE: &str = "`main` D69, 3.7.12.12: shown 28 to 147 ms after the request, confirmed 0.38 to 2.9 s after, a \
                       step at most 186 ms running and 491 ms walking";

/// A walk on `map` to the nearest of `goals`, going round `avoid` (a map's action cells, `main` D488).
pub(crate) struct Walk {
    map: i64,
    ground: Arc<Ground>,
    goals: Vec<u16>,
    avoid: Vec<u16>,
    legs: VecDeque<CellPath>,
    /// Whether standing on a goal still steps aside and back: a map action is taken by walking onto its cell.
    off_and_on: bool,
    /// The leg sent last, and the rank of the view's last latch when it was sent.
    going: Option<(CellPath, u64)>,
}

impl Walk {
    pub(crate) fn new(map: i64, ground: Arc<Ground>, goals: Vec<u16>, avoid: Vec<u16>) -> Self {
        Self {
            map,
            ground,
            goals,
            avoid,
            legs: VecDeque::new(),
            off_and_on: false,
            going: None,
        }
    }

    /// A walk onto `cell`, which steps off it and back when the character stands on it already: a map action's cell
    /// moves the character only when walked onto (`main` D73).
    pub(crate) fn onto(map: i64, ground: Arc<Ground>, cell: u16, avoid: Vec<u16>) -> Self {
        Self {
            off_and_on: true,
            ..Self::new(map, ground, vec![cell], avoid)
        }
    }

    /// Sends the next leg on `view`, if one is left.
    fn next(&mut self, view: &View) -> Option<Request> {
        let leg = self.legs.pop_front()?;
        let request = Request::MapMovementRequest(MapMovementRequest {
            key_movements: leg.turns().into_iter().map(Turn::key).collect(),
            map_id: self.map,
            flag_3: false,
        });
        self.going = Some((leg, last_rank(view)));
        Some(request)
    }
}

/// Whether the server holds the character's last walk (`main` D85, D89, D464): a walk shown that the client never
/// confirmed, or a refusal, which out of fights says the server may hold a walk (D464: a refusal that set the cell but
/// not the hold left a follower asking one map change 213 times in 30 minutes). A walk the server shows and answers,
/// or the character placed on a map, lets it go. Read on a calm view, past the walk's window.
pub(crate) fn held(view: &View) -> bool {
    let moves = view.moves;
    let refused = moves.refused.map(|refusal| refusal.heard);
    let shown = moves.shown.map(|shown| shown.heard);
    let since = |heard: Option<crate::game::Heard>| {
        heard.is_some_and(|heard| heard.after(moves.confirmed) && heard.after(view.arrival.placed))
    };
    let refusal_last = since(refused) && refused.is_some_and(|refused| refused.after(shown));
    let unconfirmed =
        since(shown) && shown.is_some_and(|shown| shown.after(refused) && shown.after(moves.confirm_asked));
    refusal_last || unconfirmed
}

/// A cell of the view as the paths number it.
fn cell(cell: Option<i32>) -> Option<u16> {
    cell.and_then(|cell| u16::try_from(cell).ok())
}

impl Act for Walk {
    type Refusal = WalkRefused;

    fn name(&self) -> &'static str {
        "walk"
    }

    fn awaits(&self) -> &'static str {
        "the walk's arrival"
    }

    fn deadline(&self) -> Deadline {
        let steps = self.going.as_ref().map_or(0, |(leg, _)| leg.cells().len() - 1);
        Deadline {
            longest: TO_BE_SHOWN + TO_ARRIVE + PER_STEP.saturating_mul(u32::try_from(steps).unwrap_or(u32::MAX)),
            measure: MEASURE,
        }
    }

    fn start(&mut self, view: &View, _: Instant) -> Result<Option<Request>, WalkRefused> {
        if view.context == Some(Context::Fight) {
            return Err(WalkRefused::InFight);
        }
        if view.map_id != Some(self.map) {
            return Err(WalkRefused::OtherMap { on: view.map_id });
        }
        let from = cell(view.cell).ok_or(WalkRefused::CellUnknown)?;
        let legs = if self.goals.contains(&from) {
            if !held(view) && !self.off_and_on {
                return Ok(None);
            }
            // The server holds a walk: a step aside and back lets it go (`main` D89), the step not onto the cell the last
            // walk ended on, whose one-step walk the client does not follow, unless no other neighbour is left (D464).
            let last_end = cell(view.moves.shown.map(|shown| shown.to));
            let mut round: Vec<u16> = self.avoid.clone();
            round.extend(last_end.filter(|end| *end != from));
            aside(&self.ground, from, from, &round)
                .or_else(|| aside(&self.ground, from, from, &self.avoid))
                .ok_or(WalkRefused::NoWay(PathError::NoWay { from }))?
        } else {
            let last_end = cell(view.moves.shown.map(|shown| shown.to));
            walks(&self.ground, from, &self.goals, &self.avoid, last_end).map_err(WalkRefused::NoWay)?
        };
        self.legs = legs.into();
        Ok(self.next(view))
    }

    fn poll(&mut self, view: &View, _: Instant) -> Poll<WalkRefused> {
        let Some((leg, sent)) = &self.going else {
            return Poll::Ended(Outcome::Done);
        };
        let since = |n: u64| n > *sent;
        if view.context == Some(Context::Fight) {
            return Poll::Ended(Outcome::Interrupted(Interruption::Fight));
        }
        let moves = view.moves;
        if moves.client_moved.is_some_and(|moved| since(moved.n)) {
            return Poll::Ended(Outcome::Interrupted(Interruption::Player));
        }
        if let Some(named) = view
            .arrival
            .named
            .filter(|named| since(named.heard.n) && named.map != self.map)
        {
            return Poll::Ended(Outcome::Refused(WalkRefused::MapChanged { to: named.map }));
        }
        let shown = moves.shown.filter(|shown| since(shown.heard.n));
        if let Some(refusal) = moves.refused.filter(|refusal| since(refusal.heard.n)) {
            return Poll::Ended(Outcome::Refused(WalkRefused::Refused {
                at: refusal.cell,
                shown: shown.is_some(),
            }));
        }
        let Some(shown) = shown else {
            return Poll::Pending;
        };
        if !moves
            .confirmed
            .is_some_and(|confirmed| confirmed.after(Some(shown.heard)))
        {
            return Poll::Pending;
        }
        if cell(view.cell) != Some(leg.end()) {
            return Poll::Ended(Outcome::Refused(WalkRefused::Elsewhere { at: view.cell }));
        }
        match self.next(view) {
            Some(request) => Poll::Send(request),
            None => Poll::Ended(Outcome::Done),
        }
    }
}

#[cfg(test)]
mod tests;
