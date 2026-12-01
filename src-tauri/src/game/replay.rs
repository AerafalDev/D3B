//! The owner's game captures read through the game's state (`docs/game.md`, "Tests"): the life counted while it
//! regenerates against the server's count as each fight starts, the character's actor on every map, and its walks
//! starting where it stands. A capture holds the account's ticket: it prints counts only. Ignored unless
//! `D3B_CAPTURES` names their folder.

use std::time::{Duration, Instant};

use super::act::reflexes::{Latch, REFLEXES};
use super::character::{Character, Context};
use super::inventory::Inventory;
use crate::protocol::Message;
use crate::protocol::game::context_creation_event::GameContext;
use crate::protocol::replay::{decoded, folder};

/// The window of the client's reflex after `latch` on `view`.
fn reflex(latch: Latch, view: &crate::game::View) -> Duration {
    REFLEXES
        .iter()
        .find(|reflex| reflex.after == latch)
        .map_or_else(|| panic!("no reflex after {latch:?}"), |reflex| reflex.window(view))
}

/// Counts the change of a stack `message` makes on `inventory`, and whether it names a stack the inventory lacks.
fn count_stack_changes(counts: &mut Counts, inventory: &Inventory, message: &Message) {
    let held = |uid: &i32| inventory.stacks.contains_key(uid);
    let (changes, unknown) = match message {
        Message::ObjectQuantityEvent(changed) => (
            1,
            usize::from(!changed.object.as_ref().is_some_and(|object| held(&object.uid))),
        ),
        Message::ObjectsDeletedEvent(deleted) => {
            (deleted.uids.len(), deleted.uids.iter().filter(|uid| !held(uid)).count())
        }
        Message::ObjectDeletedEvent(deleted) => (1, usize::from(!held(&deleted.uid))),
        Message::ObjectMovementEvent(moved) => (1, usize::from(!held(&moved.uid))),
        Message::ObjectsAddedEvent(added) => (
            added.objects.len(),
            added
                .objects
                .iter()
                .filter(|object| object.item.as_ref().is_some_and(|item| held(&item.uid)))
                .count(),
        ),
        Message::ObjectAddedEvent(added) => (
            1,
            usize::from(
                added
                    .object
                    .as_ref()
                    .and_then(|object| object.item.as_ref())
                    .is_some_and(|item| held(&item.uid)),
            ),
        ),
        _ => (0, 0),
    };
    counts.stack_changes += u32::try_from(changes).unwrap_or(u32::MAX);
    counts.stack_changes_unknown += u32::try_from(unknown).unwrap_or(u32::MAX);
}

/// Counts what `message` says of the professions on `view`; `levelled` keeps each level-up until its next gain.
fn count_jobs(
    counts: &mut Counts,
    view: &crate::game::View,
    message: &Message,
    levelled: &mut std::collections::HashMap<i32, i32>,
) {
    match message {
        Message::JobDescriptionEvent(_) | Message::JobExperiencesEvent(_) if view.who.is_none() => {
            counts.jobs_before_selection += 1;
        }
        Message::JobExperiencesEvent(gained) if gained.jobs.len() == 1 => {
            let job = &gained.jobs[0];
            counts.job_gains += 1;
            let listed = view
                .jobs
                .as_ref()
                .is_some_and(|jobs| jobs.jobs.contains_key(&job.job_id));
            counts.job_gains_unknown += u32::from(!listed);
            if let Some(level) = levelled.remove(&job.job_id) {
                counts.job_levels += 1;
                counts.job_levels_otherwise += u32::from(level != job.level);
            }
        }
        Message::JobLevelUpEvent(up) => {
            if let Some(job) = &up.job {
                levelled.insert(job.job_id, up.level);
            }
        }
        _ => {}
    }
}

/// Counts the character's uses: one started on `view` before `message`, and its end at `now`.
fn count_uses(counts: &mut Counts, view: &crate::game::View, message: &Message, now: Instant) {
    let me = view.who.as_ref().map(|who| who.id);
    match message {
        Message::InteractiveUsedEvent(used)
            if view.context != Some(Context::Fight) && me == Some(used.actor_id) && used.duration > 0 =>
        {
            counts.uses += 1;
        }
        Message::InteractiveUseEndedEvent(ended) => {
            let uses = view.uses;
            if let Some(used) = uses.used.filter(|used| {
                used.element == ended.element_id && used.heard.after(uses.ended) && used.lasts > Duration::ZERO
            }) {
                counts.uses_ended += 1;
                let took = now.saturating_duration_since(used.heard.at);
                let soonest = used.lasts.saturating_sub(Duration::from_millis(500));
                counts.uses_off_time += u32::from(took < soonest || took > used.lasts + Duration::from_secs(1));
            }
        }
        _ => {}
    }
}

/// Counts the dialogs' steps and the client's requests to leave on `view` at `now`.
fn count_dialogs(counts: &mut Counts, view: &crate::game::View, message: &Message, now: Instant) {
    let dialogs = &view.dialogs;
    match message {
        Message::NpcDialogQuestionEvent(_) | Message::NpcDialogReplyRequest(_) => {
            counts.dialog_steps += 1;
            counts.dialog_steps_outside += u32::from(!dialogs.open());
        }
        Message::DialogLeaveRequest(_) if dialogs.open() || dialogs.exchanging() => counts.leaves_inside += 1,
        Message::DialogLeaveRequest(_) => {
            let last = [dialogs.left, dialogs.exchange_left]
                .into_iter()
                .flatten()
                .max_by_key(|left| left.heard.n);
            if let Some(left) = last {
                counts.leaves_after += 1;
                counts.leaves_after_late +=
                    u32::from(now.saturating_duration_since(left.heard.at) > Duration::from_secs(1));
            }
        }
        _ => {}
    }
}

/// Counts what `message` does to the storage open on `view`.
fn count_storages(counts: &mut Counts, view: &crate::game::View, message: &Message) {
    let removed: &[i32] = match message {
        Message::StorageContentEvent(_) => {
            counts.storages += 1;
            return;
        }
        Message::StorageObjectRemovedEvent(removed) => std::slice::from_ref(&removed.uid),
        Message::StorageObjectsRemovedEvent(removed) => &removed.uids,
        Message::StorageObjectsUpdateEvent(_) | Message::StorageObjectUpdateEvent(_) => {
            counts.storage_changes_closed += u32::from(view.storage.is_none());
            return;
        }
        _ => return,
    };
    let Some(storage) = &view.storage else {
        counts.storage_changes_closed += 1;
        return;
    };
    counts.storage_removed += u32::try_from(removed.len()).unwrap_or(u32::MAX);
    let unknown = removed
        .iter()
        .filter(|uid| !storage.stacks.stacks.contains_key(uid))
        .count();
    counts.storage_removed_unknown += u32::try_from(unknown).unwrap_or(u32::MAX);
}

/// What the replay counted, over every connection.
#[derive(Debug, Default)]
struct Counts {
    /// Fights whose `LifeRegenEndEvent` came, and those whose life the count missed by more than a point.
    regenerations: u32,
    missed_lives: u32,
    /// Map informations after a selection, and those that did not hold the character.
    maps: u32,
    maps_without_it: u32,
    /// The character's walks out of fights with its cell known, and those that did not start on it.
    walks: u32,
    walks_elsewhere: u32,
    /// Stated elements' updates out of fights, and those of an element not on the current map's list.
    updates: u32,
    updates_unknown: u32,
    /// Fight ends, and those counted as won and as lost by the character's own result.
    fight_ends: u32,
    won: u32,
    lost: u32,
    /// Connections where the character lost a fight.
    connections_with_a_loss: u32,
    /// Walks refused out of fights followed by a walk of the character, and those whose walk did not start on the
    /// refusal's cell.
    refusals: u32,
    refusals_elsewhere: u32,
    /// The client's walk confirmations, and those with no walk of the character shown since the last confirmation.
    confirmations: u32,
    confirmations_unshown: u32,
    /// Those confirmations later than the client's reflex window (`game::act::reflexes`).
    confirmations_late: u32,
    /// The client's map information requests after a map named, and those later than the reflex window.
    information_asked: u32,
    information_late: u32,
    /// Inventories listed, the changes of a stack once listed, and those naming a stack the inventory lacks (an added
    /// one already held).
    inventories: u32,
    stack_changes: u32,
    stack_changes_unknown: u32,
    /// Professions listed before the character's selection, which it would forget.
    jobs_before_selection: u32,
    /// Gains of one profession, and those of a profession not listed.
    job_gains: u32,
    job_gains_unknown: u32,
    /// Level-ups followed by a gain of their profession, and those whose gain names another level.
    job_levels: u32,
    job_levels_otherwise: u32,
    /// The character's uses started that last (a door's lasts nothing and has no end), those ended, and those ended
    /// more than half a second sooner than the server said or more than a second later.
    uses: u32,
    uses_ended: u32,
    uses_off_time: u32,
    /// Questions and replies, and those out of an open dialog.
    dialog_steps: u32,
    dialog_steps_outside: u32,
    /// The client's requests to leave once the server ended a dialog (its own), and those more than a second after.
    leaves_after: u32,
    leaves_after_late: u32,
    /// The client's requests to leave in an open dialog: the player's.
    leaves_inside: u32,
    /// Storages opened, their stacks removed while open, and those naming a stack the storage lacks; changes of stacks
    /// with no storage open (the storage's kamas also come with none open, 129 on 2026-12-01: not counted).
    storages: u32,
    storage_removed: u32,
    storage_removed_unknown: u32,
    storage_changes_closed: u32,
    /// The alterations' snapshots, and those before the character's selection, which it would forget.
    snapshots: u32,
    snapshots_before_selection: u32,
}

#[test]
#[ignore = "needs the owner's captures: set D3B_CAPTURES to their folder"]
fn the_owners_game_captures_read_through_the_games_state() {
    let start = Instant::now();
    let mut counts = Counts::default();
    decoded(&folder(), |messages| {
        let mut character = Character::default();
        // The life counted as the last fight started, before its characteristics, sent with the life at the
        // regeneration's start, replace it.
        let mut at_the_fight = None;
        // The level each profession was last given by a level-up, until its next gain.
        let mut levelled = std::collections::HashMap::new();
        // The cell of the last refusal, until the character's next walk or its next map.
        let mut refused_on = None;
        for (at, message) in messages {
            let Some(message) = message else { continue };
            let now = start + *at;
            let view = character.view(now, 0);
            let me = view.who.as_ref().map(|who| who.id);
            match message {
                Message::ContextCreationEvent(created) => {
                    // A roleplay context ends a fight that had no `LifeRegenEndEvent`: nothing is compared then.
                    at_the_fight = (GameContext::try_from(created.context) == Ok(GameContext::Fight))
                        .then(|| view.life.map(|life| life.life))
                        .flatten();
                }
                Message::StatedElementUpdatedEvent(update) if view.context != Some(Context::Fight) => {
                    let id = update.element.as_ref().map(|element| element.element_id);
                    counts.updates += 1;
                    counts.updates_unknown +=
                        u32::from(!view.around.stated.iter().any(|known| Some(known.element_id) == id));
                }
                Message::LifeRegenEndEvent(end) => {
                    if let Some(counted) = at_the_fight.take() {
                        counts.regenerations += 1;
                        counts.missed_lives += u32::from((counted - i64::from(end.life)).abs() > 1);
                    }
                }
                Message::MapMovementEvent(walk) if me == Some(walk.actor_id) => {
                    if view.context != Some(Context::Fight)
                        && let Some(cell) = view.cell
                    {
                        counts.walks += 1;
                        counts.walks_elsewhere += u32::from(walk.cells.first() != Some(&cell));
                    }
                    if let Some(refused) = refused_on.take() {
                        counts.refusals += 1;
                        counts.refusals_elsewhere += u32::from(walk.cells.first() != Some(&refused));
                    }
                }
                // A new map, or the character placed again, says where it stands anew.
                Message::MapCurrentEvent(_) | Message::MapInformationEvent(_) => refused_on = None,
                Message::MapMovementRefusedEvent(_) if view.context != Some(Context::Fight) => {
                    character.apply(message, now, 0);
                    refused_on = character.view(now, 0).moves.refused.and_then(|refusal| refusal.cell);
                    continue;
                }
                Message::MapMovementConfirmRequest(_) if view.context != Some(Context::Fight) => {
                    let moves = view.moves;
                    counts.confirmations += 1;
                    let shown = moves.shown.filter(|shown| shown.heard.after(moves.confirm_asked));
                    counts.confirmations_unshown += u32::from(shown.is_none());
                    if let Some(shown) = shown {
                        let window = reflex(Latch::Shown, &view);
                        counts.confirmations_late += u32::from(now.duration_since(shown.heard.at) > window);
                    }
                }
                Message::MapInformationRequest(_) => {
                    let arrival = view.arrival;
                    if let Some(named) = arrival.named.filter(|named| named.heard.after(arrival.asked)) {
                        counts.information_asked += 1;
                        counts.information_late +=
                            u32::from(now.duration_since(named.heard.at) > reflex(Latch::Named, &view));
                    }
                }
                _ => {}
            }
            if let Some(inventory) = &view.inventory {
                count_stack_changes(&mut counts, inventory, message);
            }
            count_jobs(&mut counts, &view, message, &mut levelled);
            count_uses(&mut counts, &view, message, now);
            count_dialogs(&mut counts, &view, message, now);
            count_storages(&mut counts, &view, message);
            if matches!(message, Message::AlterationsSnapshotEvent(_)) {
                counts.snapshots += 1;
                counts.snapshots_before_selection += u32::from(view.who.is_none());
            }
            counts.inventories += u32::from(matches!(message, Message::InventoryContentEvent(_)));
            counts.fight_ends += u32::from(matches!(message, Message::FightEndEvent(_)));
            character.apply(message, now, 0);
            if matches!(message, Message::MapInformationEvent(_)) && me.is_some() {
                counts.maps += 1;
                counts.maps_without_it += u32::from(character.view(now, 0).cell.is_none());
            }
        }
        let fights = character.view(start, 0).fights;
        counts.won += fights.won;
        counts.lost += fights.lost;
        counts.connections_with_a_loss += u32::from(fights.lost > 0);
    });
    eprintln!("{counts:?}");
    assert_measured(&counts);
}

/// The measures the replay holds `counts` to.
fn assert_measured(counts: &Counts) {
    assert!(
        counts.regenerations > 0 && counts.maps > 0 && counts.walks > 0 && counts.updates > 0,
        "nothing read: {counts:?}"
    );
    // The death's study (`artifacts/studies/death.md`): 634 fight ends, each holding one result of the character's, 613
    // won and 21 lost in 6 connections, as measured here on 2026-11-16. A second selection on a connection would start
    // its count over: none came after a fight.
    assert_eq!(
        counts.won + counts.lost,
        counts.fight_ends,
        "a fight's end not counted: {counts:?}"
    );
    assert!(counts.lost > 0 && counts.won > counts.lost, "fights: {counts:?}");
    assert!(
        (1..=counts.lost).contains(&counts.connections_with_a_loss),
        "losses by connection: {counts:?}"
    );
    assert_eq!(counts.missed_lives, 0, "lives counted more than a point off");
    assert_eq!(counts.maps_without_it, 0, "maps without the character");
    // The study: 93,822 of 94,602 walks start on the known cell; the server does not say when one is cut short.
    assert!(
        counts.walks_elsewhere * 100 <= counts.walks,
        "walks elsewhere: {counts:?}"
    );
    // The refusal's cell from its coordinates: on 2026-11-30, over the owner's 142 connections of 3.7.14.18, each of
    // the 776 refusals followed by a walk on the same map saw that walk start on the cell the refusal names.
    assert!(
        counts.refusals > 0 && counts.refusals_elsewhere == 0,
        "refusals: {counts:?}"
    );
    // The client confirms the walks the server showed it (study `map-walk`): a confirmation with none shown since the
    // last is a walk the latches missed. On 2026-11-30: 1 of 270,933.
    assert!(
        counts.confirmations > 0 && counts.confirmations_unshown * 100 <= counts.confirmations,
        "confirmations: {counts:?}"
    );
    // The client's reflexes: its echoes come within their windows (`game::act::reflexes`), or the gate would let a
    // request race them.
    assert!(
        counts.confirmations_late * 100 <= counts.confirmations,
        "confirmations late: {counts:?}"
    );
    assert!(
        counts.information_asked > 0 && counts.information_late * 100 <= counts.information_asked,
        "information requests late: {counts:?}"
    );
    // The inventory: every change of a stack once listed names a stack held, an added one a new stack (on 2026-12-01,
    // 124,538 changes of 367 inventories, the owner's captures of 3.7.14.18).
    assert!(
        counts.inventories > 0 && counts.stack_changes > 0 && counts.stack_changes_unknown == 0,
        "inventory: {counts:?}"
    );
    // The professions: listed after the selection, every gain of one listed, a level-up's level its next gain's.
    assert_eq!(
        counts.jobs_before_selection, 0,
        "professions before the selection: {counts:?}"
    );
    assert!(
        counts.job_gains > 0 && counts.job_gains_unknown == 0,
        "gains of professions not listed: {counts:?}"
    );
    assert!(
        counts.job_levels > 0 && counts.job_levels_otherwise == 0,
        "level-ups: {counts:?}"
    );
    // The uses: on 2026-12-01, 95,505 of the character's that last, 95,501 ended, 27 off their time; a use of no
    // duration, a door's, has no end (15,264).
    assert!(
        counts.uses > 0 && counts.uses_ended * 100 >= counts.uses * 99,
        "uses ended: {counts:?}"
    );
    assert!(
        counts.uses_off_time * 100 <= counts.uses_ended,
        "uses off time: {counts:?}"
    );
    // The dialogs (2026-12-01): every one of 4,714 questions and replies in an open dialog; the client's requests to
    // leave, 195 in an open dialog or exchange (the player's) and 2,558 after one ended, of which 181, all of type 0,
    // more than a second after: a window D3B does not see open yet, such as a zaap's list (inferred).
    assert_eq!(
        counts.dialog_steps_outside, 0,
        "dialog steps outside a dialog: {counts:?}"
    );
    assert!(
        counts.leaves_after > 0 && counts.leaves_after_late * 10 <= counts.leaves_after,
        "leaves long after a dialog: {counts:?}"
    );
    // The player's leaves are about one in thirteen: the client's own echoes counted as the player's would show here.
    assert!(
        counts.leaves_inside > 0 && counts.leaves_inside * 5 <= counts.leaves_after,
        "the player's leaves: {counts:?}"
    );
    // The storages (2026-12-01): 1,579 opened, every one of 1,836 stacks removed held, no stack changed with none open.
    assert!(
        counts.storages > 0
            && counts.storage_removed > 0
            && counts.storage_removed_unknown == 0
            && counts.storage_changes_closed == 0,
        "storages: {counts:?}"
    );
    // The alterations: every snapshot after the selection.
    assert!(
        counts.snapshots > 0 && counts.snapshots_before_selection == 0,
        "alterations: {counts:?}"
    );
    // Measured on 2026-11-12: 4,169 of 71,882 updates name an element not on the list, likely a neighbouring map's or
    // one coming between a map change and its information (inferred); they are left out.
    assert!(
        counts.updates_unknown * 10 <= counts.updates,
        "updates of unknown elements: {counts:?}"
    );
}

#[test]
#[ignore = "needs the owner's captures and their build's data: set D3B_CAPTURES and D3B_DATA"]
fn the_clients_scrolls_leave_from_the_maps_exit_cells() {
    use std::collections::HashMap;

    use crate::data::{Manifest, MapData, read_map};
    use crate::game::path::exits::{exits, zone_of};
    use crate::game::path::ground::Ground;

    let data = std::path::PathBuf::from(std::env::var_os("D3B_DATA").unwrap_or_else(|| panic!("set D3B_DATA")));
    let manifest = Manifest::load(&data).unwrap_or_else(|error| panic!("{error}"));
    let mut maps: HashMap<u32, Option<MapData>> = HashMap::new();
    let start = Instant::now();
    let (mut scrolls, mut from_exits) = (0_u32, 0_u32);
    decoded(&folder(), |messages| {
        let mut character = Character::default();
        for (at, message) in messages {
            let Some(message) = message else { continue };
            let now = start + *at;
            if let Message::MapChangeRequest(request) = message {
                let view = character.view(now, 0);
                let here = view.map_id.and_then(|map| u32::try_from(map).ok());
                let cell = view.cell.and_then(|cell| u16::try_from(cell).ok());
                if let (Some(here), Some(cell), None) = (here, cell, view.context.filter(|c| *c == Context::Fight)) {
                    let map = maps
                        .entry(here)
                        .or_insert_with(|| read_map(&data, &manifest, here).unwrap_or_else(|error| panic!("{error}")));
                    if let Some(map) = map.as_ref() {
                        let side = [(map.right, 0), (map.bottom, 2), (map.left, 4), (map.top, 6)]
                            .into_iter()
                            .find(|(neighbour, _)| *neighbour == request.map_id)
                            .map(|(_, direction)| direction);
                        if let (Some(direction), Some(zone)) = (side, zone_of(map, cell)) {
                            scrolls += 1;
                            from_exits +=
                                u32::from(exits(map, &Ground::of(map), zone, direction, None).contains(&cell));
                        }
                    }
                }
            }
            character.apply(message, now, 0);
        }
    });
    eprintln!("scrolls {scrolls}, from exit cells {from_exits}");
    // `main` D73: the client leaves from the exit cells, from the transition's own once in 12, which this check does
    // not know without the graph. On 2026-11-30, over the owner's 142 connections of 3.7.14.18: 3,768 of 4,109.
    assert!(
        scrolls > 0 && from_exits * 10 >= scrolls * 9,
        "scrolls {scrolls}, from exit cells {from_exits}"
    );
}

#[test]
#[ignore = "needs the owner's captures and their build's data: set D3B_CAPTURES and D3B_DATA"]
fn d3b_s_walks_are_never_slower_than_the_clients_own() {
    use std::collections::HashMap;

    use crate::data::{Manifest, read_map};
    use crate::game::act::fake::client::cells_of;
    use crate::game::path::cell_path::{cost_of, find};
    use crate::game::path::ground::Ground;
    use crate::protocol::Request;

    let data = std::path::PathBuf::from(std::env::var_os("D3B_DATA").unwrap_or_else(|| panic!("set D3B_DATA")));
    let manifest = Manifest::load(&data).unwrap_or_else(|error| panic!("{error}"));
    let mut grounds: HashMap<u32, Option<Ground>> = HashMap::new();
    let start = Instant::now();
    // The client's walks compared, those D3B walks quicker, as quick, slower, and those its ground refuses.
    let (mut walks, mut quicker, mut as_quick, mut slower, mut refused) = (0_u32, 0_u32, 0_u32, 0_u32, 0_u32);
    decoded(&folder(), |messages| {
        let mut character = Character::default();
        for (at, message) in messages {
            let Some(message) = message else { continue };
            let now = start + *at;
            if let Message::MapMovementRequest(request) = message {
                let view = character.view(now, 0);
                let here = view.map_id.and_then(|map| u32::try_from(map).ok());
                let cells: Option<Vec<u16>> = cells_of(&Request::MapMovementRequest(request.clone()))
                    .and_then(|cells| cells.into_iter().map(|cell| u16::try_from(cell).ok()).collect());
                if let (Some(here), Some(cells), None) = (here, cells, view.context.filter(|c| *c == Context::Fight)) {
                    let ground = grounds.entry(here).or_insert_with(|| {
                        read_map(&data, &manifest, here)
                            .unwrap_or_else(|error| panic!("{error}"))
                            .as_ref()
                            .map(Ground::of)
                    });
                    if let (Some(ground), Some(theirs), Some((&first, _)), Some(&last)) =
                        (ground.as_ref(), cost_of(&cells), cells.split_first(), cells.last())
                        && first != last
                    {
                        walks += 1;
                        match find(ground, first, &[last], &[])
                            .ok()
                            .and_then(|path| cost_of(path.cells()))
                        {
                            None => refused += 1,
                            Some(ours) if ours < theirs => quicker += 1,
                            Some(ours) if ours == theirs => as_quick += 1,
                            Some(_) => slower += 1,
                        }
                    }
                }
            }
            character.apply(message, now, 0);
        }
    });
    eprintln!("client walks {walks}: D3B quicker {quicker}, as quick {as_quick}, slower {slower}, refused {refused}");
    // On 2026-12-01, over the owner's captures of 3.7.14.18: of 16,088 walks the client asked, D3B's path is quicker on
    // 1,848 and as quick on 14,181, never slower (`main` D68: never slower on 67). Its ground refuses 59, onto cells the
    // client's data marks neither walkable nor in a zone (flags 32 and 34) on a dozen maps, which the server walked:
    // the cause is not found yet.
    assert!(walks > 0 && slower == 0, "slower than the client: {slower} of {walks}");
    assert!(refused * 200 <= walks, "walks the ground refuses: {refused} of {walks}");
}
