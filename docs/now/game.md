# Now: the game (read and act)

_Updated 2026-12-01, the game session's hand-over._ Only this workstream's sessions edit this page (ADR 0027);
[docs/now.md](../now.md) is the index. Under 150 lines (`bun run rules`). Its checklists are named `game-…`; at most
two open before a new feature PR.

Owns `src-tauri/src/relay`, `protocol`, `game` (but `game/fight/`) with the acts' contract and the fake game
(`game/act/`, ADR 0028), `ipc/game/`, `src/inspector` and `src/relay`. Fields join `game::View` as new fields, never
renamed, since the bot and fights read it.

## Merged on `next`

Step 4's F1 ([protocol-coverage.md](../protocol-coverage.md)), F2 (the bot's frames), F3 (the requests), F8 and F9
(the paths); docs only since (#498, #505, #513). Nothing acts in game yet.

## Pushed, unopened: the stack (the cap)

The game has six open checklists for a cap of two, so its feature PRs wait as a stack of branches, each on the one
before, rebased on `next` at `66f1d1d3` (2026-12-01), one commit each, each compiling with clippy
and the Rust tests green, the top passing `bun run check` and the capture replays. Open them in this order, one PR at
a time, each rebased on `next` after the one before merged (a conflict is an append: pins, `protocol::Message`, the
coverage catalogue, `game::View`; `cargo test` rewrites `docs/protocol-coverage.md` and `src/bindings.ts`):

1. `feat/game-walk-latches`: the view latches walks and arrivals with a rank per connection (`game::latch::moves`);
   a refusal sets the cell.
2. `feat/game-calm-gate`: the client's reflexes as data and the calm gate in `act::Running` (lesson B1).
3. `feat/game-fake-echoes`: `FakeGame::playing`, the fake game on a real `Character`, its client echoing.
4. `feat/game-walk`: the walk act (lesson B2, `main` D89, D260, D464, D488, D517).
5. `feat/game-change-map`: the exit cells (`game::path::exits`) and the map change act (`main` D73).
6. `feat/game-inventory`: F4, the inventory (`View.inventory`).
7. `feat/game-paths-measured`: the cell paths against the client's 16,088 walks, never slower (replay test).
8. `feat/game-jobs`: F4, the professions, the level-up message ours (`View.jobs`).
9. `feat/game-walk-timing`: a walk's deadline and confirmation window from its path's duration (`game::path::timing`,
   the owner's choice of 2026-12-01).
10. `feat/game-criteria`: the world graph answering the criteria D3B knows (`game::path::criterion`, `main` D71).
11. `feat/game-interactives`: F5, the uses of elements (`View.uses`).
12. `feat/game-npcs`: F5, the dialogs and the exchanges opened (`View.dialogs`); the latches moved to `game/latch/`.
13. `feat/game-storages`: F5, the open storage (`View.storage`).
14. `feat/game-texts`: F5, the server's last text and the alterations (`View.text`, `View.alterations`).

Each branch's commit message says what it measured; `docs/game.md` on the top branch describes every part. A PR's
body follows `.github/pull_request_template.md`; each carries the `game` label and was reviewed once already (the
fixes are in the commit).

## Next, for a fresh session

- **F7, party and teleportation**: the C# version's pairs in `main:src/D3B.Protocol/Pins/3.7.14.18.json` and its
  `parties.proto`, `teleportation.proto`, `havenbags.proto`; the same recipe as F4 and F5 (below). A zaap's list
  opens a window D3B does not see yet: 181 requests to leave of type 0 come in it (`docs/game.md`, "Dialogs").
- **The acts that send, each with its family**: use an element (step 4's R5), NPC dialog and storage (R8), zaap,
  haven bag, party (invite, accept, follow), on the contract (`game::act`, ADR 0028), tested on `FakeGame::playing`
  (`fake::client`), their deadlines citing their measures; the walk and the map change are the model.
- **The bot's frames in the replays** (promised to the fight workstream): `protocol::replay::decoded` skips
  `Record::FromBot`; an option handing them to the callback marked as the bot's (never as the client's requests,
  which latch the player's hand) gives the fights 37,872 casts of the C# bot.
- **R3**: decouple `relay` and `protocol`.
- **Open findings**: 59 of the client's 16,088 walks go onto cells the data marks unwalkable (flags 32, 34), cause
  not found; the sub-area and area are unknown to the world graph's criteria (`PB`, `Po` stay closed); the
  `AlterationAddedEvent` and two other alteration messages wait for a capture holding them.
- Step 2: Q17, a build that changes the schema, at a later patch ([protocol.md](../protocol.md#on-the-wire)).

### The recipe of a family (F4, F5)

The C# version's readable `.proto` and pins (`git show origin/main:src/D3B.Protocol/...`), its decisions
(`main:docs/decisions-index.md`); our `.proto` in `src-tauri/protocol/game/` checked against the schema; the pins on
both builds (one schema digest); the variants in `protocol::Message`; the catalogue's row; then the protocol replay
(no frame not trusted, every pinned message decoded), the pins' audit, a probe of what the captures hold, the state
in `game::Character` with its tests, counts in `game::replay`, `docs/game.md`.

### Working notes

- **Captures**: the 1.x app keeps only the last days in `%LOCALAPPDATA%\D3B\captures\game`; a Windows task, "D3B
  captures archive", copies them every evening into `%LOCALAPPDATA%\D3B\captures-archive\game` (the owner's go,
  2026-12-01). Replays: `D3B_CAPTURES` there. Never print a capture's content: its first message holds the ticket.
- **Data**: `next` reads format 7, not published yet, so `bun run data:fetch` fails; the replays needing
  `D3B_DATA` ran on 3.7.14.18's format 6 asset with its manifest's format number set to 7 in a scratch copy.
- **Schemas**: the pins' audit needs `artifacts/protocol/3.7.14.18.json`; its digest is 3.7.13.17's, so a copy of
  that file with the build renamed serves (`D3B_SCHEMAS`).
- **Git**: the main checkout's `.git/info/exclude` lists `/src-tauri/`: add new files there with `git add -f <path>`
  (never the folder: it would add `target/`), and check `git show --stat`.
- **A hook**: the main checkout's `guard-writes.cs`, the 1.x rule, refuses a `.proto` outside `src/D3B.Protocol/`;
  `next`'s readable `.proto` files live in `src-tauri/protocol/game/` and were written through the shell with the
  owner's go. The hook should follow `next`'s rule.

## Waiting on the owner

- The session of measures, which unblocks the stack: every item left in the six open checklists is measurable now,
  on `next` (the breed's 1 and 2, the Protocol panel, the walks named, the bot's frames, the characters played) and
  with v0.14.0 on client 3.7.14.18 (the protocol's 7, the breed's 5). The breed's items 1 and 2 name format 6, which
  `next` no longer reads since format 7: they need format 7's asset published, then the item's format renamed.
- The real walk and map change are measured in game at R3 (the owner's choice): a zone three maps away, one through a
  map action, reached.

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
