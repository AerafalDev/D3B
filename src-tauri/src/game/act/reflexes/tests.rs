use std::time::{Duration, Instant};

use super::*;
use crate::game::{Named, Refusal, Shown};

/// What a test hears: each latch with its rank, at `start` plus its milliseconds.
struct Clock {
    start: Instant,
    n: u64,
}

impl Clock {
    fn new() -> Self {
        Self {
            start: Instant::now(),
            n: 0,
        }
    }

    fn at(&mut self, ms: u64) -> Heard {
        self.n += 1;
        Heard {
            n: self.n,
            at: self.start + Duration::from_millis(ms),
        }
    }

    fn now(&self, ms: u64) -> Instant {
        self.start + Duration::from_millis(ms)
    }
}

/// A walk of `steps` steps shown, each taking 400 ms.
fn shown(heard: Heard, steps: usize) -> Shown {
    Shown {
        heard,
        from: 300,
        to: 301,
        steps,
        map: Some(1),
        walked: Duration::from_millis(400) * u32::try_from(steps).unwrap_or(u32::MAX),
    }
}

fn busy_with(view: &View, now: Instant) -> Option<&'static str> {
    calm(view, now).err().map(|busy| busy.reflex)
}

const CONFIRM: &str = "the client's walk confirmation";
const INFORMATION: &str = "the client's map information request";
const DRAWING: &str = "the client drawing the map";

#[test]
fn a_view_with_nothing_heard_is_calm() {
    assert_eq!(calm(&View::default(), Instant::now()), Ok(()));
}

#[test]
fn a_walk_shown_is_busy_until_the_client_confirms_it() {
    let mut clock = Clock::new();
    let mut view = View::default();
    view.moves.shown = Some(shown(clock.at(0), 2));
    assert_eq!(busy_with(&view, clock.now(500)), Some(CONFIRM));
    view.moves.confirm_asked = Some(clock.at(700));
    assert_eq!(calm(&view, clock.now(700)), Ok(()));
}

#[test]
fn a_confirmation_before_the_walk_does_not_answer_it() {
    let mut clock = Clock::new();
    let mut view = View::default();
    view.moves.confirm_asked = Some(clock.at(0));
    view.moves.shown = Some(shown(clock.at(100), 2));
    assert_eq!(busy_with(&view, clock.now(200)), Some(CONFIRM));
}

#[test]
fn a_walks_window_grows_with_its_steps_and_ends() {
    let mut clock = Clock::new();
    let mut view = View::default();
    view.moves.shown = Some(shown(clock.at(0), 4));
    // Four steps of 400 ms: one and a half times 1.6 s, and a second.
    assert_eq!(
        calm(&view, clock.now(3_399)),
        Err(Busy {
            reflex: CONFIRM,
            until: clock.now(3_400)
        })
    );
    assert_eq!(
        calm(&view, clock.now(3_400)),
        Ok(()),
        "the client never confirmed: the window ends"
    );
}

#[test]
fn a_walk_refused_or_a_map_named_after_it_needs_no_confirmation() {
    let mut clock = Clock::new();
    let mut view = View::default();
    view.moves.shown = Some(shown(clock.at(0), 2));
    view.moves.refused = Some(Refusal {
        heard: clock.at(30),
        cell: Some(300),
    });
    assert_eq!(calm(&view, clock.now(40)), Ok(()));

    let mut view = View::default();
    view.moves.shown = Some(shown(clock.at(1_000), 2));
    view.arrival.named = Some(Named {
        heard: clock.at(1_400),
        map: 2,
    });
    view.arrival.asked = Some(clock.at(1_401));
    view.arrival.placed = Some(clock.at(1_402));
    // The walk's reflex is cancelled by the map; only the drawing's quiet is left.
    assert_eq!(busy_with(&view, clock.now(1_500)), Some(DRAWING));
}

#[test]
fn a_map_named_is_busy_until_the_client_asks_what_is_on_it() {
    let mut clock = Clock::new();
    let mut view = View::default();
    view.arrival.named = Some(Named {
        heard: clock.at(0),
        map: 2,
    });
    assert_eq!(busy_with(&view, clock.now(600)), Some(INFORMATION));
    assert_eq!(calm(&view, clock.now(1_300)), Ok(()), "never asked: the window ends");
    view.arrival.asked = Some(clock.at(700));
    assert_eq!(calm(&view, clock.now(700)), Ok(()));
}

#[test]
fn the_client_draws_a_map_for_half_a_second_after_its_information() {
    let mut clock = Clock::new();
    let mut view = View::default();
    view.arrival.placed = Some(clock.at(0));
    assert_eq!(busy_with(&view, clock.now(499)), Some(DRAWING));
    assert_eq!(calm(&view, clock.now(500)), Ok(()));
}

#[test]
fn every_reflex_cites_its_measure_and_ends() {
    for reflex in REFLEXES {
        assert!(
            reflex.measure.contains("`main` D") || reflex.measure.contains("captures"),
            "{}",
            reflex.name
        );
        if let Window::Fixed(window) = reflex.window {
            assert!(!window.is_zero() && window <= Duration::from_secs(5), "{}", reflex.name);
        }
    }
}

#[test]
fn in_a_fight_the_maps_reflexes_no_longer_hold() {
    let mut clock = Clock::new();
    let mut view = View::default();
    view.moves.shown = Some(shown(clock.at(0), 30));
    assert_eq!(busy_with(&view, clock.now(100)), Some(CONFIRM));
    view.context = Some(crate::game::Context::Fight);
    assert_eq!(calm(&view, clock.now(100)), Ok(()));
}

#[test]
fn the_last_rank_is_the_highest_latch_heard() {
    let mut clock = Clock::new();
    let mut view = View::default();
    assert_eq!(last_rank(&view), 0);
    view.arrival.placed = Some(clock.at(0));
    view.moves.client_moved = Some(clock.at(10));
    assert_eq!(last_rank(&view), 2);
}
