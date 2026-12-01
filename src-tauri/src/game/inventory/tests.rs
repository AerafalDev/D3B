use super::*;
use crate::protocol::game::ObjectItem;

fn object(uid: i32, item: i32, quantity: i32, position: i32) -> InventoryObject {
    InventoryObject {
        item: Some(ObjectItem {
            quantity,
            item_id: item,
            uid,
        }),
        position,
    }
}

#[test]
fn the_list_gives_each_stack_by_its_uid() {
    let inventory = Inventory::of(&[object(10, 289, 30, NOT_WORN), object(11, 8_000, 1, 1)]);
    assert_eq!(inventory.stacks.len(), 2);
    assert_eq!(
        inventory.stacks[&10],
        Stack {
            item: 289,
            quantity: 30,
            position: NOT_WORN
        }
    );
    assert!(inventory.stacks[&11].worn());
    assert!(!inventory.stacks[&10].worn());
}

#[test]
fn a_stack_without_its_item_is_left_out() {
    let inventory = Inventory::of(&[InventoryObject {
        item: None,
        position: 63,
    }]);
    assert!(inventory.stacks.is_empty());
}

#[test]
fn changes_follow_the_stacks_held_and_leave_the_others_out() {
    let mut inventory = Inventory::of(&[object(10, 289, 30, NOT_WORN), object(12, 289, 5, NOT_WORN)]);
    inventory.quantity(ObjectQuantity { quantity: 31, uid: 10 });
    inventory.quantity(ObjectQuantity { quantity: 99, uid: 404 });
    assert_eq!(inventory.count(289), 36);
    inventory.moved(12, 8);
    assert!(inventory.stacks[&12].worn());
    inventory.moved(404, 8);
    inventory.remove(&[10, 404]);
    assert_eq!(inventory.stacks.keys().copied().collect::<Vec<_>>(), [12]);
    inventory.add(&[object(13, 421, 2, NOT_WORN)]);
    assert_eq!(inventory.count(421), 2);
    assert_eq!(inventory.count(289), 5);
}

#[test]
fn a_stack_added_on_a_uid_held_replaces_it() {
    let mut inventory = Inventory::of(&[object(10, 289, 30, NOT_WORN)]);
    inventory.add(&[object(10, 421, 2, 8)]);
    assert_eq!(
        inventory.stacks[&10],
        Stack {
            item: 421,
            quantity: 2,
            position: 8
        }
    );
}

/// The character as the app reads it: its messages through `Character::apply`.
mod read_by_the_character {
    use std::time::Instant;

    use super::object;
    use crate::game::Character;
    use crate::protocol::Message;
    use crate::protocol::game::{self, ObjectQuantity};

    fn listed(kamas: i64) -> Message {
        Message::InventoryContentEvent(game::InventoryContentEvent {
            objects: vec![object(10, 289, 30, 63), object(11, 8_000, 1, 1)],
            kamas,
        })
    }

    fn chosen() -> Message {
        Message::CharacterSelectionEvent(game::CharacterSelectionEvent {
            result: Some(game::character_selection_event::Result::Success(
                game::character_selection_event::Success {
                    character: Some(game::Character { id: 1, basics: None }),
                },
            )),
        })
    }

    fn fed(messages: &[Message]) -> crate::game::View {
        let now = Instant::now();
        let mut character = Character::default();
        for message in messages {
            character.apply(message, now, 0);
        }
        character.view(now, 0)
    }

    fn uids(view: &crate::game::View) -> Option<Vec<i32>> {
        view.inventory
            .as_ref()
            .map(|inventory| inventory.stacks.keys().copied().collect())
    }

    #[test]
    fn the_list_gives_the_inventory_and_the_kamas() {
        let view = fed(&[chosen(), listed(1_500)]);
        assert_eq!(uids(&view), Some(vec![10, 11]));
        assert_eq!(view.kamas, Some(1_500));
    }

    #[test]
    fn a_change_before_the_list_changes_nothing() {
        let added = Message::ObjectAddedEvent(game::ObjectAddedEvent {
            object: Some(object(12, 421, 2, 63)),
        });
        assert_eq!(fed(&[chosen(), added]).inventory, None);
    }

    #[test]
    fn each_change_reaches_its_stack() {
        let view = fed(&[
            chosen(),
            listed(0),
            Message::ObjectAddedEvent(game::ObjectAddedEvent {
                object: Some(object(12, 421, 2, 63)),
            }),
            Message::ObjectsAddedEvent(game::ObjectsAddedEvent {
                objects: vec![object(13, 421, 5, 63)],
            }),
            Message::ObjectQuantityEvent(game::ObjectQuantityEvent {
                object: Some(ObjectQuantity { quantity: 31, uid: 10 }),
            }),
            Message::ObjectMovementEvent(game::ObjectMovementEvent { uid: 11, position: 63 }),
            Message::ObjectDeletedEvent(game::ObjectDeletedEvent { uid: 12 }),
        ]);
        let inventory = view.inventory.unwrap_or_else(|| panic!("listed"));
        assert_eq!(inventory.stacks.keys().copied().collect::<Vec<_>>(), [10, 11, 13]);
        assert_eq!(inventory.stacks[&10].quantity, 31);
        assert!(!inventory.stacks[&11].worn());
        assert_eq!(inventory.count(421), 5);

        let view = fed(&[
            chosen(),
            listed(0),
            Message::ObjectsDeletedEvent(game::ObjectsDeletedEvent { uids: vec![10, 11] }),
        ]);
        assert_eq!(uids(&view), Some(Vec::new()));
    }

    #[test]
    fn a_new_selection_forgets_the_inventory() {
        assert_eq!(fed(&[chosen(), listed(0), chosen()]).inventory, None);
    }
}

/// The storages, through the character as the app reads them.
mod storages {
    use std::time::Instant;

    use super::object;
    use crate::game::{Character, View};
    use crate::protocol::Message;
    use crate::protocol::game;

    fn content() -> Message {
        Message::StorageContentEvent(game::StorageContentEvent {
            kamas: 9_000,
            objects: vec![object(40, 289, 100, 63), object(41, 421, 7, 63)],
        })
    }

    fn after(messages: &[Message]) -> View {
        let now = Instant::now();
        let mut character = Character::default();
        for message in messages {
            character.apply(message, now, 0);
        }
        character.view(now, 0)
    }

    fn uids(view: &View) -> Option<Vec<i32>> {
        view.storage
            .as_ref()
            .map(|storage| storage.stacks.stacks.keys().copied().collect())
    }

    #[test]
    fn the_content_gives_the_storages_stacks_and_kamas() {
        let view = after(&[content()]);
        assert_eq!(uids(&view), Some(vec![40, 41]));
        assert_eq!(view.storage.as_ref().map(|storage| storage.kamas), Some(9_000));
        assert_eq!(view.storage.map(|storage| storage.stacks.count(289)), Some(100));
    }

    #[test]
    fn each_change_reaches_its_stack_and_the_kamas() {
        let view = after(&[
            content(),
            Message::StorageObjectsUpdateEvent(game::StorageObjectsUpdateEvent {
                objects: vec![object(40, 289, 130, 63), object(42, 8_000, 1, 63)],
            }),
            Message::StorageObjectUpdateEvent(game::StorageObjectUpdateEvent {
                object: Some(object(41, 421, 2, 63)),
            }),
            Message::StorageObjectRemovedEvent(game::StorageObjectRemovedEvent { uid: 42 }),
            Message::StorageKamasUpdateEvent(game::StorageKamasUpdateEvent { kamas: 8_500 }),
        ]);
        let storage = view.storage.unwrap_or_else(|| panic!("open"));
        assert_eq!(storage.stacks.count(289), 130);
        assert_eq!(storage.stacks.count(421), 2);
        assert_eq!(storage.stacks.stacks.len(), 2);
        assert_eq!(storage.kamas, 8_500);

        let view = after(&[
            content(),
            Message::StorageObjectsRemovedEvent(game::StorageObjectsRemovedEvent { uids: vec![40, 41] }),
        ]);
        assert_eq!(uids(&view), Some(Vec::new()));
    }

    #[test]
    fn a_change_before_the_content_changes_nothing() {
        let view = after(&[Message::StorageKamasUpdateEvent(game::StorageKamasUpdateEvent {
            kamas: 1,
        })]);
        assert_eq!(view.storage, None);
    }

    #[test]
    fn the_exchanges_end_a_fight_or_a_new_map_closes_the_storage() {
        let left = Message::ExchangeLeaveEvent(game::ExchangeLeaveEvent { r#type: 11 });
        assert_eq!(after(&[content(), left]).storage, None);
        let fight = Message::ContextCreationEvent(game::ContextCreationEvent { context: 1 });
        assert_eq!(after(&[content(), fight]).storage, None);
        let elsewhere = Message::MapCurrentEvent(game::MapCurrentEvent { map_id: 99 });
        assert_eq!(after(&[content(), elsewhere]).storage, None);
    }

    #[test]
    fn the_clients_own_moves_in_the_storage_are_the_players_hand() {
        for request in [
            Message::ExchangeTransferFromInventoryRequest(game::ExchangeTransferFromInventoryRequest {
                uids: vec![10],
            }),
            Message::ExchangeTransferToInventoryRequest(game::ExchangeTransferToInventoryRequest { uids: vec![40] }),
            Message::ExchangeTransferAllToInventoryRequest(game::ExchangeTransferAllToInventoryRequest { kind: 0 }),
            Message::ExchangeObjectMoveRequest(game::ExchangeObjectMoveRequest { uid: 10, quantity: 3 }),
            Message::ExchangeKamasRequest(game::ExchangeKamasRequest { quantity: -100 }),
        ] {
            assert!(
                after(&[content(), request.clone()]).moves.client_moved.is_some(),
                "{request:?}"
            );
        }
    }
}
