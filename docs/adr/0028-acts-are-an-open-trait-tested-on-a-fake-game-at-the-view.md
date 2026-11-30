# 0028. Acts are an open trait, each family's deadlines in its own table, tested on a fake game at the view

- Status: accepted
- Date: 2026-11-30
- Decided by: the owner
- Amends: 0021 (its one table of deadlines)

## Context

`next` splits into four workstreams (ADR 0027). The game writes the map, NPC and storage acts; fights write their own
(cast, move in a fight, join); the bot's runtime drives them all, and the bot and fights must test their actions
before the game's real acts exist. ADR 0021 fixed an act's shape (`start(view, now)`, `poll(view, now)`, its typed
outcomes) and one table for every deadline, which every workstream would then edit.

## Decision

- **An open trait**, `game::act::Act`: its name, what it waits for, its deadline, `start` and `poll`, and a refusal
  type of its own. Each workstream writes its acts in its own folders.
- **Each family's deadlines in its own table**, each value citing its measure: the game's in `game::act`, the fights'
  in `fight`.
- **`Running` owns the deadline**: a wait past it becomes no answer, counted from the last request sent, so no act
  reads its own clock. An act may send none at its start (already done) and further requests of its own
  (`Poll::Send`), at most 32, past which it ends with no answer: a re-send without end would wait for ever.
- **The runtime holds acts erased** (`AnyAct`): a refusal keeps its act's name, its words and its type (`Refused`).
- **A fake game at the view** (`game::act::fake::FakeGame`, test only): a `View` on a fixed clock and a script per
  request, answered after a delay, refused as the protocol would show it, or silent, with changes the game makes alone
  (a fight, the player). The fake game over the relay's streams (step 4's F10) comes later, scripted alike.

## Rejected

- One closed enum of acts and refusals in `game`: fights would edit the game's files for each of their acts.
- Async functions per act: rejected by ADR 0021 already, a suspended future cannot be kept, shown or resumed.
- A fake game over the relay only: the bot and fights would wait for F10 before their first test.
- Acts faked whole (an outcome given, no view): nothing would check that an action reads the view.

## Consequences

The bot and fights test their actions on `FakeGame` from their first PR. Review refuses an act that reads its own
clock for its deadline, a deadline without its measure, and an act whose refusals are not typed.
