# Now

_Updated 2026-12-01, at a hand-over: every workstream stopped with its work merged or pushed, and work resumes from the
repository alone._ The index: the step, `main`, the releases, the cap, and a page per workstream. Only the steering
session edits this page and [ROADMAP.md](../ROADMAP.md); each workstream edits its own page (ADR 0027). Under 150 lines
(`bun run rules`). History is in git and the ADRs, design in the domain pages, measures in
[checklists/](checklists/README.md).

## Resuming

A steering session reads `CLAUDE.md`, this page and [ROADMAP.md](../ROADMAP.md), then each workstream's page; each
page's "Next" is written for a fresh session. The work ran as one steering session and four workstream sessions in
parallel, each in its own worktree, editing only its folders and its page, its PRs carrying its label. In this order:

1. **The owner's session of measures**, with release v2.0.0-alpha.1 (#479, release-please's PR, open): the game has
   six checklists open and the studio four, for a cap of two, so neither opens a feature PR before it. The open
   checklists are listed on each workstream's page; the owner measures them one by one, on Windows x64.
2. **The game's stack**: fourteen branches pushed, unopened, to open in order, one PR at a time
   ([now/game.md](now/game.md#pushed-unopened-the-stack-the-cap)). The bot's R3 waits on its walk and map change acts.
3. Then in parallel: the bot's R3 ([now/bot.md](now/bot.md#next)), the fights' AI and its bench
   ([now/fight.md](now/fight.md)), the studio's editor items (14) to (21) ([now/studio.md](now/studio.md#next)).

## The step

**Step 4, Act** ([ROADMAP.md](../ROADMAP.md), [play.md](play.md), ADRs 0021 and 0022), its first slice started on the
owner's go of 2026-11-23: Récolte automatique playing in game. Its reading side is done or pushed (F1 to F5, F8, F9);
the walk and map change acts are on the game's stack; nothing acts in game yet. Step 3, the bot's model, is done in
code up to v2.4 and waits on its checklists; the editor's remaining items, (14) to (21), are a condition of the switch
(ADR 0025). Step 6's reading of a fight is merged (#568); its AI's settings are designed (ADR 0070).

**`main`**, the C# app, is at 1.4.0 (Latest, 2026-12-01), its last planned release (`main` D602), and in minimal
maintenance: a protocol change or a blocking bug only. Each maintenance fix adds a line under "From `main`" in the
concerned workstream's page ([lessons.md](lessons.md)). `next` replaces it at parity on every OS, with steps 4 to 7
and the blueprints finished, and the owner's list ([ROADMAP.md](../ROADMAP.md#before-the-switch), ADR 0025).

**Releases**: the last of `next` is v0.14.0 (2026-11-13). Release 0.15.0's PR was closed unmerged by the owner on
2026-11-26, `main`'s 1.x sorting above `next`'s 0.x; the next is v2.0.0-alpha.1 (#479), then `v2.0.0-alpha.N`
(ADR 0026). The data is in format 7, published on 2026-12-01 for 3.7.14.18 ([data.md](data.md)).

**The cap** (ADR 0027): at most two checklists open per workstream before it opens a new feature PR, which carries its
workstream's label; `bun run rules` counts them. On 2026-12-01 the game has six open, the studio four, the bot one and
fights one: the owner's session of measures comes first.

## The workstreams

- [The game](now/game.md): reading every family and acting through typed acts.
- [The bot](now/bot.md): the runtime, harvest and bank.
- [Fights](now/fight.md), then groups and dungeons.
- [The studio and the data](now/studio.md): the blueprints finished, the data's formats.

## Done

Steps 0 (the shell, typed IPC, packed data, i18n, the Claude setup, CI, release-please, six targets, signed updates) and
1 (the extractor) are done and measured on Windows x64. Step 2 (the relay, the protocol and its pins, the live view,
the inspector, the new shell) is done in code and measured on Windows x64 but for its open checklists. Step 3 is done
in code up to v2.4, where the blueprint language is frozen (ADR 0019, the owner, 2026-11-23): the blueprint and its
storage, the Library, D3B's three blueprints, the editor (graph, Details, Summary, picker, undo), the World and my
zones, a character's blueprint and settings by block (ADR 0060), the `.d3b` file, the runtime on the captures, v2.1 to
v2.4, and v2.10's ranges; the blueprints' whole catalogue (ADR 0019) and step 4's first slice (ADR 0021) are designed.
Step 4: F1 ([protocol-coverage.md](protocol-coverage.md)), F2 (the bot's frames), F3 (the requests), F8 and F9 (the
paths), the replays on the owner's 243 connections of 3.7.14.18, and the bot's runtime up to B9 (Play, Pause, Stop,
the status line, the History). Step 6: the fight's whole reading. The studio: U2, U4, U5, U7, E1 to E3, E6, E8, five
languages (ADR 0031). Pre-releases up to v0.14.0 ([updates.md](updates.md#pre-releases)); data assets in
[data.md](data.md#published).

## Waiting checklists of no workstream

- [macOS, Linux and ARM64](checklists/platforms.md): waiting on testers.

Measured, kept as records: [step 0](checklists/app-and-updates.md), [step 1](checklists/step1-extractor.md),
[the life](checklists/live-view-life.md), [the graph edited](checklists/graph-edited.md).
