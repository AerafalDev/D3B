//! The one inventory policy (B11, the owner, 2026-11-30): what each item the character carries becomes when it banks,
//! and later when it fills a chest, gives in an exchange or a transfer. The C# version decided it in each activity and
//! each feature, and banked gear four times over (its D452, D457, D568, D592); here it is decided once.
//!
//! Worn items and every piece of equipment stay in the bags, whatever the blueprint keeps, as no setting guards
//! safety; items the bank refuses and items the data does not know are never sent, since a bank silent on them read as
//! a refusal made the C# harvest fail (its D568). A deposit is judged by the pods after it, never by the bank's
//! answers, and a character that would still be over its threshold after depositing all it may says so before it
//! walks to the bank.
#![cfg_attr(
    not(test),
    expect(
        dead_code,
        reason = "Deposit all but reads the inventory from step 4's R9, once the game reads it (F4)"
    )
)]

use std::collections::BTreeSet;

use serde_json::Value;

/// The inventory's tab an item type is shown in (`ItemTypeData`'s category, inferred from its types' names on
/// 3.7.13.17, `artifacts/studies/items.md`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Category {
    Equipment,
    Consumable,
    Resource,
    Quest,
    /// A tab the policy gives no rule of its own: deposited like a resource.
    Other,
}

impl Category {
    /// The category of the game's `id`: 0 equipment, 1 consumables, 2 resources, 3 quest items (inferred, as above).
    pub(crate) fn of(id: i32) -> Self {
        match id {
            0 => Self::Equipment,
            1 => Self::Consumable,
            2 => Self::Resource,
            3 => Self::Quest,
            _ => Self::Other,
        }
    }
}

/// What the game data says of an item, through `Knows`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct ItemFacts {
    pub(crate) category: Category,
    /// One unit's weight in pods; `None` while the data does not give it.
    pub(crate) weight: Option<u32>,
}

/// A stack the character carries, as the game reads its inventory.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Carried {
    /// The stack's uid in the inventory, which a storage request names.
    pub(crate) uid: i64,
    /// The game's item id.
    pub(crate) item: u64,
    pub(crate) quantity: u32,
    /// On the character, in an equipment slot.
    pub(crate) worn: bool,
    /// Bound to the character, which a bank of the account refuses.
    pub(crate) bound: bool,
}

/// Why an item stays in the bags.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Kept {
    Worn,
    /// A piece of equipment not worn: always kept (the owner, 2026-11-30, the C# version's D592).
    Equipment,
    /// One of the items the blueprint keeps (Deposit all but's `keep`).
    Listed,
}

/// Why the bank would refuse an item, so it is never sent.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Refused {
    Quest,
    Bound,
}

/// What an item becomes when the character banks.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Fate {
    Deposit,
    Keep(Kept),
    NeverStorable(Refused),
    /// The data does not know it: never sent, as a refusal unseen would be (the owner, 2026-11-30).
    Unknown,
}

/// The items a blueprint keeps, from Deposit all but's `keep`: `"none"`, `"all"` or a list of item ids.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Keep {
    All,
    These(BTreeSet<u64>),
}

impl Keep {
    /// The items `value` keeps; `None` for a value an Items pin cannot hold, which the blueprint's check refuses first.
    pub(crate) fn read(value: &Value) -> Option<Self> {
        match value {
            Value::String(word) if word == "all" => Some(Self::All),
            Value::String(word) if word == "none" => Some(Self::These(BTreeSet::new())),
            Value::Array(ids) => ids.iter().map(Value::as_u64).collect::<Option<_>>().map(Self::These),
            _ => None,
        }
    }

    fn holds(&self, item: u64) -> bool {
        match self {
            Self::All => true,
            Self::These(items) => items.contains(&item),
        }
    }
}

/// What `carried` becomes, its data's `facts`, the blueprint keeping `keep`. What is worn is read first, as the game
/// says it; then the data: an item it does not know is never sent, whatever `keep` says.
pub(crate) fn fate(carried: &Carried, facts: Option<ItemFacts>, keep: &Keep) -> Fate {
    if carried.worn {
        return Fate::Keep(Kept::Worn);
    }
    let Some(facts) = facts else {
        return Fate::Unknown;
    };
    if facts.category == Category::Equipment {
        Fate::Keep(Kept::Equipment)
    } else if facts.category == Category::Quest {
        Fate::NeverStorable(Refused::Quest)
    } else if carried.bound {
        Fate::NeverStorable(Refused::Bound)
    } else if keep.holds(carried.item) {
        Fate::Keep(Kept::Listed)
    } else {
        Fate::Deposit
    }
}

/// The stacks to deposit, in the inventory's order.
pub(crate) fn to_deposit<'a>(
    carried: &'a [Carried],
    facts: impl Fn(u64) -> Option<ItemFacts>,
    keep: &Keep,
) -> Vec<&'a Carried> {
    carried
        .iter()
        .filter(|stack| fate(stack, facts(stack.item), keep) == Fate::Deposit)
        .collect()
}

/// The weight the character would carry after depositing all `to_deposit` gives, from `weight` now; `None` when the
/// data does not give one of their weights, so nothing is claimed before the bank.
pub(crate) fn weight_after(
    weight: i32,
    deposited: &[&Carried],
    facts: impl Fn(u64) -> Option<ItemFacts>,
) -> Option<i64> {
    let mut left = i64::from(weight);
    for stack in deposited {
        let one = facts(stack.item)?.weight?;
        left -= i64::from(one) * i64::from(stack.quantity);
    }
    Some(left.max(0))
}

/// Whether a character carrying `weight` of `max_weight` would still be at or over its `threshold` % after depositing
/// `deposited`, so that it blocks before it walks to the bank (the owner, 2026-11-30); `None` while the data does not
/// give the weights, the walk then going ahead.
pub(crate) fn still_full(
    weight: i32,
    max_weight: i32,
    threshold: i64,
    deposited: &[&Carried],
    facts: impl Fn(u64) -> Option<ItemFacts>,
) -> Option<bool> {
    let after = weight_after(weight, deposited, facts)?;
    let max = i64::from(max_weight);
    Some(max > 0 && after * 100 >= threshold * max)
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    const RESOURCE: ItemFacts = ItemFacts {
        category: Category::Resource,
        weight: Some(5),
    };

    fn stack(uid: i64, item: u64) -> Carried {
        Carried {
            uid,
            item,
            quantity: 10,
            worn: false,
            bound: false,
        }
    }

    fn of(category: Category) -> ItemFacts {
        ItemFacts {
            category,
            weight: Some(1),
        }
    }

    fn none() -> Keep {
        Keep::These(BTreeSet::new())
    }

    #[test]
    fn reads_the_items_kept_and_refuses_what_an_items_pin_cannot_hold() {
        assert_eq!(Keep::read(&json!("all")), Some(Keep::All));
        assert_eq!(Keep::read(&json!("none")), Some(none()));
        assert_eq!(
            Keep::read(&json!([289, 400])),
            Some(Keep::These(BTreeSet::from([289, 400])))
        );
        assert_eq!(Keep::read(&json!("some")), None);
        assert_eq!(Keep::read(&json!([289, -1])), None);
    }

    #[test]
    fn reads_the_game_s_categories_and_an_unknown_one_as_other() {
        let read = [0, 1, 2, 3, 4, -1].map(Category::of);
        assert_eq!(
            read,
            [
                Category::Equipment,
                Category::Consumable,
                Category::Resource,
                Category::Quest,
                Category::Other,
                Category::Other
            ]
        );
    }

    #[test]
    fn each_category_unworn_and_unlisted_meets_its_fate() {
        let fates = [
            (Category::Equipment, Fate::Keep(Kept::Equipment)),
            (Category::Consumable, Fate::Deposit),
            (Category::Resource, Fate::Deposit),
            (Category::Quest, Fate::NeverStorable(Refused::Quest)),
            (Category::Other, Fate::Deposit),
        ];
        for (category, expected) in fates {
            assert_eq!(
                fate(&stack(1, 289), Some(of(category)), &none()),
                expected,
                "{category:?}"
            );
        }
    }

    #[test]
    fn equipment_not_worn_stays_whatever_the_blueprint_keeps() {
        let keeps = [none(), Keep::All, Keep::These(BTreeSet::from([400]))];
        for keep in keeps {
            assert_eq!(
                fate(&stack(1, 289), Some(of(Category::Equipment)), &keep),
                Fate::Keep(Kept::Equipment)
            );
        }
    }

    #[test]
    fn what_is_worn_stays_even_when_the_data_does_not_know_it() {
        let worn = Carried {
            worn: true,
            ..stack(1, 289)
        };
        assert_eq!(fate(&worn, None, &none()), Fate::Keep(Kept::Worn));
        assert_eq!(fate(&worn, Some(RESOURCE), &none()), Fate::Keep(Kept::Worn));
    }

    #[test]
    fn an_item_the_data_does_not_know_is_never_sent_even_listed_or_all_deposited() {
        assert_eq!(fate(&stack(1, 289), None, &none()), Fate::Unknown);
        assert_eq!(fate(&stack(1, 289), None, &Keep::All), Fate::Unknown);
    }

    #[test]
    fn an_item_bound_to_the_character_is_never_sent() {
        let bound = Carried {
            bound: true,
            ..stack(1, 289)
        };
        assert_eq!(
            fate(&bound, Some(RESOURCE), &none()),
            Fate::NeverStorable(Refused::Bound)
        );
    }

    #[test]
    fn the_items_listed_stay_and_the_others_go() {
        let keep = Keep::These(BTreeSet::from([289]));
        assert_eq!(fate(&stack(1, 289), Some(RESOURCE), &keep), Fate::Keep(Kept::Listed));
        assert_eq!(fate(&stack(2, 400), Some(RESOURCE), &keep), Fate::Deposit);
        assert_eq!(
            fate(&stack(2, 400), Some(RESOURCE), &Keep::All),
            Fate::Keep(Kept::Listed)
        );
    }

    #[test]
    fn deposits_only_the_stacks_whose_fate_is_to_go_in_their_order() {
        let carried = [
            stack(1, 400),
            Carried {
                worn: true,
                ..stack(2, 400)
            },
            stack(3, 1),
            stack(4, 2),
            stack(5, 9),
            stack(6, 401),
        ];
        let facts = |item: u64| match item {
            1 => Some(of(Category::Equipment)),
            2 => Some(of(Category::Quest)),
            9 => None,
            _ => Some(RESOURCE),
        };
        let uids: Vec<_> = to_deposit(&carried, facts, &none())
            .iter()
            .map(|stack| stack.uid)
            .collect();
        assert_eq!(uids, [1, 6]);
    }

    #[test]
    fn an_inventory_all_of_equipment_deposits_nothing() {
        let carried = [stack(1, 1), stack(2, 2)];
        assert_eq!(
            to_deposit(&carried, |_| Some(of(Category::Equipment)), &none()),
            Vec::<&Carried>::new()
        );
    }

    #[test]
    fn the_weight_after_a_deposit_takes_off_each_stack_s_weight() {
        let carried = [stack(1, 400), stack(2, 401)];
        let deposited: Vec<_> = carried.iter().collect();
        assert_eq!(weight_after(1_000, &deposited, |_| Some(RESOURCE)), Some(900));
        // Never below nothing, should the inventory and the pods disagree for a moment.
        assert_eq!(weight_after(10, &deposited, |_| Some(RESOURCE)), Some(0));
    }

    #[test]
    fn a_character_still_at_its_threshold_after_depositing_is_still_full() {
        let carried = [stack(1, 400)];
        let deposited: Vec<_> = carried.iter().collect();
        let facts = |_| Some(RESOURCE);
        // 950 - 50 = 900 of 1,000: at 90 %, still full; at 91 %, no longer.
        assert_eq!(still_full(950, 1_000, 90, &deposited, facts), Some(true));
        assert_eq!(still_full(950, 1_000, 91, &deposited, facts), Some(false));
        assert_eq!(
            still_full(950, 0, 90, &deposited, facts),
            Some(false),
            "no pods to carry"
        );
        let unknown = |_| {
            Some(ItemFacts {
                weight: None,
                ..RESOURCE
            })
        };
        assert_eq!(still_full(950, 1_000, 90, &deposited, unknown), None);
    }

    #[test]
    fn the_weight_after_is_not_claimed_when_one_weight_is_unknown() {
        let carried = [stack(1, 400), stack(2, 401)];
        let deposited: Vec<_> = carried.iter().collect();
        let facts = |item: u64| {
            (item == 400).then_some(RESOURCE).or(Some(ItemFacts {
                weight: None,
                ..RESOURCE
            }))
        };
        assert_eq!(weight_after(1_000, &deposited, facts), None);
    }
}
