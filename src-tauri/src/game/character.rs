//! What D3B knows of the character of one game connection, built from its decoded messages (`docs/game.md`, "The
//! state of a character"; 3.7.13.17, `artifacts/studies/live-view.md`), and the view of it the app shows.

use std::time::Instant;

use super::around::{Around, on_the_map};
use super::fight::Reading;
use super::inventory::{Inventory, Storage};
use super::jobs::Jobs;
use super::latch::dialogs::{self, Dialogs, Exchange, Left, Opened};
use super::latch::moves::{self, Arrival, Heard, Moves, Named};
use super::latch::texts::{self, Alteration, Text};
use super::latch::uses::{self, Uses};
use super::life::{Characteristics, Life, LifeNow};
use crate::protocol::Message;
use crate::protocol::game::{
    CharacterLook, CharacterSelectionEvent, FightEndEvent, character_appearance::Sex as WireSex,
    character_selection_event::Result as Selection, context_creation_event::GameContext, fight_result::Outcome,
};

/// The character chosen (verified: its actor on each map bears its id, 66,171 of 66,171).
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Who {
    pub id: i64,
    pub name: String,
    pub level: i32,
    pub breed: i32,
    /// `None` when its look holds no appearance, or a sex the protocol's enum lacks.
    pub sex: Option<Sex>,
}

/// The character's sex, which picks its breed's head: its look's appearance's field 4, absent for a male and 1 for a
/// female (verified, the owner's captures of 3.7.13.17, `artifacts/studies/breeds.md`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Sex {
    Male,
    Female,
}

/// The sex `look` holds, if it holds one D3B knows.
fn sex_of(look: Option<&CharacterLook>) -> Option<Sex> {
    let appearance = look?.appearance.as_ref()?;
    match WireSex::try_from(appearance.sex).ok()? {
        WireSex::Male => Some(Sex::Male),
        WireSex::Female => Some(Sex::Female),
    }
}

/// Roleplay, or a fight: `ContextCreationEvent`'s 0 or 1 (verified, 683 and 634 frames).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Context {
    Roleplay,
    Fight,
}

/// What the character carries against what it can, in pods.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Pods {
    pub weight: i32,
    pub max_weight: i32,
}

/// The fights the character ended since it was chosen, by its own result: a loss is its death, an abandon too
/// (verified, 21 of 21 losses, `artifacts/studies/death.md`). Counted, so that a view read later still shows one that
/// came between two reads.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub(crate) struct Fights {
    pub won: u32,
    pub lost: u32,
}

/// Which parts may be out of date: the protocol dropped frames since they were last refreshed.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
#[expect(
    clippy::struct_excessive_bools,
    reason = "one mark per part of the view, each independent of the others"
)]
pub(crate) struct Stale {
    pub map: bool,
    pub life: bool,
    pub pods: bool,
    pub kamas: bool,
    pub inventory: bool,
    pub jobs: bool,
}

/// The character as the app shows it at one moment.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(crate) struct View {
    pub who: Option<Who>,
    pub context: Option<Context>,
    pub map_id: Option<i64>,
    /// Its cell on the map, from 0 to 559; none in a fight, whose positions are `fight`'s.
    pub cell: Option<i32>,
    pub life: Option<LifeNow>,
    pub characteristics: Option<Characteristics>,
    pub pods: Option<Pods>,
    pub kamas: Option<i64>,
    pub around: Around,
    pub fights: Fights,
    pub stale: Stale,
    /// The fight under way, read by the fight workstream (`game/fight/`); `None` out of a fight.
    pub fight: Option<crate::fight::Fight>,
    /// What the game said last of the character's walks: the acts read their outcome from it.
    pub moves: Moves,
    /// What the game said last of the character's arrivals on a map.
    pub arrival: Arrival,
    /// What the game said last of the character's uses of an element.
    pub uses: Uses,
    /// What the game said last of the character's dialogs with NPCs.
    pub dialogs: Dialogs,
    /// The last text the server sent.
    pub text: Option<Text>,
    /// The character's alterations, once a snapshot listed them: each one's id and what is left of it.
    pub alterations: Option<Vec<Alteration>>,
    /// Its stacks, once entering the game listed them.
    pub inventory: Option<Inventory>,
    /// Its professions, once entering the game listed them.
    pub jobs: Option<Jobs>,
    /// The storage open, once its content came.
    pub storage: Option<Storage>,
}

/// The protocol's dropped count when each part was last refreshed.
#[derive(Debug, Clone, Copy, Default)]
struct Refreshed {
    map: u64,
    life: u64,
    pods: u64,
    kamas: u64,
    inventory: u64,
    jobs: u64,
}

/// The state of one character, fed each decoded message of its connection.
#[derive(Debug, Default)]
pub(crate) struct Character {
    who: Option<Who>,
    context: Option<Context>,
    map_id: Option<i64>,
    cell: Option<i32>,
    characteristics: Option<Characteristics>,
    /// Whether the characteristics were read since the last selection: the first come before it (verified, 51 of 51).
    characteristics_since_selection: bool,
    life: Life,
    pods: Option<Pods>,
    kamas: Option<i64>,
    around: Around,
    fights: Fights,
    refreshed: Refreshed,
    fight: Reading,
    moves: Moves,
    arrival: Arrival,
    uses: Uses,
    dialogs: Dialogs,
    text: Option<Text>,
    alterations: Option<Vec<Alteration>>,
    /// How many latches of [`Moves`], [`Arrival`], [`Uses`], [`Dialogs`] and the texts were written on this connection, the rank of the next.
    heard: u64,
    inventory: Option<Inventory>,
    jobs: Option<Jobs>,
    storage: Option<Storage>,
}

impl Character {
    /// Reads `message`, read at `at` while the connection had dropped `dropped` frames.
    pub(crate) fn apply(&mut self, message: &Message, at: Instant, dropped: u64) {
        self.fight.apply(message, self.who.as_ref().map(|who| who.id));
        self.latch(message, at);
        match message {
            Message::CharacterSelectionEvent(selection) => self.select(selection),
            // Its field 1 is the new level (verified, 36 of 36 level-ups).
            Message::CharacterLevelUpEvent(level) => {
                if let Some(who) = &mut self.who {
                    who.level = level.level;
                }
            }
            Message::CharacterStatsEvent(stats) => {
                let stats = stats.stats.clone().unwrap_or_default();
                let read = Characteristics::read(&stats);
                self.life.sent(read.life, read.max_life);
                self.characteristics = Some(read);
                self.characteristics_since_selection = true;
                self.kamas = Some(stats.kamas);
                self.refreshed.life = dropped;
                self.refreshed.kamas = dropped;
            }
            Message::LifeRegenStartEvent(start) => {
                self.life.start(start.interval, at);
                self.refreshed.life = dropped;
            }
            Message::LifeRegenEndEvent(end) => {
                self.life.end(i64::from(end.life), i64::from(end.max_life));
                self.refreshed.life = dropped;
            }
            Message::InventoryWeightEvent(weight) => {
                self.pods = Some(Pods {
                    weight: weight.weight,
                    max_weight: weight.max_weight,
                });
                self.refreshed.pods = dropped;
            }
            // The new total (verified: the next characteristics' kamas equal it, 480 of 480).
            Message::KamasUpdateEvent(kamas) => {
                self.kamas = Some(kamas.kamas);
                self.refreshed.kamas = dropped;
            }
            Message::ContextCreationEvent(created) => match GameContext::try_from(created.context) {
                Ok(GameContext::Fight) => self.fight_started(at),
                Ok(GameContext::Roleplay) => self.context = Some(Context::Roleplay),
                // A context this build's enum lacks: neither is claimed.
                Err(_) => self.context = None,
            },
            Message::MapCurrentEvent(current) => {
                if self.map_id != Some(current.map_id) {
                    self.left_the_map();
                }
                self.map_id = Some(current.map_id);
                self.refreshed.map = dropped;
            }
            Message::MapInformationEvent(information) => {
                // Its own map id wins: a `MapCurrentEvent` before it may have been dropped.
                self.map_id = Some(information.map_id);
                // Its actor bears the selection's id (verified, 66,171 of 66,171).
                self.cell = self.who.as_ref().and_then(|who| {
                    information
                        .actors
                        .iter()
                        .find(|actor| actor.id == who.id)
                        .and_then(|actor| actor.disposition.as_ref()?.cell_id)
                        .and_then(on_the_map)
                });
                // Every map information replaces what is around whole, the same map's too: a profession's level-up
                // sends it again with no `MapCurrentEvent` (verified, 964 of 964).
                self.around = Around::of_map(information, self.who.as_ref().map(|who| who.id));
                self.refreshed.map = dropped;
            }
            // A walk lists every cell it crosses, from where the walker stood (verified, 93,822 of the character's 94,602
            // walks): it stops on the last. In a fight, pushes and teleports are not read yet, so walks are not either.
            Message::MapMovementEvent(movement) if self.context != Some(Context::Fight) => {
                if self.who.as_ref().is_some_and(|who| who.id == movement.actor_id) {
                    if let Some(last) = movement.cells.last().copied().and_then(on_the_map) {
                        self.cell = Some(last);
                    }
                } else {
                    self.around.walked(movement.actor_id, &movement.cells);
                }
            }
            // The server has the character on the cell its refusal names: its last word (verified, the next walk on the
            // map starts there, 776 of 776, the owner's captures of 3.7.14.18).
            Message::MapMovementRefusedEvent(refused) if self.context != Some(Context::Fight) => {
                if let Some(cell) = moves::cell_at(refused.x, refused.y) {
                    self.cell = Some(cell);
                }
            }
            Message::MapActorShownEvent(shown) if self.context != Some(Context::Fight) => {
                self.around.shown(&shown.actors, self.who.as_ref().map(|who| who.id));
            }
            Message::MapActorRemovedEvent(removed) => self.around.removed(removed.actor_id),
            Message::FightEndEvent(end) => self.ended(end),
            message
                if self.inventory_message(message, dropped)
                    || self.jobs_message(message, dropped)
                    || self.storage_message(message)
                    || self.alterations_message(message) => {}
            Message::InteractiveElementUpdatedEvent(updated) if self.context != Some(Context::Fight) => {
                if let Some(element) = &updated.element {
                    self.around.interactive(element);
                }
            }
            Message::StatedElementUpdatedEvent(updated) if self.context != Some(Context::Fight) => {
                if let Some(element) = &updated.element {
                    self.around.stated(element);
                }
            }
            _ => {}
        }
    }

    /// Changes the inventory, once listed: a change before the list has nothing to change (the list holds it).
    /// Reads `message` if it is one of the inventory's, read while the connection had dropped `dropped` frames.
    fn inventory_message(&mut self, message: &Message, dropped: u64) -> bool {
        match message {
            // The list on entering the game, with the kamas (inferred, the C# version's `inventory.proto`).
            Message::InventoryContentEvent(content) => {
                self.inventory = Some(Inventory::of(&content.objects));
                self.kamas = Some(content.kamas);
                self.refreshed.inventory = dropped;
                self.refreshed.kamas = dropped;
            }
            Message::ObjectAddedEvent(added) => {
                self.change_inventory(|inventory| inventory.add(added.object.as_slice()));
            }
            Message::ObjectsAddedEvent(added) => {
                self.change_inventory(|inventory| inventory.add(&added.objects));
            }
            Message::ObjectQuantityEvent(changed) => {
                if let Some(quantity) = &changed.object {
                    self.change_inventory(|inventory| inventory.quantity(*quantity));
                }
            }
            Message::ObjectsDeletedEvent(deleted) => {
                self.change_inventory(|inventory| inventory.remove(&deleted.uids));
            }
            Message::ObjectDeletedEvent(deleted) => {
                self.change_inventory(|inventory| inventory.remove(&[deleted.uid]));
            }
            Message::ObjectMovementEvent(moved) => {
                self.change_inventory(|inventory| inventory.moved(moved.uid, moved.position));
            }
            _ => return false,
        }
        true
    }

    /// Reads `message` if it is one of an open storage's: its content as it opens, then each change of its stacks and
    /// kamas; a change with no storage open changes nothing, and the exchange's end closes it.
    fn storage_message(&mut self, message: &Message) -> bool {
        let storage = &mut self.storage;
        match message {
            Message::StorageContentEvent(content) => {
                *storage = Some(Storage {
                    stacks: Inventory::of(&content.objects),
                    kamas: content.kamas,
                    kind: self.dialogs.exchange.map(|exchange| exchange.kind),
                });
            }
            Message::StorageObjectsUpdateEvent(updated) => {
                if let Some(storage) = storage {
                    storage.stacks.add(&updated.objects);
                }
            }
            Message::StorageObjectUpdateEvent(updated) => {
                if let Some(storage) = storage {
                    storage.stacks.add(updated.object.as_slice());
                }
            }
            Message::StorageObjectRemovedEvent(removed) => {
                if let Some(storage) = storage {
                    storage.stacks.remove(&[removed.uid]);
                }
            }
            Message::StorageObjectsRemovedEvent(removed) => {
                if let Some(storage) = storage {
                    storage.stacks.remove(&removed.uids);
                }
            }
            Message::StorageKamasUpdateEvent(kamas) => {
                if let Some(storage) = storage {
                    storage.kamas = kamas.kamas;
                }
            }
            Message::ExchangeLeaveEvent(_) => *storage = None,
            _ => return false,
        }
        true
    }

    /// Reads `message` if it is one of the professions': listed on entering the game, then each gain and level-up.
    fn jobs_message(&mut self, message: &Message, dropped: u64) -> bool {
        match message {
            // The skills of every profession: the first list on entering the game (134 of 134, before the
            // experiences), which alone starts the professions and refreshes their stale mark.
            Message::JobDescriptionEvent(described) => {
                self.jobs.get_or_insert_default().described(&described.jobs);
                self.refreshed.jobs = dropped;
            }
            // A change before the list changes nothing: the list holds it.
            Message::JobExperiencesEvent(gained) => {
                if let Some(jobs) = &mut self.jobs {
                    jobs.experienced(&gained.jobs);
                }
            }
            Message::JobLevelUpEvent(levelled) => {
                if let Some(jobs) = &mut self.jobs {
                    jobs.levelled(levelled.level, levelled.job.as_ref());
                }
            }
            _ => return false,
        }
        true
    }

    /// A change does not refresh what a dropped frame may have changed before it: the list alone does.
    fn change_inventory(&mut self, change: impl FnOnce(&mut Inventory)) {
        if let Some(inventory) = &mut self.inventory {
            change(inventory);
        }
    }

    /// Latches what `message`, heard at `at`, says of the character's walks and arrivals. A fight's walks are not the
    /// map's: they are left out, as the cell is.
    fn latch(&mut self, message: &Message, at: Instant) {
        let heard = Heard { n: self.heard + 1, at };
        let fight = self.context == Some(Context::Fight);
        let me = self.who.as_ref().map(|who| who.id);
        let exchange = |kind| Exchange { heard, kind };
        match message {
            Message::MapMovementEvent(movement) if !fight && me == Some(movement.actor_id) => {
                let Some(shown) = moves::shown(movement, heard, self.map_id) else {
                    return;
                };
                self.moves.shown = Some(shown);
            }
            Message::MapMovementRefusedEvent(refused) if !fight => {
                self.moves.refused = Some(moves::refusal(refused.x, refused.y, heard));
            }
            Message::MapMovementConfirmResponse(_) if !fight => self.moves.confirmed = Some(heard),
            Message::MapMovementConfirmRequest(_) if !fight => self.moves.confirm_asked = Some(heard),
            Message::MapMovementRequest(_)
            | Message::MapMovementCancelRequest(_)
            | Message::MapChangeRequest(_)
            | Message::InteractiveUseRequest(_)
            | Message::NpcActionRequest(_)
            | Message::NpcDialogReplyRequest(_)
            | Message::ExchangeTransferFromInventoryRequest(_)
            | Message::ExchangeTransferToInventoryRequest(_)
            | Message::ExchangeTransferAllToInventoryRequest(_)
            | Message::ExchangeObjectMoveRequest(_)
            | Message::ExchangeKamasRequest(_)
                if !fight =>
            {
                self.moves.client_moved = Some(heard);
            }
            // The player's while a dialog is open; once the server ended it, the client's own (`main` D81).
            Message::DialogLeaveRequest(_) if !fight && (self.dialogs.open() || self.dialogs.exchanging()) => {
                self.moves.client_moved = Some(heard);
            }
            Message::NpcDialogCreationEvent(opened) => {
                self.dialogs.opened = Some(Opened {
                    heard,
                    npc: opened.npc_actor_id,
                });
            }
            Message::NpcDialogQuestionEvent(asked) => self.dialogs.question = Some(dialogs::question(asked, heard)),
            Message::NpcActionErrorEvent(_) => self.dialogs.refused = Some(heard),
            Message::DialogLeaveEvent(left) => {
                self.dialogs.left = Some(Left {
                    heard,
                    kind: left.r#type,
                });
            }
            Message::ExchangeStartedWithStorageEvent(started) => self.dialogs.exchange = Some(exchange(started.r#type)),
            Message::ExchangeStartedWithTabbedStorageEvent(started) => {
                self.dialogs.exchange = Some(exchange(started.r#type));
            }
            Message::ExchangeStartedWithPlayerEvent(started) => self.dialogs.exchange = Some(exchange(started.r#type)),
            Message::ExchangeLeaveEvent(left) => {
                self.dialogs.exchange_left = Some(Left {
                    heard,
                    kind: left.r#type,
                });
            }
            // A fight's texts are the fight's (`game/fight/`).
            Message::TextInformationEvent(text) if !fight => self.text = Some(texts::text(text, heard)),
            Message::InteractiveUsedEvent(used) if !fight && me == Some(used.actor_id) => {
                self.uses.used = Some(uses::used(used, heard));
            }
            Message::InteractiveUseErrorEvent(refused) if !fight => {
                self.uses.refused = Some(uses::refusal(refused.element_id, heard));
            }
            // The first end of the element the character last started using, out of fights: another element's is not
            // its own, nor a later one, another actor's use of it (the end names no actor: two actors on one element at
            // once would close its use early, inferred).
            Message::InteractiveUseEndedEvent(ended)
                if !fight
                    && self
                        .uses
                        .used
                        .is_some_and(|used| used.element == ended.element_id && used.heard.after(self.uses.ended)) =>
            {
                self.uses.ended = Some(heard);
            }
            Message::MapCurrentEvent(current) => {
                self.arrival.named = Some(Named {
                    heard,
                    map: current.map_id,
                });
            }
            Message::MapInformationRequest(_) => self.arrival.asked = Some(heard),
            Message::MapInformationEvent(information)
                if me.is_some_and(|me| information.actors.iter().any(|actor| actor.id == me)) =>
            {
                self.arrival.placed = Some(heard);
            }
            _ => return,
        }
        self.heard = heard.n;
    }

    /// A new map named: the cell and what was around are no longer known, and no dialog, exchange or storage
    /// outlives it.
    fn left_the_map(&mut self) {
        self.cell = None;
        self.around = Around::default();
        self.dialogs.close();
        self.storage = None;
    }

    /// Reads `message` if it is the alterations' snapshot: the alterations whole.
    fn alterations_message(&mut self, message: &Message) -> bool {
        let Message::AlterationsSnapshotEvent(snapshot) = message else {
            return false;
        };
        let alterations = snapshot.alterations.iter().map(|alteration| Alteration {
            id: alteration.alteration_id,
            remaining: alteration.remaining,
        });
        self.alterations = Some(alterations.collect());
        true
    }

    /// A fight started at `at`: its positions are `fight`'s, so what was around and the cell are no longer known, the
    /// regeneration ends, and no dialog or exchange outlives it.
    fn fight_started(&mut self, at: Instant) {
        self.context = Some(Context::Fight);
        self.dialogs.close();
        self.storage = None;
        self.cell = None;
        self.around = Around::default();
        self.life.stop(at);
    }

    /// A character chosen: everything is its own from now on, but the characteristics sent just before it.
    fn select(&mut self, selection: &CharacterSelectionEvent) {
        let Some(Selection::Success(success)) = &selection.result else {
            return;
        };
        let character = success.character.clone().unwrap_or_default();
        let basics = character.basics.unwrap_or_default();
        let kept = self.characteristics_since_selection.then_some((
            self.characteristics,
            self.life,
            self.kamas,
            self.refreshed,
        ));
        let heard = self.heard;
        *self = Self::default();
        // The latches' rank goes on: an act started before the selection never takes an older latch for a newer.
        self.heard = heard;
        if let Some((characteristics, life, kamas, refreshed)) = kept {
            (self.characteristics, self.life, self.kamas) = (characteristics, life, kamas);
            (self.refreshed.life, self.refreshed.kamas) = (refreshed.life, refreshed.kamas);
        }
        self.who = Some(Who {
            id: character.id,
            name: basics.name,
            level: basics.level.unwrap_or_default(),
            breed: basics.look.as_ref().map(|look| look.breed_id).unwrap_or_default(),
            sex: sex_of(basics.look.as_ref()),
        });
    }

    /// A fight's end, counted by the character's own result; another fighter's, or an outcome never seen, is not.
    fn ended(&mut self, end: &FightEndEvent) {
        let Some(me) = self.who.as_ref().map(|who| who.id) else {
            return;
        };
        let mine = end
            .results
            .iter()
            .find(|result| result.fighter.as_ref().is_some_and(|fighter| fighter.id == me));
        match mine.map(|result| Outcome::try_from(result.outcome)) {
            Some(Ok(Outcome::Won)) => self.fights.won += 1,
            Some(Ok(Outcome::Lost)) => self.fights.lost += 1,
            Some(Err(_)) | None => {}
        }
    }

    /// The view at `now`, while the connection has dropped `dropped` frames.
    pub(crate) fn view(&self, now: Instant, dropped: u64) -> View {
        let refreshed = self.refreshed;
        View {
            who: self.who.clone(),
            context: self.context,
            map_id: self.map_id,
            cell: self.cell,
            life: self.life.at(now),
            characteristics: self.characteristics,
            pods: self.pods,
            kamas: self.kamas,
            around: self.around.clone(),
            fights: self.fights,
            fight: self.fight.view(),
            stale: Stale {
                map: dropped > refreshed.map,
                life: dropped > refreshed.life,
                pods: dropped > refreshed.pods,
                kamas: dropped > refreshed.kamas,
                inventory: dropped > refreshed.inventory,
                jobs: dropped > refreshed.jobs,
            },
            moves: self.moves,
            arrival: self.arrival,
            uses: self.uses,
            dialogs: self.dialogs.clone(),
            text: self.text.clone(),
            alterations: self.alterations.clone(),
            inventory: self.inventory.clone(),
            jobs: self.jobs.clone(),
            storage: self.storage.clone(),
        }
    }
}

#[cfg(test)]
mod tests;
