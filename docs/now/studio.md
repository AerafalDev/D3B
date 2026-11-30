# Now: the studio and the data

_Updated 2026-11-30._ Only this workstream's sessions edit this page (ADR 0027); [docs/now.md](../now.md) is the index.
Under 150 lines (`bun run rules`). Its checklists are named `studio-…`; at most two open before a new feature PR.

Owns `tools/extractor`, `src-tauri/src/data`, the blueprints' editing and storage, and the studio's front end.

## The state

Step 3 is done in code up to v2.4, the blueprint language frozen (ADR 0019); the data is in format 6. Finishing the
blueprints, complete and ergonomic, is a condition of the switch (ADR 0025).

## Next

- (14) variables, with locals, lists and the new types' editors.
- (15) functions opened in place, with their exits and the pure ones.
- (16) events: priority, re-arming, modes, the defaults, and the events of mine declared.
- (17) comments and reroutes.
- (18) Align, copy and paste, search.
- (19) editing by keyboard.
- (21) routes: an action and a forced exit per anchor, the recorder, the text import and export.

## Open checklists

- [v2.2, the editor reads it](../checklists/studio-v2-2-editor-reads-it.md): open, items 1 to 7.
- [v2.3, the flow's kinds](../checklists/studio-v2-3-flow-kinds.md): open, items 1 to 5.
- [deleting and undoing in a graph](../checklists/studio-graph-delete-undo.md): open, item 1, the parts of 2 to 5 not
  tried.
- [a character's blueprint and settings](../checklists/studio-character-blueprint.md): open, item 9, the parts of 2,
  5, 7.
- [Advanced tools](../checklists/studio-advanced-tools.md): open, items 4 and 6.
- [v2.4, the values](../checklists/studio-v2-4-values.md): open, items 1 to 10.
- [values typed on a node's inputs](../checklists/studio-node-values.md): open, item 4, the parts of 2 and 3 not tried.
- [my variables](../checklists/studio-my-variables.md): open, items 1 and 4, the parts of 2, 3 and 6 not tried.
- [the World](../checklists/studio-world.md): open, item 8's pictures, unticking, "Tout cacher", "Tout montrer",
  Incarnam.
- [my zones painted](../checklists/studio-zones-painted.md): open, items 6 to 8 and the parts of 2 to 5 not tried.
- [undo and redo of my zones](../checklists/studio-zones-undo.md): open, items 3 and 5, and the parts of 4 and 6 not
  tried.
- [the Library](../checklists/studio-library.md): open, items 1 to 6.
- [renaming a blueprint of mine](../checklists/studio-rename-blueprint.md): open, the parts of 1 to 3 not tried.
- [a given blueprint's update](../checklists/studio-blueprint-update.md): open, items 1 to 3; 4 waits on a given v2.
- [the `.d3b` file](../checklists/studio-d3b-file.md): open, items 4 and 6, and the rest of 5.
