# Now: the studio and the data

_Updated 2026-11-30._ Only this workstream's sessions edit this page (ADR 0027); [docs/now.md](../now.md) is the index.
Under 150 lines (`bun run rules`). Its checklists are named `studio-…`; at most two open before a new feature PR.

Owns `tools/extractor`, `src-tauri/src/data`, the blueprints' editing and storage, the language's nodes
(`bot/catalogue/` but `actions.rs` and `fight.rs`), `ipc/studio/`, and the studio's front end: the shell, the
blueprints, the Library, the World, the zones, the values, the characters' views.

## The state

Step 3 is done in code up to v2.4, the blueprint language frozen (ADR 0019); the data is in format 6, format 7 under
way. Finishing the blueprints, complete and ergonomic, is a condition of the switch (ADR 0025).

## Next

- **Format 7 first**, which the fight workstream waits on (the owner, 2026-11-30; [data.md](../data.md)): what a
  fight reads, as a stack of `feat(data)` PRs in format 7, published once whole on the owner's go and merged once the
  studio is under its cap. 1, the effects and characteristics; 2, the states and their icons; 3, the spells and their
  levels; 4, the levels' effects and zones; 5, the breeds' spells, the spells' icons and the breeds' spells'
  descriptions; 6, the monsters' spells and characteristics; 7, the weapons and the items' effects; 8, the dungeons
  and their keys; 9, the challenges and the recipes. `main`'s packs measured most of it (D182, D219, D220, D237, D238).
- Then U2 (the colours as tokens, and their lint), U4, U5, U7, E1 to E3, E6 and E8; the editor's features as
  stacked branches, ready to merge.
- (14) variables, with locals, lists and the new types' editors.
- (15) functions opened in place, with their exits and the pure ones.
- (16) events: priority, re-arming, modes, the defaults, and the events of mine declared.
- (17) comments and reroutes.
- (18) Align, copy and paste, search.
- (19) editing by keyboard.
- (21) routes: an action and a forced exit per anchor, the recorder, the text import and export.

## From `main`

- #468: on `main`, the character's and the route's picker did not scroll past about fifteen entries. U4's one picker
  scrolls and stays usable with many characters.

## Open checklists

- [the editor](../checklists/studio-editor.md): open; v2.2 items 1 to 7, v2.3 items 1 to 5, deleting and undoing
  item 1 and the parts of 2 to 5, a character's blueprint item 9 and the parts of 2, 5, 7, Advanced tools items 4 and 6.
- [the values](../checklists/studio-values.md): open; v2.4 items 1 to 10, values typed item 4 and the parts of 2 and 3,
  my variables items 1 and 4 and the parts of 2, 3 and 6.
- [the World and my zones](../checklists/studio-world-and-zones.md): open; the World's item 8 and the rest, zones
  painted items 6 to 8 and the parts of 2 to 5, undo items 3 and 5 and the parts of 4 and 6.
- [the blueprints' files](../checklists/studio-files.md): open; the Library items 1 to 6, renaming the parts of 1 to 3,
  a given blueprint's update items 1 to 3 (4 waits on a given v2), the `.d3b` file items 4 and 6 and the rest of 5.
