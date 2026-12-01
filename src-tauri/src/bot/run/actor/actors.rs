//! Every character's actor, by the character's id (step 4's R1b): the views of each game connection go to the actor of
//! the character chosen on it, and the player's commands to the actor of the character named. An actor lives as long
//! as the app, so a reconnection of the same character, on any connection, takes its run back (`docs/play.md`).

use std::collections::{BTreeMap, HashMap};
use std::sync::{Arc, Mutex, PoisonError};

use serde_json::Value;
use tokio::sync::{mpsc, watch};
use tokio::task::JoinHandle;

use super::{Command, Report, Status, spawn};
use crate::bot::run::Knows;
use crate::bot::run::Notice;
use crate::game::View;

/// Where each change of a character's status goes: the character's id, its status, what it does when it runs.
pub(crate) type Told = Arc<dyn Fn(i64, &Report) + Send + Sync>;

/// Where the texts a character's Notify nodes told go, those of one tick together: the character's id, the notices.
pub(crate) type Noticed = Arc<dyn Fn(i64, &[Notice]) + Send + Sync>;

/// Where each change of a character's run memory goes: the character's id, the blueprint's, the memory.
pub(crate) type Remembered = Arc<dyn Fn(i64, &str, &BTreeMap<String, Value>) + Send + Sync>;

/// How many commands may wait for an actor: the player's clicks, never many.
const WAITING: usize = 8;

/// The actor took no command: its queue full of the player's clicks, or its task ended.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
#[error("the character's actor takes no command now")]
pub(crate) struct Gone;

/// A character's actor at work.
struct Actor {
    commands: mpsc::Sender<Command>,
    views: watch::Sender<Option<View>>,
    // Kept so that the task is owned; it ends with its commands' sender.
    _task: JoinHandle<()>,
}

/// The actors of the characters seen or played since the app started.
pub(crate) struct Actors {
    runtime: tokio::runtime::Handle,
    knows: Arc<dyn Knows + Send + Sync>,
    told: Told,
    remembered: Remembered,
    noticed: Noticed,
    by_character: HashMap<i64, Actor>,
    /// The character chosen on each game connection.
    chosen: HashMap<u32, i64>,
    /// Each character's last status and what it did, for an interface opened after it was told.
    statuses: Arc<Mutex<HashMap<i64, Report>>>,
}

impl Actors {
    /// No actor yet; each one runs on `runtime`, asks `knows`, tells its report to `told`, its memory to
    /// `remembered` and its notices to `noticed`.
    pub(crate) fn new(
        runtime: tokio::runtime::Handle,
        knows: Arc<dyn Knows + Send + Sync>,
        told: Told,
        remembered: Remembered,
        noticed: Noticed,
    ) -> Self {
        Self {
            runtime,
            knows,
            told,
            remembered,
            noticed,
            by_character: HashMap::new(),
            chosen: HashMap::new(),
            statuses: Arc::default(),
        }
    }

    /// The view of game connection `connection` changed; `None` once it closed. The character chosen on it before,
    /// when another or none is now, is away.
    pub(crate) fn seen(&mut self, connection: u32, view: Option<&View>) {
        let now = view.and_then(|view| view.who.as_ref()).map(|who| who.id);
        let before = match now {
            Some(character) => self.chosen.insert(connection, character),
            None => self.chosen.remove(&connection),
        };
        // Away only when no other connection holds it: a reconnection's first view may come before the old one closes.
        if let Some(before) = before.filter(|before| Some(*before) != now)
            && !self.chosen.values().any(|character| *character == before)
            && let Some(actor) = self.by_character.get(&before)
        {
            actor.views.send_replace(None);
        }
        if let Some(character) = now {
            self.actor(character).views.send_replace(view.cloned());
        }
    }

    /// Gives the actor of `character` the player's `command`. Play makes one for a character not seen yet, away; Pause
    /// and Stop on a character with no actor have nothing to act on.
    pub(crate) fn command(&mut self, character: i64, command: Command) -> Result<(), Gone> {
        if !matches!(command, Command::Play(_)) && !self.by_character.contains_key(&character) {
            return Ok(());
        }
        self.actor(character).commands.try_send(command).map_err(|_| Gone)
    }

    /// Whether `character`'s run is under way or paused, as last told: Play then only resumes it.
    pub(crate) fn under_way(&self, character: i64) -> bool {
        let statuses = self.statuses.lock().unwrap_or_else(PoisonError::into_inner);
        matches!(
            statuses.get(&character).map(|report| &report.status),
            Some(Status::Running { .. } | Status::Paused)
        )
    }

    /// Each character's last status told, and what it did.
    pub(crate) fn statuses(&self) -> Vec<(i64, Report)> {
        let statuses = self.statuses.lock().unwrap_or_else(PoisonError::into_inner);
        statuses
            .iter()
            .map(|(character, report)| (*character, report.clone()))
            .collect()
    }

    fn actor(&mut self, character: i64) -> &Actor {
        self.by_character.entry(character).or_insert_with(|| {
            let (commands, received) = mpsc::channel(WAITING);
            let (views, viewed) = watch::channel(None);
            let told = Arc::clone(&self.told);
            let statuses = Arc::clone(&self.statuses);
            let remembered = Arc::clone(&self.remembered);
            let noticed = Arc::clone(&self.noticed);
            let tell = move |report: &Report| {
                statuses
                    .lock()
                    .unwrap_or_else(PoisonError::into_inner)
                    .insert(character, report.clone());
                told(character, report);
            };
            let remember = move |blueprint: &str, memory: &BTreeMap<String, Value>| {
                remembered(character, blueprint, memory);
            };
            let notice = move |notices: &[Notice]| noticed(character, notices);
            let task = spawn(
                &self.runtime,
                Arc::clone(&self.knows),
                received,
                viewed,
                tell,
                remember,
                notice,
            );
            Actor {
                commands,
                views,
                _task: task,
            }
        })
    }
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;
    use std::time::Duration;

    use super::*;
    use crate::bot::read;
    use crate::bot::run::Run;
    use crate::bot::run::actor::Waiting;
    use crate::bot::run::knows::Nothing;
    use crate::game::{Context, Who};

    /// On start → a wait of 40 minutes → Finish.
    fn waits() -> Box<Run> {
        let blueprint = read(
            r#"{"schema": 1, "id": "one", "name": "One", "version": 1, "graphs": [{"id": "events", "name": "Events",
  "nodes": [{"id": "start", "kind": "on_start"}, {"id": "it", "kind": "wait", "inputs": {"minutes": 40}},
            {"id": "end", "kind": "finish"}],
  "wires": [{"from": ["start", "then"], "to": ["it", "run"]}, {"from": ["it", "then"], "to": ["end", "run"]}]}]}"#,
        )
        .unwrap_or_else(|error| panic!("{error}"));
        let run = Run::new(&blueprint, &BTreeMap::new(), &BTreeMap::new());
        Box::new(run.unwrap_or_else(|error| panic!("{error:?}")))
    }

    fn of(character: i64) -> View {
        View {
            who: Some(Who {
                id: character,
                name: "Lyra".to_owned(),
                level: 42,
                breed: 9,
                sex: None,
            }),
            context: Some(Context::Roleplay),
            map_id: Some(1),
            ..View::default()
        }
    }

    const HERE: Status = Status::Running { waiting: None };
    const AWAY: Status = Status::Running {
        waiting: Some(Waiting::Away),
    };

    fn actors() -> (Actors, mpsc::UnboundedReceiver<(i64, Status)>) {
        let (tell, told) = mpsc::unbounded_channel();
        let telling: Told = Arc::new(move |character, report| {
            let _ = tell.send((character, report.status.clone()));
        });
        let actors = Actors::new(
            tokio::runtime::Handle::current(),
            Arc::new(Nothing),
            telling,
            Arc::new(|_, _, _| {}),
            Arc::new(|_, _| {}),
        );
        (actors, told)
    }

    /// The next change told, within a second of Tokio's clock.
    async fn next(told: &mut mpsc::UnboundedReceiver<(i64, Status)>) -> (i64, Status) {
        tokio::time::timeout(Duration::from_secs(1), told.recv())
            .await
            .ok()
            .flatten()
            .unwrap_or_else(|| panic!("nothing told"))
    }

    fn play(actors: &mut Actors, character: i64) {
        assert_eq!(actors.command(character, Command::Play(Some(waits()))), Ok(()));
    }

    #[tokio::test(start_paused = true)]
    async fn a_connections_character_gets_its_actor_and_plays() {
        let (mut actors, mut told) = actors();
        actors.seen(1, Some(&of(7)));
        assert_eq!(next(&mut told).await, (7, Status::Stopped));
        play(&mut actors, 7);
        assert_eq!(next(&mut told).await, (7, HERE));
        assert_eq!(
            actors
                .statuses()
                .into_iter()
                .map(|(character, report)| (character, report.status))
                .collect::<Vec<_>>(),
            [(7, HERE)]
        );
    }

    #[tokio::test(start_paused = true)]
    async fn a_connection_closed_leaves_its_character_away_and_another_takes_it_back() {
        let (mut actors, mut told) = actors();
        actors.seen(1, Some(&of(7)));
        play(&mut actors, 7);
        assert_eq!(next(&mut told).await, (7, Status::Stopped));
        assert_eq!(next(&mut told).await, (7, HERE));
        actors.seen(1, None);
        assert_eq!(next(&mut told).await, (7, AWAY));
        actors.seen(2, Some(&of(7)));
        assert_eq!(next(&mut told).await, (7, HERE), "the run is taken back");
    }

    #[tokio::test(start_paused = true)]
    async fn another_character_chosen_on_a_connection_leaves_the_first_away() {
        let (mut actors, mut told) = actors();
        actors.seen(1, Some(&of(7)));
        play(&mut actors, 7);
        assert_eq!(next(&mut told).await, (7, Status::Stopped));
        assert_eq!(next(&mut told).await, (7, HERE));
        actors.seen(1, Some(&of(8)));
        let mut changes = [next(&mut told).await, next(&mut told).await];
        changes.sort_by_key(|(character, _)| *character);
        assert_eq!(changes, [(7, AWAY), (8, Status::Stopped)]);
    }

    #[tokio::test(start_paused = true)]
    async fn a_connection_back_at_the_selection_no_longer_holds_its_character() {
        let (mut actors, mut told) = actors();
        actors.seen(1, Some(&of(7)));
        play(&mut actors, 7);
        assert_eq!(next(&mut told).await, (7, Status::Stopped));
        assert_eq!(next(&mut told).await, (7, HERE));
        actors.seen(1, Some(&View::default()));
        assert_eq!(next(&mut told).await, (7, AWAY), "back at the selection");
        actors.seen(2, Some(&of(7)));
        assert_eq!(next(&mut told).await, (7, HERE));
        // The first connection chooses another: the character, here on the second, stays so.
        actors.seen(1, Some(&of(8)));
        assert_eq!(next(&mut told).await, (8, Status::Stopped));
        let more = tokio::time::timeout(Duration::from_secs(1), told.recv()).await;
        assert!(more.is_err(), "{more:?}");
    }

    #[tokio::test(start_paused = true)]
    async fn an_old_connection_closing_after_the_reconnection_leaves_the_character_here() {
        let (mut actors, mut told) = actors();
        actors.seen(1, Some(&of(7)));
        play(&mut actors, 7);
        assert_eq!(next(&mut told).await, (7, Status::Stopped));
        assert_eq!(next(&mut told).await, (7, HERE));
        actors.seen(2, Some(&of(7)));
        actors.seen(1, None);
        let more = tokio::time::timeout(Duration::from_secs(1), told.recv()).await;
        assert!(more.is_err(), "still here: {more:?}");
        assert!(actors.under_way(7));
    }

    #[tokio::test(start_paused = true)]
    async fn pause_and_stop_make_no_actor_for_a_character_never_played() {
        let (mut actors, mut told) = actors();
        assert_eq!(actors.command(5, Command::Pause), Ok(()));
        assert_eq!(actors.command(5, Command::Stop), Ok(()));
        let nothing = tokio::time::timeout(Duration::from_secs(1), told.recv()).await;
        assert!(nothing.is_err(), "{nothing:?}");
        assert!(!actors.under_way(5));
    }

    #[tokio::test(start_paused = true)]
    async fn a_character_not_seen_yet_plays_away() {
        let (mut actors, mut told) = actors();
        play(&mut actors, 9);
        assert_eq!(next(&mut told).await, (9, Status::Stopped));
        assert_eq!(next(&mut told).await, (9, AWAY));
    }

    #[tokio::test(start_paused = true)]
    async fn a_runs_memory_is_told_with_its_character() {
        let (keep, mut kept) = mpsc::unbounded_channel();
        let remembered: Remembered = Arc::new(move |character, blueprint, memory| {
            let _ = keep.send((character, blueprint.to_owned(), memory.clone()));
        });
        let mut actors = Actors::new(
            tokio::runtime::Handle::current(),
            Arc::new(Nothing),
            Arc::new(|_, _| {}),
            remembered,
            Arc::new(|_, _| {}),
        );
        actors.seen(1, Some(&of(7)));
        let blueprint = read(
            r#"{"schema": 1, "id": "count", "name": "Count", "version": 1,
  "variables": [{"id": "n", "name": "N", "type": "number", "default": 0, "memory": true}],
  "graphs": [{"id": "events", "name": "Events",
  "nodes": [{"id": "start", "kind": "on_start"}, {"id": "set", "set": "n", "inputs": {"value": 1}},
            {"id": "it", "kind": "wait", "inputs": {"minutes": 40}}],
  "wires": [{"from": ["start", "then"], "to": ["set", "run"]}, {"from": ["set", "then"], "to": ["it", "run"]}]}]}"#,
        )
        .unwrap_or_else(|error| panic!("{error}"));
        let run = Run::new(&blueprint, &BTreeMap::new(), &BTreeMap::new()).unwrap_or_else(|error| panic!("{error:?}"));
        assert_eq!(actors.command(7, Command::Play(Some(Box::new(run)))), Ok(()));
        let told = tokio::time::timeout(Duration::from_secs(1), kept.recv()).await;
        let memory = BTreeMap::from([("n".to_owned(), serde_json::json!(1))]);
        assert_eq!(told.ok().flatten(), Some((7, "count".to_owned(), memory)));
    }

    #[tokio::test(start_paused = true)]
    async fn a_view_before_the_selection_makes_no_actor() {
        let (mut actors, mut told) = actors();
        actors.seen(1, Some(&View::default()));
        actors.seen(1, None);
        let nothing = tokio::time::timeout(Duration::from_secs(1), told.recv()).await;
        assert!(nothing.is_err(), "{nothing:?}");
    }
}
