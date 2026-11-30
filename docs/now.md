# Now

_Updated 2026-11-30._ Under 150 lines (`bun run rules`): the step, what is done, what comes next, and the open
checklists. History is in git and the ADRs, design in the domain pages, measures in [checklists/](checklists/README.md).

## The step

**Step 4, Act** ([ROADMAP.md](../ROADMAP.md), [play.md](play.md), ADRs 0021 and 0022), its first slice started on the
owner's go of 2026-11-23: Récolte automatique playing in game. Its reading side is under way (F1 to F3, F8, F9 done);
nothing acts in game yet. Step 3, the bot's model, is done in code up to v2.4 and waits on its checklists; the
editor's remaining items, (14) to (21), are a condition of the switch (ADR 0025).

**`main`**, the C# app, is at 1.2.1 (Latest, 2026-11-28) and in minimal maintenance: a protocol change or a blocking
bug only. `next` replaces it at parity on every OS, with steps 4 to 7 and the blueprints finished, and the owner's
list ([ROADMAP.md](../ROADMAP.md#before-the-switch), ADR 0025).

**Releases**: the last of `next` is v0.14.0 (2026-11-13). Release 0.15.0's PR was closed unmerged by the owner on
2026-11-26, `main`'s 1.x sorting above `next`'s 0.x; the next is v2.0.0-alpha.1, then `v2.0.0-alpha.N` (ADR 0026).

**The cap** (`CLAUDE.md`; the owner, 2026-11-23): 21 checklists are open, 2 waiting, against a cap of five
(`bun run rules` counts them), so no new feature PR until at most five are; fixes, docs and step 4's first slice
(`step-finish`) go on. The owner's session of tests closes them.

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

## Next

One line per item, in order; each is designed in [bot.md](bot.md) or [play.md](play.md).

- Step 4's first slice, F4 to F7 and F10: the game layer reading every family the C# version reads, typed acts
  ([play.md](play.md#the-stack), ADR 0021); its PRs labelled `step-finish`.
- Step 4's first slice, R1 to R9: Récolte automatique playing on Windows; its measure, a 30-minute loop unblocked.
  `DepositAllBut` still fails (`bot/run/kinds/actions.rs`).
- (26) events at run time: priorities, modes, thresholds, settings at safe points, When, Every, At, Trigger; an
  event cutting a long action at its next inner step (ADR 0020).
- The catalogue's slices, each node with its first user ([bot.md](bot.md#the-catalogue-complete-2026-11-23)): 4·Play
  (History, debugger), 4·Travel, 5·Récolte (and the five profession blueprints), 6·Combat (and Chasseur), 7.
- (14) variables, with locals, lists and the new types' editors.
- (15) functions opened in place, with their exits and the pure ones.
- (16) events: priority, re-arming, modes, the defaults, and the events of mine declared.
- (17) comments and reroutes.
- (18) Align, copy and paste, search.
- (19) editing by keyboard.
- (21) routes: an action and a forced exit per anchor, the recorder, the text import and export.
- Step 2: Q17, a build that changes the schema, at a later patch ([protocol.md](protocol.md#on-the-wire)).

## Open checklists

One line each: what is left to measure. Step 3's own measure is [bot.md](bot.md#measure), taken with these.

- [v2.2, the editor reads it](checklists/v2-2-editor-reads-it.md): open, items 1 to 7.
- [v2.3, the flow's kinds](checklists/v2-3-flow-kinds.md): open, items 1 to 5.
- [v2.4, the values](checklists/v2-4-values.md): open, items 1 to 10.
- [the protocol](checklists/protocol.md): open, item 7 with v0.14.0 on client 3.7.14.18, before the next release.
- [the breed](checklists/breed.md): open, items 1 and 2 (the owner's extraction and `data:fetch`), 5 with v0.14.0.
- [the characters played](checklists/characters-played.md): open, items 1 to 6.
- [the Library](checklists/library.md): open, items 1 to 6.
- [the World](checklists/world.md): open, item 8's pictures, unticking, "Tout cacher", "Tout montrer", Incarnam.
- [my zones painted](checklists/zones-painted.md): open, items 6 to 8 and the parts of 2 to 5 not tried.
- [undo and redo of my zones](checklists/zones-undo.md): open, items 3 and 5, and the parts of 4 and 6 not tried.
- [a character's blueprint and settings](checklists/character-blueprint.md): open, item 9, the parts of 2, 5, 7.
- [deleting and undoing in a graph](checklists/graph-delete-undo.md): open, item 1, the parts of 2 to 5 not tried.
- [values typed on a node's inputs](checklists/node-values.md): open, item 4, the parts of 2 and 3 not tried.
- [my variables](checklists/my-variables.md): open, items 1 and 4, the parts of 2, 3 and 6 not tried.
- [renaming a blueprint of mine](checklists/rename-blueprint.md): open, the parts of 1 to 3 not tried.
- [Advanced tools](checklists/advanced-tools.md): open, items 4 and 6.
- [the Protocol panel's opening](checklists/protocol-panel.md): open, item 5, the parts of 1 and 3 not tried.
- [the bot's frames in the relay](checklists/step4-bot-frames.md): open, items 1 and 2 (step 4's F2).
- [the walks named](checklists/step4-walks-named.md): open, items 1 and 2 (step 4's F3).
- [a given blueprint's update](checklists/blueprint-update.md): open, items 1 to 3; 4 waits on a given v2.
- [the `.d3b` file](checklists/d3b-file.md): open, items 4 and 6, and the rest of 5.
- [the relay](checklists/relay.md): waiting, item 10's offer on the release after v0.14.0, 11 on an accented account.
- [macOS, Linux and ARM64](checklists/platforms.md): waiting on testers.

Measured, kept as records: [step 0](checklists/app-and-updates.md), [step 1](checklists/step1-extractor.md),
[the life](checklists/live-view-life.md), [the graph edited](checklists/graph-edited.md).
