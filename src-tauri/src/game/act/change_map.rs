//! The map change (step 4, ADR 0021): by a scroll, walking to a cell of the map's edge then asking for the
//! neighbour, or by a map action, walking onto its cell (inferred, `main` D73, measured on 3.7.12.12 and checked on the
//! owner's captures). The server names the new map 27 to 36 ms after the request, then the client asks what is on it,
//! 0.6 to 1.3 s after, and the character is placed; a change the server refuses gets no answer at all. A walk to the
//! edge may cross a map action's cell and change maps by itself: the new map is expected from the walk too.

use std::fmt;
use std::sync::Arc;
use std::time::{Duration, Instant};

use super::reflexes::last_rank;
use super::walk::{Walk, WalkRefused};
use super::{Act, Deadline, Interruption, Outcome, Poll};
use crate::game::path::ground::Ground;
use crate::game::{Context, View};
use crate::protocol::Request;
use crate::protocol::game::MapChangeRequest;

/// Why a map change did not arrive, typed (ADR 0021).
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum ChangeMapRefused {
    /// The character is in a fight.
    InFight,
    /// The character is on another map than the change's, or none is known.
    OtherMap { on: Option<i64> },
    /// The map has no cell the scroll leaves from in the character's zone.
    NoExit,
    /// The transition names a map the request cannot carry, its id beyond 32 bits.
    NoSuchMap { map: i64 },
    /// The walk to the edge or onto the map action's cell did not arrive.
    Walk(WalkRefused),
    /// The walk onto a map action's cell arrived and no map was named: the character stayed.
    Stayed,
    /// The character was placed on another map than the one expected: a scroll with an action, or the server's
    /// choice, which a journey reads to leave that way out (`main` D74).
    Elsewhere { map: Option<i64> },
}

impl fmt::Display for ChangeMapRefused {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InFight => f.write_str("the character is in a fight"),
            Self::OtherMap { on: Some(map) } => write!(f, "the character is on map {map}"),
            Self::OtherMap { on: None } => f.write_str("the character's map is not known"),
            Self::NoExit => f.write_str("no cell of the map's edge leaves it that way"),
            Self::NoSuchMap { map } => write!(f, "map {map} cannot be asked for"),
            Self::Walk(refused) => write!(f, "{refused}"),
            Self::Stayed => f.write_str("the map action moved nothing"),
            Self::Elsewhere { map: Some(map) } => write!(f, "the character arrived on map {map}"),
            Self::Elsewhere { map: None } => f.write_str("the character arrived on no map known"),
        }
    }
}

/// The deadlines of a map change past its walk (ADR 0028, the game's own table, `main` D73): the new map named within
/// 3 s of the request (27 to 36 ms measured, 51,707 of 51,750 on 3.7.14.18), then the character placed within 10 s of
/// it (the client asks 0.6 to 1.3 s after, the server answers 29 to 101 ms later). Both count from the last request,
/// as every deadline does.
const TO_BE_NAMED: Duration = Duration::from_secs(3);
const TO_BE_PLACED: Duration = Duration::from_secs(10);
const MEASURE: &str = "`main` D73, 3.7.12.12: named 27 to 36 ms after the request, the client asking 0.6 to 1.3 s \
                       after, the server answering 29 to 101 ms later";

/// How the map is left.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Way {
    /// A scroll asking for `asks`, the neighbour the transition names, as the request carries it.
    Scroll { asks: i32 },
    /// A map action, taken by walking onto its cell.
    Action,
}

/// Where a change stands.
enum Phase {
    /// Walking to the edge, or onto the map action's cell.
    Walking(Walk),
    /// The map change asked, and the rank of the view's last latch then.
    Asked(u64),
    /// A new map named at this rank and this time: waiting for the character to be placed.
    Arriving(u64, Instant),
}

/// A change from `map` to `expected`.
pub(crate) struct ChangeMap {
    map: i64,
    expected: i64,
    way: Way,
    phase: Phase,
    /// A scroll given no exit.
    no_exit: bool,
    /// A scroll asking for a map no request can carry.
    no_such_map: Option<i64>,
    /// When it last gave a request, from which `Running` counts its deadline.
    sent_at: Option<Instant>,
}

impl ChangeMap {
    /// A scroll from `map`: a walk to the nearest of `exits` (`game::path::exits`), going round `avoid` (the map's action
    /// cells), then a request for `asks`, the transition's map; the graph expects the character on `expected`.
    pub(crate) fn scroll(
        map: i64,
        ground: Arc<Ground>,
        exits: Vec<u16>,
        avoid: Vec<u16>,
        asks: i64,
        expected: i64,
    ) -> Self {
        let carried = i32::try_from(asks).ok();
        Self {
            map,
            expected,
            way: Way::Scroll {
                asks: carried.unwrap_or_default(),
            },
            no_exit: exits.is_empty(),
            no_such_map: carried.is_none().then_some(asks),
            sent_at: None,
            phase: Phase::Walking(Walk::new(map, ground, exits, avoid)),
        }
    }

    /// A map action from `map`: a walk onto `cell`, stepping off it first when the character stands on it, going round
    /// `avoid` (the map's other action cells); the graph expects the character on `expected`.
    pub(crate) fn action(map: i64, ground: Arc<Ground>, cell: u16, avoid: Vec<u16>, expected: i64) -> Self {
        let avoid = avoid.into_iter().filter(|other| *other != cell).collect();
        Self {
            map,
            expected,
            way: Way::Action,
            no_exit: false,
            no_such_map: None,
            sent_at: None,
            phase: Phase::Walking(Walk::onto(map, ground, cell, avoid)),
        }
    }

    /// The request for the neighbour, its rank noted.
    fn ask(&mut self, asks: i32, view: &View, now: Instant) -> Poll<ChangeMapRefused> {
        self.phase = Phase::Asked(last_rank(view));
        self.sent_at = Some(now);
        Poll::Send(Request::MapChangeRequest(MapChangeRequest {
            flag_1: false,
            map_id: asks,
        }))
    }

    /// The new map named: waiting for the character to be placed, which the same view may already say (the gate held
    /// the act while the client asked and drew it).
    fn arriving(&mut self, view: &View) -> Poll<ChangeMapRefused> {
        let Some(named) = view.arrival.named else {
            return Poll::Pending;
        };
        self.phase = Phase::Arriving(named.heard.n, named.heard.at);
        self.placed(view, named.heard.n)
    }

    /// Where it stands once the map named at `rank`: done or elsewhere once placed after it.
    fn placed(&self, view: &View, rank: u64) -> Poll<ChangeMapRefused> {
        if view.arrival.placed.is_none_or(|placed| placed.n <= rank) {
            return Poll::Pending;
        }
        if view.map_id == Some(self.expected) {
            Poll::Ended(Outcome::Done)
        } else {
            Poll::Ended(Outcome::Refused(ChangeMapRefused::Elsewhere { map: view.map_id }))
        }
    }
}

impl Act for ChangeMap {
    type Refusal = ChangeMapRefused;

    fn name(&self) -> &'static str {
        "change_map"
    }

    fn awaits(&self) -> &'static str {
        match self.phase {
            Phase::Walking(_) => "the walk to the way out",
            Phase::Asked(_) => "the new map",
            Phase::Arriving(..) => "the character placed on the new map",
        }
    }

    fn deadline(&self) -> Deadline {
        match &self.phase {
            Phase::Walking(walk) => walk.deadline(),
            Phase::Asked(_) => Deadline {
                longest: TO_BE_NAMED,
                measure: MEASURE,
            },
            // From the map named, which may come long after the request: a map action at the end of a long walk.
            Phase::Arriving(_, named_at) => Deadline {
                longest: TO_BE_PLACED
                    + self
                        .sent_at
                        .map_or(Duration::ZERO, |sent| named_at.saturating_duration_since(sent)),
                measure: MEASURE,
            },
        }
    }

    fn start(&mut self, view: &View, now: Instant) -> Result<Option<Request>, ChangeMapRefused> {
        if view.context == Some(Context::Fight) {
            return Err(ChangeMapRefused::InFight);
        }
        if view.map_id != Some(self.map) {
            return Err(ChangeMapRefused::OtherMap { on: view.map_id });
        }
        if self.no_exit {
            return Err(ChangeMapRefused::NoExit);
        }
        if let Some(map) = self.no_such_map {
            return Err(ChangeMapRefused::NoSuchMap { map });
        }
        let Phase::Walking(walk) = &mut self.phase else {
            return Ok(None);
        };
        match walk.start(view, now) {
            Ok(Some(request)) => {
                self.sent_at = Some(now);
                Ok(Some(request))
            }
            Ok(None) => match self.way {
                // On a cell of the edge already: the request at once.
                Way::Scroll { asks } => match self.ask(asks, view, now) {
                    Poll::Send(request) => Ok(Some(request)),
                    Poll::Pending | Poll::Ended(_) => Ok(None),
                },
                Way::Action => Err(ChangeMapRefused::Stayed),
            },
            Err(refused) => Err(ChangeMapRefused::Walk(refused)),
        }
    }

    fn poll(&mut self, view: &View, now: Instant) -> Poll<ChangeMapRefused> {
        if view.context == Some(Context::Fight) {
            return Poll::Ended(Outcome::Interrupted(Interruption::Fight));
        }
        match &mut self.phase {
            Phase::Walking(walk) => match walk.poll(view, now) {
                Poll::Pending => Poll::Pending,
                Poll::Send(request) => {
                    self.sent_at = Some(now);
                    Poll::Send(request)
                }
                Poll::Ended(Outcome::Done) => match self.way {
                    Way::Scroll { asks } => self.ask(asks, view, now),
                    Way::Action => Poll::Ended(Outcome::Refused(ChangeMapRefused::Stayed)),
                },
                // A map action's cell crossed or walked onto: the new map is named.
                Poll::Ended(Outcome::Refused(WalkRefused::MapChanged { .. })) => self.arriving(view),
                Poll::Ended(Outcome::Refused(refused)) => {
                    Poll::Ended(Outcome::Refused(ChangeMapRefused::Walk(refused)))
                }
                Poll::Ended(Outcome::NoAnswer { awaited, waited }) => {
                    Poll::Ended(Outcome::NoAnswer { awaited, waited })
                }
                Poll::Ended(Outcome::Interrupted(why)) => Poll::Ended(Outcome::Interrupted(why)),
            },
            Phase::Asked(rank) => {
                let since = *rank;
                if view.moves.client_moved.is_some_and(|moved| moved.n > since) {
                    return Poll::Ended(Outcome::Interrupted(Interruption::Player));
                }
                if let Some(refusal) = view.moves.refused.filter(|refusal| refusal.heard.n > since) {
                    // Measured once after a walk the client never confirmed (D73): the walk's refusal.
                    return Poll::Ended(Outcome::Refused(ChangeMapRefused::Walk(WalkRefused::Refused {
                        at: refusal.cell,
                        shown: false,
                    })));
                }
                // The map it leaves named again is no arrival.
                if view
                    .arrival
                    .named
                    .is_some_and(|named| named.heard.n > since && named.map != self.map)
                {
                    return self.arriving(view);
                }
                Poll::Pending
            }
            Phase::Arriving(rank, _) => {
                let since = *rank;
                if view.moves.client_moved.is_some_and(|moved| moved.n > since) {
                    return Poll::Ended(Outcome::Interrupted(Interruption::Player));
                }
                self.placed(view, since)
            }
        }
    }
}

#[cfg(test)]
mod tests;
