//! The actor on a fixed clock, then as a task on Tokio's paused clock: Play, Pause and Stop, the watchdog, a character
//! away or fighting.

use std::collections::BTreeMap;
use std::sync::Arc;
use std::time::{Duration, Instant};

use tokio::sync::{mpsc, watch};

use super::*;
use crate::bot::read;
use crate::bot::run::knows::Nothing;
use crate::bot::run::{Notice, Reason, Run};
use crate::game::{Context, Fights, View, Who};

/// On start → `it` of `kind` → Finish.
fn run(kind: &str, inputs: &str) -> Box<Run> {
    let blueprint = read(&format!(
        r#"{{"schema": 1, "id": "one", "name": "One", "version": 1, "graphs": [{{"id": "events", "name": "Events",
  "nodes": [{{"id": "start", "kind": "on_start"}}, {{"id": "it", "kind": "{kind}", "inputs": {inputs}}},
            {{"id": "end", "kind": "finish"}}],
  "wires": [{{"from": ["start", "then"], "to": ["it", "run"]}}, {{"from": ["it", "then"], "to": ["end", "run"]}}]}}]}}"#
    ))
    .unwrap_or_else(|error| panic!("{error}"));
    let run = Run::new(&blueprint, &BTreeMap::new(), &BTreeMap::new()).unwrap_or_else(|error| panic!("{error:?}"));
    Box::new(run)
}

/// A wait of `minutes`.
fn waits(minutes: u32) -> Box<Run> {
    run("wait", &format!(r#"{{"minutes": {minutes}}}"#))
}

/// Ends at once.
fn quick() -> Box<Run> {
    waits(0)
}

fn here() -> View {
    View {
        who: Some(Who {
            id: 7,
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

fn fighting() -> View {
    View {
        context: Some(Context::Fight),
        ..here()
    }
}

/// Just before the watchdog.
const ALMOST: Duration = Duration::from_millis(10 * 60 * 1000 - 1);

const RUNNING: Status = Status::Running { waiting: None };

fn reason(actor: &Actor) -> Option<(Reason, String)> {
    match actor.status() {
        Status::Blocked(blocked) => Some((blocked.reason, blocked.node)),
        _ => None,
    }
}

/// An actor whose character is here, playing `run` at `at`.
fn playing(run: Box<Run>, at: Instant) -> Actor {
    let mut actor = Actor::default();
    actor.seen(Some(here()), &Nothing, at);
    actor.command(Command::Play(Some(run)), &Nothing, at);
    actor
}

#[test]
fn a_run_that_sends_nothing_for_10_minutes_blocks_its_own_waits_included() {
    let at = Instant::now();
    let mut actor = playing(waits(40), at);
    assert_eq!(actor.status(), RUNNING);
    assert_eq!(
        actor.wake(),
        Some(at + WATCHDOG),
        "the watchdog comes before the wait's 40 minutes"
    );
    actor.tick(&Nothing, at + ALMOST);
    assert_eq!(actor.status(), RUNNING);
    actor.tick(&Nothing, at + WATCHDOG);
    assert_eq!(reason(&actor), Some((Reason::NothingSent, "it".to_owned())));
    assert_eq!(actor.wake(), None, "a blocked run waits on nothing");
}

#[test]
fn a_request_sent_counts_the_10_minutes_again() {
    let at = Instant::now();
    let mut actor = playing(waits(40), at);
    let later = at + Duration::from_mins(5);
    actor.sent(later);
    assert_eq!(actor.wake(), Some(later + WATCHDOG));
    actor.tick(&Nothing, at + WATCHDOG);
    assert_eq!(actor.status(), RUNNING);
}

#[test]
fn after_a_request_the_watchdog_blocks_10_minutes_after_it() {
    let at = Instant::now();
    let mut actor = playing(waits(40), at);
    let later = at + Duration::from_mins(5);
    actor.sent(later);
    actor.tick(&Nothing, later + ALMOST);
    assert_eq!(actor.status(), RUNNING);
    actor.tick(&Nothing, later + WATCHDOG);
    assert_eq!(reason(&actor).map(|(reason, _)| reason), Some(Reason::NothingSent));
}

#[test]
fn a_request_while_paused_or_away_starts_no_watchdog() {
    let at = Instant::now();
    let mut actor = playing(waits(40), at);
    actor.command(Command::Pause, &Nothing, at);
    actor.sent(at + Duration::from_mins(1));
    assert_eq!(actor.wake(), None, "paused");
    let mut away = Actor::default();
    away.command(Command::Play(Some(waits(40))), &Nothing, at);
    away.sent(at + Duration::from_mins(1));
    assert_eq!(away.wake(), None, "away");
}

#[test]
fn a_view_with_no_character_chosen_is_away() {
    let at = Instant::now();
    let mut actor = Actor::default();
    let selecting = View { who: None, ..here() };
    actor.seen(Some(selecting), &Nothing, at);
    actor.command(Command::Play(Some(quick())), &Nothing, at);
    assert_eq!(
        actor.status(),
        Status::Running {
            waiting: Some(Waiting::Away)
        }
    );
    assert_eq!(actor.wake(), None);
    actor.seen(Some(here()), &Nothing, at + Duration::from_secs(5));
    assert_eq!(actor.status(), Status::Finished);
}

#[test]
fn a_shorter_wait_wakes_before_the_watchdog_and_ends() {
    let at = Instant::now();
    let mut actor = playing(waits(2), at);
    assert_eq!(actor.wake(), Some(at + Duration::from_mins(2)));
    actor.tick(&Nothing, at + Duration::from_mins(2));
    assert_eq!(actor.status(), Status::Finished);
    assert_eq!(actor.wake(), None);
}

#[test]
fn away_the_run_waits_without_watchdog_and_counts_again_once_back() {
    let at = Instant::now();
    let mut actor = playing(waits(40), at);
    actor.seen(None, &Nothing, at + Duration::from_mins(1));
    assert_eq!(
        actor.status(),
        Status::Running {
            waiting: Some(Waiting::Away)
        }
    );
    assert_eq!(actor.wake(), None);
    let back = at + Duration::from_mins(30);
    actor.seen(Some(here()), &Nothing, back);
    assert_eq!(actor.status(), RUNNING);
    assert_eq!(
        actor.wake(),
        Some(back + WATCHDOG),
        "the watchdog starts again from the return"
    );
}

#[test]
fn a_fight_has_no_watchdog_and_its_end_starts_it_again() {
    let at = Instant::now();
    let mut actor = playing(waits(40), at);
    actor.seen(Some(fighting()), &Nothing, at + Duration::from_mins(9));
    assert_eq!(
        actor.status(),
        Status::Running {
            waiting: Some(Waiting::Fight)
        }
    );
    assert_eq!(actor.wake(), None);
    let ended = at + Duration::from_mins(25);
    actor.seen(Some(here()), &Nothing, ended);
    assert_eq!(actor.status(), RUNNING);
    assert_eq!(actor.wake(), Some(ended + WATCHDOG));
}

#[test]
fn play_in_a_fight_waits_for_its_end() {
    let at = Instant::now();
    let mut actor = Actor::default();
    actor.seen(Some(fighting()), &Nothing, at);
    actor.command(Command::Play(Some(quick())), &Nothing, at);
    assert_eq!(
        actor.status(),
        Status::Running {
            waiting: Some(Waiting::Fight)
        }
    );
    actor.seen(Some(here()), &Nothing, at + Duration::from_secs(90));
    assert_eq!(actor.status(), Status::Finished);
}

#[test]
fn a_fight_lost_blocks_the_run_once_it_ends() {
    let at = Instant::now();
    let mut actor = playing(waits(40), at);
    actor.seen(Some(fighting()), &Nothing, at);
    let lost = View {
        fights: Fights { won: 0, lost: 1 },
        ..here()
    };
    actor.seen(Some(lost), &Nothing, at + Duration::from_mins(1));
    assert_eq!(reason(&actor).map(|(reason, _)| reason), Some(Reason::Died));
}

#[test]
fn pause_has_no_watchdog_and_play_resumes_the_same_run() {
    let at = Instant::now();
    let mut actor = playing(waits(40), at);
    actor.command(Command::Pause, &Nothing, at + Duration::from_mins(1));
    assert_eq!((actor.status(), actor.wake()), (Status::Paused, None));
    // A fresh run that would end at once is left aside: the paused one keeps its copy until Stop.
    let resumed = at + Duration::from_mins(20);
    actor.command(Command::Play(Some(quick())), &Nothing, resumed);
    assert_eq!(actor.status(), RUNNING);
    assert_eq!(actor.wake(), Some(resumed + WATCHDOG));
}

#[test]
fn play_with_no_run_given_resumes_but_starts_nothing() {
    let at = Instant::now();
    let mut actor = playing(waits(40), at);
    actor.command(Command::Pause, &Nothing, at);
    actor.command(Command::Play(None), &Nothing, at);
    assert_eq!(actor.status(), RUNNING, "resumed");
    actor.command(Command::Stop, &Nothing, at);
    actor.command(Command::Play(None), &Nothing, at);
    assert_eq!(actor.status(), Status::Stopped, "nothing to start");
}

#[test]
fn play_while_running_keeps_the_run_under_way() {
    let at = Instant::now();
    let mut actor = playing(waits(40), at);
    actor.command(Command::Play(Some(quick())), &Nothing, at + Duration::from_mins(1));
    assert_eq!(actor.status(), RUNNING);
}

#[test]
fn stop_ends_the_run_and_play_starts_a_fresh_one() {
    let at = Instant::now();
    let mut actor = playing(waits(40), at);
    actor.command(Command::Stop, &Nothing, at);
    assert_eq!((actor.status(), actor.wake()), (Status::Stopped, None));
    actor.command(Command::Play(Some(quick())), &Nothing, at);
    assert_eq!(actor.status(), Status::Finished);
}

#[test]
fn play_after_a_finished_or_blocked_run_starts_a_fresh_one() {
    let at = Instant::now();
    let mut actor = playing(quick(), at);
    assert_eq!(actor.status(), Status::Finished);
    actor.command(Command::Play(Some(waits(40))), &Nothing, at);
    assert_eq!(actor.status(), RUNNING);
    actor.tick(&Nothing, at + WATCHDOG);
    assert!(reason(&actor).is_some());
    actor.command(Command::Play(Some(waits(40))), &Nothing, at + WATCHDOG);
    assert_eq!(actor.status(), RUNNING);
}

/// A memory variable `n`, set to 1 on start, then a wait of 40 minutes.
fn counting() -> Box<Run> {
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
    Box::new(run)
}

#[test]
fn the_memory_is_told_once_per_change_with_its_blueprint() {
    let at = Instant::now();
    let mut actor = playing(counting(), at);
    let memory = BTreeMap::from([("n".to_owned(), serde_json::json!(1))]);
    assert_eq!(actor.remembered(), Some(("count".to_owned(), memory)));
    assert_eq!(actor.remembered(), None, "told once");
    actor.tick(&Nothing, at + Duration::from_mins(1));
    assert_eq!(actor.remembered(), None, "nothing changed");
    assert_eq!(Actor::default().remembered(), None, "no run");
}

#[test]
fn a_running_run_says_its_node_since_when_and_until_when() {
    let at = Instant::now();
    let mut actor = playing(waits(40), at);
    let doing = actor.doing();
    assert_eq!(
        doing
            .as_ref()
            .map(|it| (it.blueprint.as_str(), it.graph.as_str(), it.node.as_str())),
        Some(("one", "events", "it"))
    );
    assert_eq!(
        doing.as_ref().map(|it| (it.since, it.until)),
        Some((at, Some(at + Duration::from_mins(40))))
    );
    actor.tick(&Nothing, at + Duration::from_mins(3));
    assert_eq!(
        actor.doing().map(|it| it.since),
        Some(at),
        "the same node keeps its time"
    );
}

#[test]
fn a_run_paused_away_or_fighting_says_no_node_and_counts_it_again_after() {
    let at = Instant::now();
    let mut actor = playing(waits(40), at);
    actor.command(Command::Pause, &Nothing, at + Duration::from_mins(1));
    assert_eq!(actor.doing(), None, "paused");
    let resumed = at + Duration::from_mins(2);
    actor.command(Command::Play(None), &Nothing, resumed);
    assert_eq!(
        actor.doing().map(|it| it.since),
        Some(resumed),
        "its node starts over at Play"
    );
    actor.seen(Some(fighting()), &Nothing, at + Duration::from_mins(3));
    assert_eq!(actor.doing(), None, "fighting");
    let after = at + Duration::from_mins(5);
    actor.seen(Some(here()), &Nothing, after);
    assert_eq!(actor.doing().map(|it| it.since), Some(after));
    actor.command(Command::Stop, &Nothing, after);
    assert_eq!(actor.doing(), None, "stopped");
}

/// A run of the blueprint `text`, written as its file.
fn of(text: &str) -> Box<Run> {
    let blueprint = read(text).unwrap_or_else(|error| panic!("{error}"));
    let run = Run::new(&blueprint, &BTreeMap::new(), &BTreeMap::new()).unwrap_or_else(|error| panic!("{error:?}"));
    Box::new(run)
}

#[test]
fn the_flow_reaching_another_node_or_the_same_again_starts_its_time_again() {
    let at = Instant::now();
    // Repeat 2 → a wait of 1 minute, then a wait of 40.
    let mut actor = playing(
        of(
            r#"{"schema": 2, "id": "two", "name": "Two", "version": 1, "graphs": [{"id": "events", "name": "Events",
  "nodes": [{"id": "start", "kind": "on_start"}, {"id": "rep", "kind": "repeat", "inputs": {"times": 2}},
            {"id": "w", "kind": "wait", "inputs": {"duration": 60}}, {"id": "long", "kind": "wait", "inputs": {"duration": 2400}}],
  "wires": [{"from": ["start", "then"], "to": ["rep", "run"]}, {"from": ["rep", "body"], "to": ["w", "run"]},
            {"from": ["rep", "completed"], "to": ["long", "run"]}]}]}"#,
        ),
        at,
    );
    let once = at + Duration::from_mins(1);
    actor.tick(&Nothing, once);
    let again = actor.doing();
    assert_eq!(
        again.as_ref().map(|it| (it.node.as_str(), it.since)),
        Some(("w", once)),
        "the same node again"
    );
    assert_eq!(again.and_then(|it| it.until), Some(once + Duration::from_mins(1)));
    let twice = once + Duration::from_mins(1);
    actor.tick(&Nothing, twice);
    assert_eq!(
        actor.doing().map(|it| (it.node, it.since)),
        Some(("long".to_owned(), twice)),
        "another node"
    );
}

#[test]
fn a_node_in_a_function_says_its_function_graph() {
    let at = Instant::now();
    let actor = playing(
        of(r#"{"schema": 2, "id": "fn", "name": "Fn", "version": 1, "graphs": [
  {"id": "events", "name": "Events", "nodes": [{"id": "start", "kind": "on_start"}, {"id": "c", "call": "f"}],
   "wires": [{"from": ["start", "then"], "to": ["c", "run"]}]},
  {"id": "f", "name": "F", "function": {},
   "nodes": [{"id": "in", "kind": "entry"}, {"id": "w", "kind": "wait", "inputs": {"duration": 2400}}],
   "wires": [{"from": ["in", "then"], "to": ["w", "run"]}]}]}"#),
        at,
    );
    assert_eq!(
        actor.doing().map(|it| (it.graph, it.node)),
        Some(("f".to_owned(), "w".to_owned()))
    );
}

#[test]
fn a_wait_until_with_no_longest_says_no_end_and_away_says_no_node() {
    let at = Instant::now();
    let mut actor = playing(
        of(
            r#"{"schema": 2, "id": "until", "name": "Until", "version": 1, "graphs": [{"id": "events", "name": "Events",
  "nodes": [{"id": "start", "kind": "on_start"}, {"id": "u", "kind": "wait_until", "inputs": {"longest": 0, "condition": false}}],
  "wires": [{"from": ["start", "then"], "to": ["u", "run"]}]}]}"#,
        ),
        at,
    );
    let doing = actor.doing();
    assert_eq!(doing.as_ref().map(|it| (it.node.as_str(), it.until)), Some(("u", None)));
    actor.tick(&Nothing, at + Duration::from_secs(1));
    assert_eq!(actor.doing(), doing, "its next poll changes nothing said");
    actor.seen(None, &Nothing, at + Duration::from_secs(2));
    assert_eq!(actor.doing(), None, "away");
}

/// Notify "hello" on start, then a wait of 40 minutes.
fn notifying() -> Box<Run> {
    of(
        r#"{"schema": 2, "id": "say", "name": "Say", "version": 1, "graphs": [{"id": "events", "name": "Events",
  "nodes": [{"id": "start", "kind": "on_start"}, {"id": "n", "kind": "notify", "inputs": {"text": "hello"}},
            {"id": "w", "kind": "wait", "inputs": {"duration": 2400}}],
  "wires": [{"from": ["start", "then"], "to": ["n", "run"]}, {"from": ["n", "done"], "to": ["w", "run"]}]}]}"#,
    )
}

#[test]
fn a_notify_s_text_is_taken_once_and_the_report_names_the_run_s_blueprint() {
    let at = Instant::now();
    let mut actor = playing(notifying(), at);
    let told: Vec<_> = actor.notices().into_iter().map(|notice| notice.text).collect();
    assert_eq!(told, ["hello"]);
    assert_eq!(actor.notices(), [], "taken once");
    assert_eq!(actor.report().blueprint.as_deref(), Some("say"));
    actor.command(Command::Stop, &Nothing, at);
    assert_eq!(actor.report().blueprint, None, "no run, no blueprint");
}

#[test]
fn pause_and_stop_without_a_run_do_nothing() {
    let mut actor = Actor::default();
    actor.command(Command::Pause, &Nothing, Instant::now());
    actor.command(Command::Stop, &Nothing, Instant::now());
    assert_eq!((actor.status(), actor.wake()), (Status::Stopped, None));
}

/// Sends Play, within a second of Tokio's clock.
async fn play(commands: &mpsc::Sender<Command>, run: Box<Run>) {
    let sent = tokio::time::timeout(Duration::from_secs(1), commands.send(Command::Play(Some(run)))).await;
    assert!(matches!(sent, Ok(Ok(()))), "the actor takes its commands");
}

/// The statuses the task told, received within a second of Tokio's clock each.
async fn next(told: &mut mpsc::UnboundedReceiver<Status>) -> Status {
    tokio::time::timeout(Duration::from_secs(1), told.recv())
        .await
        .ok()
        .flatten()
        .unwrap_or_else(|| panic!("no status told"))
}

#[tokio::test(start_paused = true)]
async fn the_task_tells_each_change_and_blocks_after_10_quiet_minutes() {
    let (commands, receiver) = mpsc::channel(4);
    let (views, viewed) = watch::channel(None);
    let (tell, mut told) = mpsc::unbounded_channel();
    let task = spawn(
        &tokio::runtime::Handle::current(),
        Arc::new(Nothing),
        receiver,
        viewed,
        move |report: &Report| {
            let _ = tell.send(report.status.clone());
        },
        |_: &str, _: &BTreeMap<String, serde_json::Value>| {},
        |_: &[Notice]| {},
    );
    assert_eq!(next(&mut told).await, Status::Stopped);

    play(&commands, waits(40)).await;
    assert_eq!(
        next(&mut told).await,
        Status::Running {
            waiting: Some(Waiting::Away)
        }
    );
    views.send_replace(Some(here()));
    assert_eq!(next(&mut told).await, RUNNING);

    tokio::time::advance(WATCHDOG).await;
    let blocked = tokio::time::timeout(Duration::from_secs(1), told.recv()).await;
    assert!(
        matches!(blocked, Ok(Some(Status::Blocked(ref it))) if it.reason == Reason::NothingSent),
        "{blocked:?}"
    );

    drop(commands);
    let ended = tokio::time::timeout(Duration::from_secs(1), task).await;
    assert!(matches!(ended, Ok(Ok(()))), "the task ends with its commands");
}

#[tokio::test(start_paused = true)]
async fn the_task_reads_the_character_away_once_its_views_end() {
    let (commands, receiver) = mpsc::channel(4);
    let (views, viewed) = watch::channel(Some(here()));
    let (tell, mut told) = mpsc::unbounded_channel();
    let _task = spawn(
        &tokio::runtime::Handle::current(),
        Arc::new(Nothing),
        receiver,
        viewed,
        move |report: &Report| {
            let _ = tell.send(report.status.clone());
        },
        |_: &str, _: &BTreeMap<String, serde_json::Value>| {},
        |_: &[Notice]| {},
    );
    assert_eq!(next(&mut told).await, Status::Stopped);
    play(&commands, waits(40)).await;
    assert_eq!(next(&mut told).await, RUNNING);
    drop(views);
    assert_eq!(
        next(&mut told).await,
        Status::Running {
            waiting: Some(Waiting::Away)
        }
    );
}

#[tokio::test(start_paused = true)]
async fn the_task_tells_each_memory_change_with_its_blueprint() {
    let (commands, receiver) = mpsc::channel(4);
    let (_views, viewed) = watch::channel(Some(here()));
    let (keep, mut kept) = mpsc::unbounded_channel();
    let _task = spawn(
        &tokio::runtime::Handle::current(),
        Arc::new(Nothing),
        receiver,
        viewed,
        |_: &Report| {},
        move |blueprint: &str, memory: &BTreeMap<String, serde_json::Value>| {
            let _ = keep.send((blueprint.to_owned(), memory.clone()));
        },
        |_: &[Notice]| {},
    );
    let sent = tokio::time::timeout(Duration::from_secs(1), commands.send(Command::Play(Some(counting())))).await;
    assert!(matches!(sent, Ok(Ok(()))));
    let told = tokio::time::timeout(Duration::from_secs(1), kept.recv()).await;
    let memory = BTreeMap::from([("n".to_owned(), serde_json::json!(1))]);
    assert_eq!(told.ok().flatten(), Some(("count".to_owned(), memory)));
    let more = tokio::time::timeout(Duration::from_secs(1), kept.recv()).await;
    assert!(more.is_err(), "told once: {more:?}");
}

#[tokio::test(start_paused = true)]
async fn the_task_tells_what_the_run_does_with_its_status_and_only_when_it_changes() {
    let (commands, receiver) = mpsc::channel(4);
    let (_views, viewed) = watch::channel(Some(here()));
    let (tell, mut told) = mpsc::unbounded_channel();
    let _task = spawn(
        &tokio::runtime::Handle::current(),
        Arc::new(Nothing),
        receiver,
        viewed,
        move |report: &Report| {
            let _ = tell.send((report.status.clone(), report.doing.as_ref().map(|it| it.node.clone())));
        },
        |_: &str, _: &BTreeMap<String, serde_json::Value>| {},
        |_: &[Notice]| {},
    );
    let first = tokio::time::timeout(Duration::from_secs(1), told.recv()).await;
    assert_eq!(first.ok().flatten(), Some((Status::Stopped, None)));
    let sent = tokio::time::timeout(Duration::from_secs(1), commands.send(Command::Play(Some(waits(40))))).await;
    assert!(matches!(sent, Ok(Ok(()))));
    let running = tokio::time::timeout(Duration::from_secs(1), told.recv()).await;
    assert_eq!(running.ok().flatten(), Some((RUNNING, Some("it".to_owned()))));
    let more = tokio::time::timeout(Duration::from_secs(1), told.recv()).await;
    assert!(more.is_err(), "nothing changed: {more:?}");
}

#[tokio::test(start_paused = true)]
async fn the_task_hands_each_notice_on() {
    let (commands, receiver) = mpsc::channel(4);
    let (_views, viewed) = watch::channel(Some(here()));
    let (keep, mut kept) = mpsc::unbounded_channel();
    let _task = spawn(
        &tokio::runtime::Handle::current(),
        Arc::new(Nothing),
        receiver,
        viewed,
        |_: &Report| {},
        |_: &str, _: &BTreeMap<String, serde_json::Value>| {},
        move |notices: &[Notice]| {
            let _ = keep.send(notices.iter().map(|notice| notice.text.clone()).collect::<Vec<_>>());
        },
    );
    let sent = tokio::time::timeout(Duration::from_secs(1), commands.send(Command::Play(Some(notifying())))).await;
    assert!(matches!(sent, Ok(Ok(()))));
    let told = tokio::time::timeout(Duration::from_secs(1), kept.recv()).await;
    assert_eq!(told.ok().flatten(), Some(vec!["hello".to_owned()]));
}
