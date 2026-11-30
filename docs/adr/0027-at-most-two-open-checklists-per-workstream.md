# 0027. At most two open checklists per workstream, each workstream with its own "now" page

- Status: accepted
- Date: 2026-11-30
- Decided by: the owner

## Context

The cap of 2026-11-23 (`CLAUDE.md`) allowed five open checklists in all. It never held: 21 were open on 2026-11-30,
step 4's PRs going through by the `step-finish` label. `next` now splits into four parallel workstreams (the game,
the bot, fights, the studio and data): a global cap would stop all four when one is behind on its measures, and one
`docs/now.md` edited by four sessions would conflict on every merge.

## Decision

- **Consolidated first**, in the PR after this one: step 3's fifteen editor checklists become four
  (`studio-editor`, `-values`, `-world-and-zones`, `-files`), their texts and measures kept; the owner measures what
  is open before the workstreams start.
- **Then at most two checklists open per workstream.** A checklist's workstream is its file name's prefix (`game-`,
  `bot-`, `fight-`, `studio-`), or a `Workstream:` line when generated pages link to its name. An open checklist of
  no workstream fails `bun run rules`.
- **A feature PR carries its workstream's label** (`game`, `bot`, `fight`, `studio`); CI fails it while that
  workstream has more than two open. The others go on. Fixes, docs and the other types are never held.
- **`step-finish` goes**; `waiting` checklists stay out of the count.
- **`docs/now.md` becomes a short index**; each workstream's state, next items and checklists live in
  `docs/now/<workstream>.md`, which only that workstream edits. Every page stays under 150 lines.

## Rejected

- Three per workstream: less pressure to measure.
- The global cap of five, kept: one workstream behind stops the other three.

## Consequences

`scripts/checklists-text.ts` reads the prefixes, the pages and the labels. The game and the studio start over the cap
(six and fifteen open, four once consolidated): their new features wait on the owner's session of measures.
