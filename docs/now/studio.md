# Now: the studio and the data

_Updated 2026-12-01, at a hand-over: work resumes from the repository alone._ Only this workstream's sessions edit this
page (ADR 0027); [docs/now.md](../now.md) is the index. Under 150 lines (`bun run rules`). Its checklists are named
`studio-…`; at most two open before a new feature PR.

Owns `tools/extractor`, `src-tauri/src/data`, the blueprints' editing and storage, the language's nodes
(`bot/catalogue/` but `actions.rs` and `fight.rs`), `ipc/studio/`, and the studio's front end: the shell, the
blueprints, the Library, the World, the zones, the values, the characters' views, `src/host/` and `src/onboarding/`.

## The state

Step 3 is done in code up to v2.4, the blueprint language frozen (ADR 0019); the data is in format 7, published on
2026-12-01 for 3.7.14.18 ([data.md](../data.md)). Finishing the blueprints, complete and ergonomic, is a condition of
the switch (ADR 0025). Done on 2026-12-01, all merged but E8:

- **U2**: every colour a token of `src/index.css`, every type size, radius and size a token or Tailwind's scale;
  `bun run rules` refuses any other (`scripts/tokens/`, [shell.md](../shell.md#colours-type-and-sizes)).
- **U4**: one picker for the item, the zone, the profession and the graph's nodes (`src/components/picker/`).
- **U5**: the glossary, the informal « you » in every language and the `common` labels, checked by `bun run rules`
  (`scripts/words/`, `src/i18n/glossary.json`, [shell.md](../shell.md#words)).
- **U7**: the fake host: `bun run dev` in a browser answers the back end from a small invented world, D3B's blueprints
  included (`src/host/`, [shell.md](../shell.md#the-fake-host)). CLAUDE.md still calls `bun run dev` "the front end
  alone, without the back end": its line waits for the owner's go.
- **ADR 0031**: the interface in five languages (fr, en, de, es, pt), the game's names too.
- **ADR 0060, E1 to E3**: the bank block declared once (`bot::blocks`), the tab by block with « Avancé », the budget
  (3 a block, 6 a blueprint), the meanings pinned to their ids, every app setting with its row, a block's settings
  kept dormant across a switch and with no blueprint, a block's ids reserved to it (`NotTheBlocks`), an inherited value
  greyed with its source.
- **E6**: « Jouer sur… » in a blueprint's header plays it on a character in one gesture.
- **E8** (its PR the last open, `feat/first-steps`): the first steps in the editor area's watermark, checked live.

## Next

In this order; each item a stack of PRs, designed first with the owner (`feature`), one behaviour per PR:

1. **The editor's remaining features**, from `docs/bot.md` ("The editor") and the roadmap's step 3:
   - (14) variables: locals, lists and the new types' editors (the bank and the items still say « étape 5 »);
   - (15) functions opened in place, with their exits and the pure ones;
   - (16) events: priority, re-arming, modes, the defaults, and the events of mine declared;
   - (17) comments and reroutes; (18) Align, copy and paste, search; (19) editing by keyboard;
   - (21) routes: an action and a forced exit per anchor, the recorder, the text import and export; then
     « Jouer sur… » (E6) offers a route as well as a blueprint.
2. **Splitting the giant components** (`src/blueprint/blueprint-graph.tsx`, `blueprint-details.tsx`,
   `character-settings.tsx`, `world-map.tsx`) one subject per file, and **tests for `blueprint-graph`**, which has
   none of its own. A refactor, so no checklist; behaviour unchanged, the fake host to see it.
3. Smaller follow-ups found on the way, each a PR of its own:
   - the fake host simulates a game connection (`character-changed`), so that « Jouer sur… » and a character's live
     view can be seen in a browser;
   - a variable that borrows a block's id (`VariableView.reserved`) shown read-only in the character's tab, since
     editing it lands nowhere while its blueprint has the `NotTheBlocks` problem;
   - travel, care and fight conduct join `bot::blocks` with the first action that needs them, fight conduct decided
     with the fight workstream beside ADR 0070.

Working notes for a fresh session:
- A new file under `src-tauri/` needs `git add -f` (`.git/info/exclude` ignores the folder): #543 broke `next` so.
- A PR stacked on another's branch merges into that branch, not `next`: base every PR on `next`, rebased once the one
  below merged (#549 had to be reopened as #551).
- After a rebase the hook refuses `--force-with-lease`: push under a new branch name.
- A shell heredoc with an apostrophe breaks: write scripts with the Write tool.
- `cargo test` writes `src/bindings.ts` and `src/host/given-blueprints.json`; CI checks both are current.

## From `main`

- #468: on `main`, the character's and the route's picker did not scroll past about fifteen entries. U4's one picker
  scrolls and stays usable with many characters.

## Open checklists

Four open, over the cap of two: a new `feat` PR of this workstream fails CI until two are measured. Each is measured
by the owner on Windows x64 ([testing.md](../testing.md)):

- [the editor](../checklists/studio-editor.md): open; v2.2 items 1 to 7, v2.3 items 1 to 5, deleting and undoing item 1 and
  the parts of 2 to 5, a character's blueprint item 9 and the parts of 2, 5, 7, Advanced tools items 4 and 6; and the
  sections of 2026-12-01: settings by block (ADR 0060), « Jouer sur… » (E6), the first steps (E8), and the look of
  U2's tokens.
- [the values](../checklists/studio-values.md): open; v2.4 items 1 to 10, values typed item 4 and the parts of 2 and 3,
  my variables items 1 and 4 and the parts of 2, 3 and 6.
- [the World and my zones](../checklists/studio-world-and-zones.md): open; the World's item 8 and the rest, zones painted
  items 6 to 8 and the parts of 2 to 5, undo items 3 and 5 and the parts of 4 and 6.
- [the blueprints' files](../checklists/studio-files.md): open; the Library items 1 to 6, renaming the parts of 1 to 3, a
  given blueprint's update items 1 to 3 (4 waits on a given v2), the `.d3b` file items 4 and 6 and the rest of 5.

## Waiting on the owner

- **Measures**: the four checklists above; two closed lets this workstream open `feat` PRs again.
- **The translations** of de, es and pt were written by Claude: a native pass by Discord testers.
- **E8, settled alone**: where the relay is unsupported (macOS and Linux for now), its two steps are left out of the
  first steps, so that the list can end there; to confirm, or another rule.
- **CLAUDE.md**: its `bun run dev` line, now the fake host.
- **ADR 0060's next choices**, with their first use: a file of blocks (schema 3) when the choice type comes, a
  character's role (a mule) with the groups.
