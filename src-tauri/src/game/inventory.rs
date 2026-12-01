//! The character's inventory (`docs/game.md`, "Inventory"; step 4's F4): its stacks by uid, each an item, a quantity
//! and a position, the whole list sent on entering the game, then each change (inferred from the C# version's
//! `inventory.proto` and D221, verified on the owner's captures of 3.7.14.18: every change names a stack the list
//! holds, `game::replay`).

use std::collections::BTreeMap;

use crate::protocol::game::{InventoryObject, ObjectQuantity};

/// Where a stack not worn lies (verified: 39,740 of the 44,595 stacks of the 363 inventories captured; the worn ones lie
/// at other positions, one of each, `main` D221).
#[cfg_attr(
    not(test),
    expect(dead_code, reason = "the bot's bank leaves what is worn (B11) from step 4's R9")
)]
pub(crate) const NOT_WORN: i32 = 63;

/// A stack of objects the character carries.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Stack {
    /// The item's id in the game data's items.
    pub item: i32,
    pub quantity: i32,
    /// Its position: [`NOT_WORN`], or where it is worn.
    pub position: i32,
}

impl Stack {
    #[cfg_attr(
        not(test),
        expect(dead_code, reason = "the bot's bank leaves what is worn (B11) from step 4's R9")
    )]
    pub(crate) fn worn(self) -> bool {
        self.position != NOT_WORN
    }
}

/// A storage open, the bank's or the guild chest's (`docs/game.md`, "Storages"): its stacks, as the inventory's, its
/// kamas, 0 for the guild's chest, which sets none (inferred, the C# version's `exchanges.proto`, `main` D580), and the
/// kind of the exchange it opened with, which tells them apart: 15 the bank's, 21 the guild chest's.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(crate) struct Storage {
    pub stacks: Inventory,
    pub kamas: i64,
    pub kind: Option<i32>,
}

/// The character's stacks by uid, the requests' own ids.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(crate) struct Inventory {
    pub stacks: BTreeMap<i32, Stack>,
}

impl Inventory {
    /// The inventory of the list `objects`, as entering the game sends it.
    pub(super) fn of(objects: &[InventoryObject]) -> Self {
        let mut inventory = Self::default();
        inventory.add(objects);
        inventory
    }

    /// Adds `objects`, new stacks: a uid already held is replaced.
    pub(super) fn add(&mut self, objects: &[InventoryObject]) {
        for object in objects {
            let Some(item) = &object.item else { continue };
            self.stacks.insert(
                item.uid,
                Stack {
                    item: item.item_id,
                    quantity: item.quantity,
                    position: object.position,
                },
            );
        }
    }

    /// A stack's new quantity; one not held is left out, as the server's state for a stack the list lacked.
    pub(super) fn quantity(&mut self, quantity: ObjectQuantity) {
        if let Some(stack) = self.stacks.get_mut(&quantity.uid) {
            stack.quantity = quantity.quantity;
        }
    }

    /// Stacks gone.
    pub(super) fn remove(&mut self, uids: &[i32]) {
        for uid in uids {
            self.stacks.remove(uid);
        }
    }

    /// A stack moved to `position`, worn or taken off.
    pub(super) fn moved(&mut self, uid: i32, position: i32) {
        if let Some(stack) = self.stacks.get_mut(&uid) {
            stack.position = position;
        }
    }

    /// How many objects of `item` it holds, worn or not.
    #[cfg_attr(
        not(test),
        expect(dead_code, reason = "the bot's conditions count items from step 4's R6")
    )]
    pub(crate) fn count(&self, item: i32) -> i64 {
        self.stacks
            .values()
            .filter(|stack| stack.item == item)
            .map(|stack| i64::from(stack.quantity))
            .sum()
    }
}

#[cfg(test)]
mod tests;
