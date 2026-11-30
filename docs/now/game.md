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

- F4 to F7 and F10: reading every family the C# version reads, typed acts ([play.md](../play.md#the-stack), ADR 0021).
- Step 2: Q17, a build that changes the schema, at a later patch ([protocol.md](../protocol.md#on-the-wire)).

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
