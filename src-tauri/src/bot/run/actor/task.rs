//! The actor as a Tokio task (`.claude/rules/rust.md`: one task per long-lived actor, fed by channels): it takes the
//! player's commands and the character's views, ticks at the run's wake, and tells each change of its status.

use std::collections::BTreeMap;
use std::sync::Arc;

use serde_json::Value;

use tokio::sync::{mpsc, watch};
use tokio::task::JoinHandle;
use tokio::time::Instant;

use super::{Actor, Command, Report};
use crate::bot::run::Knows;
use crate::bot::run::Notice;
use crate::game::View;

/// The shortest sleep between two ticks.
const SOONEST: std::time::Duration = std::time::Duration::from_millis(1);

/// Runs a character's actor on `runtime` until its commands' sender is dropped, which is how it is cancelled. Its views
/// come from `views`, `None` while the character is away; each change of its status goes to `told`, the first one
/// included, with what it does when it runs and its blueprint; each change of its run's memory to `remembered`, with the
/// blueprint's id; and each text its Notify nodes told to `noticed`.
pub(crate) fn spawn(
    runtime: &tokio::runtime::Handle,
    knows: Arc<dyn Knows + Send + Sync>,
    mut commands: mpsc::Receiver<Command>,
    mut views: watch::Receiver<Option<View>>,
    mut told: impl FnMut(&Report) + Send + 'static,
    mut remembered: impl FnMut(&str, &BTreeMap<String, Value>) + Send + 'static,
    mut noticed: impl FnMut(&[Notice]) + Send + 'static,
) -> JoinHandle<()> {
    runtime.spawn(async move {
        let mut actor = Actor::default();
        let mut said = actor.report();
        told(&said);
        let mut watching = true;
        actor.seen(views.borrow_and_update().clone(), &*knows, now());
        loop {
            let wake = actor.wake();
            tokio::select! {
                command = commands.recv() => match command {
                    Some(command) => actor.command(command, &*knows, now()),
                    None => break,
                },
                changed = views.changed(), if watching => {
                    // The views' sender gone, the character is away for good.
                    let view = if changed.is_ok() { views.borrow_and_update().clone() } else { None };
                    watching = changed.is_ok();
                    actor.seen(view, &*knows, now());
                }
                () = sleep(wake) => actor.tick(&*knows, now()),
            }
            if let Some((blueprint, memory)) = actor.remembered() {
                remembered(&blueprint, &memory);
            }
            // The notices of one tick together: a Notify in a fast loop tells them in one go, not one each.
            let told_now = actor.notices();
            if !told_now.is_empty() {
                noticed(&told_now);
            }
            let now = actor.report();
            if now != said {
                told(&now);
                said = now;
            }
        }
    })
}

/// Now on Tokio's clock, which tests pause and advance.
fn now() -> std::time::Instant {
    Instant::now().into_std()
}

/// Until `wake`, or for ever; at least a millisecond, so that a wake that did not move on can never spin the task.
async fn sleep(wake: Option<std::time::Instant>) {
    match wake {
        Some(at) => tokio::time::sleep_until(Instant::from_std(at).max(Instant::now() + SOONEST)).await,
        None => std::future::pending().await,
    }
}
