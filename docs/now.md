# Now

_Updated 2026-11-30._ The index: the step, `main`, the releases, the cap, and a page per workstream. Only the steering
session edits this page and [ROADMAP.md](../ROADMAP.md); each workstream edits its own page (ADR 0027). Under 150 lines
(`bun run rules`). History is in git and the ADRs, design in the domain pages, measures in
[checklists/](checklists/README.md).

## The step

**Step 4, Act** ([ROADMAP.md](../ROADMAP.md), [play.md](play.md), ADRs 0021 and 0022), its first slice started on the
owner's go of 2026-11-23: Récolte automatique playing in game. Its reading side is under way; nothing acts in game yet.
Step 3, the bot's model, is done in code up to v2.4 and waits on its checklists; the editor's remaining items, (14) to
(21), are a condition of the switch (ADR 0025).

**`main`**, the C# app, is at 1.2.1 (Latest, 2026-11-28) and in minimal maintenance: a protocol change or a blocking
bug only. `next` replaces it at parity on every OS, with steps 4 to 7 and the blueprints finished, and the owner's
list ([ROADMAP.md](../ROADMAP.md#before-the-switch), ADR 0025).

**Releases**: the last of `next` is v0.14.0 (2026-11-13). Release 0.15.0's PR was closed unmerged by the owner on
2026-11-26, `main`'s 1.x sorting above `next`'s 0.x; the next is v2.0.0-alpha.1, then `v2.0.0-alpha.N` (ADR 0026).

**The cap** (ADR 0027): at most two checklists open per workstream before it opens a new feature PR, which carries its
workstream's label; `bun run rules` counts them. The game has six open and the studio fifteen, four once consolidated:
the owner's session of measures comes first, then the workstreams start.

## The workstreams

- [The game](now/game.md): reading every family and acting through typed acts.
- [The bot](now/bot.md): the runtime, harvest and bank.
- [Fights](now/fight.md), then groups and dungeons.
- [The studio and the data](now/studio.md): the blueprints finished, the data's formats.

## Done

Steps 0 (the shell, typed IPC, packed data, i18n, the Claude setup, CI, release-please, six targets, signed updates) and
1 (the extractor) are done and measured on Windows x64; the data is now in format 6, the NPCs added for step 4's R7,
published on 2026-11-23 ([data.md](data.md)). Step 2 (the relay, the protocol and its pins, the live view, the
inspector, the new shell) is done in code and measured on Windows x64 but for the items below. Step 3 is done in code
up to v2.4, where the blueprint language is frozen (ADR 0019, the owner, 2026-11-23): the blueprint and its storage,
the Library, D3B's three blueprints, the editor (graph, Details, Summary, picker, undo), the World and my zones, a
character's blueprint and settings, the `.d3b` file, the runtime on the captures, v2.1 to v2.4, and v2.10's ranges;
the blueprints' whole catalogue (ADR 0019) and step 4's first slice (ADR 0021) are designed. Step 4: F1
([protocol-coverage.md](protocol-coverage.md)), F2 (the bot's frames), F3 (the requests), F8 and F9 (the paths), and
the replays on the owner's 243 connections of 3.7.14.18. Pre-releases up to v0.14.0
([updates.md](updates.md#pre-releases)); data assets in [data.md](data.md#published).

## Waiting checklists of no workstream

- [macOS, Linux and ARM64](checklists/platforms.md): waiting on testers.

Measured, kept as records: [step 0](checklists/app-and-updates.md), [step 1](checklists/step1-extractor.md),
[the life](checklists/live-view-life.md), [the graph edited](checklists/graph-edited.md).
