# Now: the bot (runtime, harvest, bank)

_Updated 2026-11-30._ Only this workstream's sessions edit this page (ADR 0027); [docs/now.md](../now.md) is the index.
Under 150 lines (`bun run rules`). Its checklists are named `bot-…`; at most two open before a new feature PR.

Owns `src-tauri/src/bot/run` (but `run/kinds/fight/`), `bot/places`, the actions' nodes (`bot/catalogue/actions.rs`),
the runs' storage, `ipc/bot/`, `src/characters/run/` and `src/run/`. Tests its actions on the fake game
(`game::act::fake`, ADR 0028) until the game's acts are real.

## The state

The runtime runs on the captures (ADR 0017); step 4's first slice, R1 to R9, waits on the game's typed acts.
`DepositAllBut` still fails (`bot/run/kinds/actions.rs`). The owner settled B6 (a finished or blocked run notifies,
stays blocked) and B8 (calm at Play and Stop) on 2026-11-30 ([bot.md](../bot.md#the-runtime)); they land with R1 and R2.

## Next

- R1 to R9: Récolte automatique playing on Windows; its measure, a 30-minute loop unblocked.
- (26) events at run time: priorities, modes, thresholds, settings at safe points, When, Every, At, Trigger; an event
  cutting a long action at its next inner step (ADR 0020).
- The catalogue's slices ([bot.md](../bot.md#the-catalogue-complete-2026-11-23)): 4·Play (History, debugger),
  4·Travel, 5·Récolte (and the five profession blueprints).

## Open checklists

None yet.
