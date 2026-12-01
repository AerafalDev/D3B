//! A fighter's life, AP and MP (`docs/fight.md`), by the rule the C# version measured on its captures (inferred,
//! `main:src/D3B.Bot/Fights/FightEvents.cs`, its `client.md`): the life is characteristics 0 plus 11 plus 97, read as
//! the fighter is shown; the server then says each loss and heal apart and the life no more, so a refresh's life is
//! left out; the AP and MP left are characteristics 1 and 23 as each refresh says them, their number 6 minus the points
//! spent, and the actions' spending is left out so that it is never counted twice. A loss's permanent part lowers
//! the max life for the rest of the fight. The ids are the character's own (`game::life`, verified out of fights).

use super::super::life::value;
use crate::fight::Points;
use crate::protocol::game::Characteristic;

/// What was read of a fighter's life and points.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub(super) struct Raw {
    life: Option<(i64, i64)>,
    action_points: Option<i64>,
    movement_points: Option<i64>,
}

impl Raw {
    /// A fighter's characteristics, all of them, as it is shown: its life with its points.
    pub(super) fn shown(characteristics: &[Characteristic]) -> Self {
        let mut raw = Self::default();
        let found = |id: i32| {
            (characteristics.iter())
                .filter(|characteristic| characteristic.id == id)
                .find_map(|characteristic| characteristic.kind.as_ref().map(value))
        };
        if let Some(most) = found(0) {
            let max = most.saturating_add(found(11).unwrap_or_default());
            raw.life = Some((max.saturating_add(found(97).unwrap_or_default()).max(0), max));
        }
        raw.refreshed(characteristics);
        raw
    }

    /// A refresh: its AP and MP replace those read, its life is left out.
    pub(super) fn refreshed(&mut self, characteristics: &[Characteristic]) {
        for characteristic in characteristics {
            let Some(kind) = &characteristic.kind else { continue };
            match characteristic.id {
                1 => self.action_points = Some(value(kind)),
                23 => self.movement_points = Some(value(kind)),
                _ => {}
            }
        }
    }

    /// `loss` life lost, `permanent` of it off the max life too.
    pub(super) fn damaged(&mut self, loss: i32, permanent: i32) {
        if let Some((life, max)) = &mut self.life {
            *life = life.saturating_sub(i64::from(loss.max(0))).max(0);
            *max = max.saturating_sub(i64::from(permanent.max(0))).max(0);
        }
    }

    /// `amount` life healed, never above the max.
    pub(super) fn healed(&mut self, amount: i32) {
        if let Some((life, max)) = &mut self.life {
            *life = life.saturating_add(i64::from(amount.max(0))).min(*max);
        }
    }

    /// Shown again (a synchronization): its points as it says them, its life as read so far, which the fight's
    /// actions keep and the characteristics no longer say once the fight started.
    pub(super) fn shown_again(&mut self, characteristics: &[Characteristic]) {
        let shown = Self::shown(characteristics);
        *self = Self {
            life: self.life.or(shown.life),
            ..shown
        };
    }

    /// The fighter's points, once its life was read.
    pub(super) fn points(&self) -> Option<Points> {
        let (life, max_life) = self.life?;
        Some(Points {
            life,
            max_life,
            action_points: self.action_points,
            movement_points: self.movement_points,
        })
    }
}
