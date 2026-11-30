# Now: fights, then groups and dungeons

_Updated 2026-11-30._ Only this workstream's sessions edit this page (ADR 0027); [docs/now.md](../now.md) is the index.
Under 150 lines (`bun run rules`). Its checklists are named `fight-…`; at most two open before a new feature PR.

Owns `src-tauri/src/fight` (the state, rules and AI, ADR 0030), `game/fight/`, the fights' nodes and behaviours
(`bot/catalogue/fight.rs`, `bot/run/kinds/fight/`), the groups (`bot/group/`), `ipc/fight/` and `src/fight/`.

## The state

Not started: step 6 ([ROADMAP.md](../../ROADMAP.md)), ADR 0024 for a fight AI of mine.

## Next

- The catalogue's 6·Combat slice (and Chasseur) ([bot.md](../bot.md#the-catalogue-complete-2026-11-23)).

## Open checklists

None yet.
