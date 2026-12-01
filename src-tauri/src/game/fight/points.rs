//! A fighter's life, AP and MP, from its characteristics (as it is shown, then those a refresh changes) and the
//! fight's damage and heals (`docs/fight.md`). The ids are the character's own (`game::life`, verified out of fights):
//! 0 and 11 the max life, 97 the life lost, 1 the AP, 23 the MP, whose number 6 is minus the points spent in the turn
//! (verified, the owner's 3,302 fights of 3.7.14.18: number 7 holds the same points spent). A refresh comes before the
//! actions it counts: the life it says lost already holds the damage the next actions say (verified, the same
//! fights), so that damage is not counted twice.

use super::super::life::value;
use crate::fight::Points;
use crate::protocol::game::Characteristic;

/// The characteristics read of a fighter, each as the server last sent it, and what the fight's actions changed
/// since.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub(super) struct Raw {
    life: Option<i64>,
    vitality: i64,
    lost: i64,
    /// The max life the fight's damage took off for the rest of the fight.
    eroded: i64,
    /// The change of life the last refresh counted that the actions have not said yet: negative for damage.
    counted: i64,
    action_points: Option<i64>,
    movement_points: Option<i64>,
}

impl Raw {
    /// A fighter's characteristics, all of them, as it is shown.
    pub(super) fn read_all(characteristics: &[Characteristic]) -> Self {
        let mut raw = Self::default();
        raw.read(characteristics);
        raw.counted = 0;
        raw
    }

    /// Reads `characteristics`: those it holds replace what was read of them.
    pub(super) fn read(&mut self, characteristics: &[Characteristic]) {
        for characteristic in characteristics {
            let Some(kind) = &characteristic.kind else { continue };
            match characteristic.id {
                0 => self.life = Some(value(kind)),
                11 => self.vitality = value(kind),
                97 => {
                    let lost = value(kind);
                    self.counted = lost.saturating_sub(self.lost);
                    self.lost = lost;
                }
                1 => self.action_points = Some(value(kind)),
                23 => self.movement_points = Some(value(kind)),
                _ => {}
            }
        }
    }

    /// `loss` life lost, `permanent` of it off the max life too.
    pub(super) fn damaged(&mut self, loss: i32, permanent: i32) {
        let permanent = i64::from(permanent.max(0));
        self.eroded = self.eroded.saturating_add(permanent);
        self.changed(permanent.saturating_sub(i64::from(loss.max(0))));
    }

    /// `amount` life healed, never above the max.
    pub(super) fn healed(&mut self, amount: i32) {
        self.changed(i64::from(amount.max(0)));
        self.lost = self.lost.min(0);
    }

    /// The life lost changed by `change`, less what the last refresh already counted of the same sign.
    fn changed(&mut self, change: i64) {
        let already = if change < 0 {
            change.max(self.counted.min(0))
        } else {
            change.min(self.counted.max(0))
        };
        self.counted = self.counted.saturating_sub(already);
        self.lost = self.lost.saturating_add(change.saturating_sub(already));
    }

    /// The fighter's points, once its life was read.
    pub(super) fn points(&self) -> Option<Points> {
        let max_life = self.life?.saturating_add(self.vitality).saturating_sub(self.eroded);
        Some(Points {
            life: max_life.saturating_add(self.lost).max(0),
            max_life,
            action_points: self.action_points.unwrap_or_default(),
            movement_points: self.movement_points.unwrap_or_default(),
        })
    }
}
