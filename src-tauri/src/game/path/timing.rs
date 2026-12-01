//! How long a walk takes the character, from its cells: the official client's step durations, walked under three steps
//! and run from three (`main` D69), and the margin a wait on its arrival allows (the owner, 2026-12-01).
//!
//! The durations are the official 3.7 client's `EntitySpeed` presets, as a Dofus 3 project of the owner's quotes them
//! (inferred; walking 480 ms along a diagonal, 510 east or west, 425 north or south; running 136, 204, 120); running
//! agrees within 3 % with `main`'s measure on 3.7.13.17 (141, 209, 126 ms). Checked on the owner's captures of
//! 3.7.14.18 (verified, 2026-12-01): over 274,154 walks of the character, the delay from the walk shown to the client's
//! confirmation was at most 1.18 times the prediction at the 99th centile, and runs were mostly quicker (a median of
//! 0.87 to 0.89: mounted, likely).

use std::time::Duration;

use super::grid;

/// A step's duration in ms: along a diagonal, east or west, north or south.
const WALKING: [u64; 3] = [480, 510, 425];
const RUNNING: [u64; 3] = [136, 204, 120];

/// The fewest steps the character runs (`main` D69: every path of three steps or more runs, a single step is walked).
const RUNS_FROM: usize = 3;

/// The margin on the prediction a wait on the walk's arrival allows: one and a half times it (the captures' 99th
/// centile is 1.18), and a second more for the server's answer and the client's confirmation.
const SCALE_PERCENT: u32 = 150;
const SLACK: Duration = Duration::from_secs(1);

/// How long the character takes to walk `cells`, at most as the presets say; steps between cells that are no
/// neighbours count nothing.
pub(crate) fn duration(cells: &[u16]) -> Duration {
    let steps = cells.len().saturating_sub(1);
    let speeds = if steps >= RUNS_FROM { RUNNING } else { WALKING };
    let ms: u64 = cells
        .windows(2)
        .filter_map(|pair| grid::direction(pair[0], pair[1]))
        .map(|direction| match direction {
            0 | 4 => speeds[1],
            2 | 6 => speeds[2],
            _ => speeds[0],
        })
        .sum();
    Duration::from_millis(ms)
}

/// The longest a walk taking `walked` is waited on: one and a half times it, and a second.
pub(crate) fn wait_for(walked: Duration) -> Duration {
    walked * SCALE_PERCENT / 100 + SLACK
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn under_three_steps_the_character_walks() {
        // 300 east to 301, then north to 273: walked.
        assert_eq!(duration(&[300, 301]), Duration::from_millis(510));
        assert_eq!(duration(&[300, 301, 273]), Duration::from_millis(510 + 425));
    }

    #[test]
    fn from_three_steps_it_runs() {
        // 300 east three times: run.
        assert_eq!(duration(&[300, 301, 302, 303]), Duration::from_millis(3 * 204));
        // 300 (odd row) south-east to 315, then south-west to 328, then south to 356.
        assert_eq!(duration(&[300, 315, 328, 356]), Duration::from_millis(136 + 136 + 120));
    }

    #[test]
    fn a_walk_of_no_step_or_cells_no_neighbours_take_nothing() {
        assert_eq!(duration(&[300]), Duration::ZERO);
        assert_eq!(duration(&[]), Duration::ZERO);
        assert_eq!(duration(&[0, 559]), Duration::ZERO);
    }

    #[test]
    fn a_wait_allows_half_as_long_again_and_a_second() {
        assert_eq!(wait_for(Duration::from_millis(1_000)), Duration::from_millis(2_500));
        assert_eq!(wait_for(Duration::ZERO), Duration::from_secs(1));
    }
}
