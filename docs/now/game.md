# Now: the game (read and act)

_Updated 2026-11-30._ Only this workstream's sessions edit this page (ADR 0027); [docs/now.md](../now.md) is the index.
Under 150 lines (`bun run rules`). Its checklists are named `game-…`; at most two open before a new feature PR.

Owns `src-tauri/src/relay`, `protocol`, `game` (but `game/fight/`) with the acts' contract and the fake game
(`game/act/`, ADR 0028), `ipc/game/`, `src/inspector` and `src/relay`. Fields join `game::View` as new fields, never
renamed, since the bot and fights read it.

## The state

Step 4's first slice ([play.md](../play.md), ADRs 0021 and 0022): F1 ([protocol-coverage.md](../protocol-coverage.md)),
F2 (the bot's frames), F3 (the requests), F8 and F9 (the paths) done, and the replays on the owner's 243 connections of
3.7.14.18; nothing acts in game yet.

## Next

- The owner's session of measures: every item left in the six open checklists below is measurable now, on `next`
  (the breed's 1 and 2, the Protocol panel, the walks named, the bot's frames, the characters played) and with v0.14.0
  on client 3.7.14.18 (the protocol's 7, the breed's 5). Until then the feature PRs wait as a stack of branches.
- The real walk and map change, a stack of branches waiting on the cap (the owner, 2026-11-30), pushed: G1 the walks
  and arrivals latched (`game::latch::moves`), G2 the client's reflexes and the calm gate in `Running`, G3 the fake game on a
  real `Character` with the client's echoes, G4 the walk (`game::act::walk`), G5 the exits and the map change
  (`game::act::change_map`), all ready.
- F4, reading the families, one PR each on the same stack: the inventory (`game::inventory`) and the jobs
  (`game::jobs`, `feat/game-jobs`), ready.
- F5, reading the map's uses, NPCs, exchanges and texts: the uses (`game::latch::uses`, `feat/game-interactives`) and the
  dialogs and exchanges opened (`game::latch::dialogs`, `feat/game-npcs`), and the
  storages' contents (`feat/game-storages`) and the texts and alterations (`feat/game-texts`), ready: F5 done.
- Paths never blocked (the owner, 2026-12-01): `main`'s blockages studied (22 cases); B3, a refusal leaving the walk
  held (`main` D464), fixed in G4; the cell paths measured against the client's 16,088 walks, never slower; a walk's deadline and the
  confirmation's window from its path's predicted duration (`game::path::timing`, `feat/game-walk-timing`, the owner's
  choice), the client's step durations checked on 274,154 walks
  (`feat/game-paths-measured`, ready); the world graph answering the criteria D3B knows (`game::path::criterion`,
  `feat/game-criteria`, ready: 38 transitions opened at level 200); next, journeys' exclusions with the bot's travel.
- The real walk and map change first, so that the bot leaves the fake game early (the owner, 2026-11-30), with the
  client's reflexes and their gate, a walk's outcome on the server's last word ([lessons.md](../lessons.md#game)), and
  the fake game scripting the client's echoes; then F4 to F7, each family with its acts (use, dialog, storage, exchange, zaap,
  haven bag, party), and F10's fake game over the relay ([play.md](../play.md#the-stack), ADRs 0021 and 0028).
- Paths and journeys quicker and never blocked, better than `main`'s (the owner, 2026-12-01), before the paths (F8,
  F9) and the walk and map change acts are called done:
  1. a study of every path blockage `main`'s decisions record (a walk's outcome: D85, D456, D517; action cells and
     floors; doors refused and the miner stuck; maps with no way out left out of tours, D571; the world graph, D424,
     D425; the Eliotrope's portals, D468, D492; the recovery ladder, D518; map exits, zaaps and NPCs on the way), each
     with its cause and the test that replays it on the captures;
  2. invariants, not a fix per case (lessons, rule 1): a walk's outcome on the server's last position; every walk with
     a deadline and an outcome; a transition that fails marked for the scope it declares and gone round; a path that
     cannot be said so, never looped;
  3. optimality measured on the corpus: the paths' length against the shortest, the map changes and the walks refused
     counted, with thresholds in CI so that a regression shows;
  4. `main`'s blockages replayed as tests. The owner decides whether a case needs a capture of theirs.
- Step 2: Q17, a build that changes the schema, at a later patch ([protocol.md](../protocol.md#on-the-wire)).

## From `main`

- D593: the level, read at the selection, was never read again; it now follows each fight's end, whose result names
  the level reached. `next` follows `CharacterLevelUpEvent` already (36 of 36); lesson B4 adds the fight's result as
  a second source, with F6's fight messages, and a test that each field of the view has the event that updates it.
- D594: a follower the server did not join into its master's fight stayed stuck, the fallback waiting for a party
  word the game never sends when it follows the party itself; `main` joins by the master's fight number,
  `FightStartingEvent` field 7 (format 28). `next` reads that number with F6 so that the fight is known from the map,
  and a join's outcome "not entered" (C7) is typed with the party's acts.

## Open checklists

- [the protocol](../checklists/protocol.md): open, item 7 with v0.14.0 on client 3.7.14.18, before the next release.
- [the breed](../checklists/game-breed.md): open, items 1 and 2 (the owner's extraction and `data:fetch`),
  5 with v0.14.0.
- [the characters played](../checklists/game-characters-played.md): open, items 1 to 6.
- [the Protocol panel's opening](../checklists/game-protocol-panel.md): open, item 5, the parts of 1 and 3 not tried.
- [the bot's frames in the relay](../checklists/game-bot-frames.md): open, items 1 and 2 (step 4's F2).
- [the walks named](../checklists/game-walks-named.md): open, items 1 and 2 (step 4's F3).
- [the relay](../checklists/game-relay.md): waiting, item 10's offer on the release after v0.14.0, 11 on an
  accented account.
