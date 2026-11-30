# Now: the bot (runtime, harvest, bank)

_Updated 2026-11-30._ Only this workstream's sessions edit this page (ADR 0027); [docs/now.md](../now.md) is the index.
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
R1 is split in two (the owner, 2026-11-30): R1a, the actor per character with the watchdog, Play, Pause and Stop
(`bot/run/actor/`), tested on a fixed clock and on Tokio's paused one; R1b, `ipc/bot/`'s commands and `RunChanged`,
the actor fed each connection's views, and what a run knows from the data and the zones. Play needs a blueprint
chosen; a run keeps its copy of the blueprint until Stop.

## Next

- R1 to R9: Récolte automatique playing on Windows; its measure, a 30-minute loop unblocked.
- (26) events at run time: priorities, modes, thresholds, settings at safe points, When, Every, At, Trigger; an event
  cutting a long action at its next inner step (ADR 0020).
- The catalogue's slices ([bot.md](../bot.md#the-catalogue-complete-2026-11-23)): 4·Play (History, debugger),
  4·Travel, 5·Récolte (and the five profession blueprints).

## From `main`

- D592: hunting, harvest and dungeons keep unworn equipment out of the bank, on by default, and a group's followers
  keep theirs too. `next`'s B11 makes it a rule with no setting (`bot/run/kinds/actions/inventory.rs`); the followers'
  exchange will read the same policy.

## Open checklists

None yet.
