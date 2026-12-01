# Now: the bot (runtime, harvest, bank)

_Updated 2026-12-01._ Only this workstream's sessions edit this page (ADR 0027); [docs/now.md](../now.md) is the index.
Under 150 lines (`bun run rules`). Its checklists are named `bot-…`; at most two open before a new feature PR.

Owns `src-tauri/src/bot/run` (but `run/kinds/fight/`), `bot/places`, the actions' nodes (`bot/catalogue/actions.rs`),
the runs' storage, `ipc/bot/`, `src/characters/run/` and `src/run/`. Tests its actions on the fake game
(`game::act::fake`, ADR 0028) until the game's acts are real.

## The state

The runtime runs on the captures (ADR 0017); step 4's first slice, R1 to R9, waits on the game's typed acts.
B11's inventory policy is written (`bot/run/kinds/actions/inventory.rs`): equipment never banked, the bank's refusals
never sent, judged by pods. `DepositAllBut` still fails until it reads the inventory (the game's F4), the storage acts
(R8) and the items' weights and binding (data format 7).
B7's progress guard is in the runtime: Harvest until and Hunt until fail after 15 minutes without their pods rising;
the travels' goals (a map closer) come with R3 and R9's paths. The owner settled B6 (a finished or blocked run
notifies, stays blocked) and B8 (calm at Play and Stop) on 2026-11-30 ([bot.md](../bot.md#the-runtime)); they land
with R1 and R2.
R1 is in two (the owner, 2026-11-30): R1a, the actor per character with the watchdog, Play, Pause and Stop
(`bot/run/actor/`, merged); R1b, `ipc/bot/`'s commands and `RunChanged`, the actors fed each connection's views
through one line in the game's `follow`. Play needs a blueprint chosen; a run keeps its copy until Stop. Left for
later (the owner, 2026-12-01): what a run knows from the data and the zones with R3. A run's memory is kept per
blueprint in `runs/<key>.json`, written within 5 s of each change.
R2 gives the tab Play, Pause and Stop as its actions, the run's line under the name and a dot in the Characters view
(`src/run/`; the owner's mock-up of 2026-12-01, variant A); R2b adds B6's notification, sent by the front end at
each run turning finished or blocked, and its setting in View, on by default (the owner, 2026-12-01).

B9 is three PRs (the owner, 2026-12-01): B9a, the status line's second line (merged); B9b, the History, its journal
on disk (7 days, 250 MB; states, nodes and Notify texts; merged) then its view in the panel, tabs added to the panel
(B9b2, merged); B9c, a bug report saved from the History's header, a versioned JSON with the last 24 hours, the app,
the system and the blueprint played (the owner, 2026-12-01: no capture, no message yet).

## Next

- R1 to R9: Récolte automatique playing on Windows; its measure, a 30-minute loop unblocked.
- (26) events at run time: priorities, modes, thresholds, settings at safe points, When, Every, At, Trigger; an event
  cutting a long action at its next inner step (ADR 0020).
- The catalogue's slices ([bot.md](../bot.md#the-catalogue-complete-2026-11-23)): 4·Play (History, debugger),
  4·Travel, 5·Récolte (and the five profession blueprints).
- Travel and tours quicker and never blocked, better than `main`'s (the owner, 2026-12-01). The game owns the paths
  and the walk acts ([now/game.md](game.md)); the bot owns travel (4·Travel), `bot/places` and the tours' planning.
  1. `main`'s blockages, from its decisions: travel failing and the recovery ladder (D517, D518), the bounded
     restart (D519), maps shut or with no way out kept out of tours (D571, D581), rotation to the nearest zone
     (D506, D587, D588), the zaap only when it saves 5 maps (D167, D405), harvest on the maps crossed but never on
     the way to the bank (D439), the bank's trip (D251, D517), the mine toured 58 times (D488). Their causes: the
     graph's data, a walk refused or held misread, a map change landing elsewhere, the same thing retried, no
     measure of progress, failures remembered with the wrong scope, budgets and final failures, a planner that
     costs no time.
  2. Travel's three rules: always bounded, its waits with deadlines and the watchdog over it (ADR 0022); it measures
     its progress toward the goal (B7), and a journey no longer coming closer changes its path, never redoes the
     same; what it remembers of a failure declares its scope (this journey, this tour, this run, until the level).
  3. A tour planner one can check: tested on the simulator (B10) with its measures, maps crossed, time lost,
     waits, and thresholds in CI so that a regression shows.

## From `main`

- D592: hunting, harvest and dungeons keep unworn equipment out of the bank, on by default, and a group's followers
  keep theirs too. `next`'s B11 makes it a rule with no setting (`bot/run/kinds/actions/inventory.rs`); the followers'
  exchange will read the same policy.

## Open checklists

- [Run controls](../checklists/bot-run-controls.md): open, R1, R2 and R2b, Play, Pause and Stop on the tab, the
  watchdog, the notification.
