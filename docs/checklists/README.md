# In-game checklists

One file per feature, or per area once consolidated: what the owner measures in game on Windows x64, and the testers
on the other platforms ([testing.md](../testing.md)), before the feature is done (`CLAUDE.md`, Done). A file belongs
to a workstream by its name's prefix (`game-`, `bot-`, `fight-`, `studio-`), or by a `Workstream: <name>` line under
its status when generated pages link to its name (ADR 0027). Its workstream's page, `docs/now/<workstream>.md`, lists
it in one line while open or waiting; a waiting file of no workstream is listed in `docs/now.md`. `bun run rules`
checks both.

A file's status is its line `Status: <status>` under its title, which `bun run rules` reads:

- `open`: an item, or the part of one not tried, is still the owner's to measure. An open file needs a workstream.
  While more than two of a workstream's are open, it opens no new feature PR (`CLAUDE.md`, The cap); CI fails a
  `feat` PR carrying that workstream's label then.
- `waiting`: what is left waits on an outside event (a release, a client patch, a tester, an account), each item
  saying which; it does not count toward the cap.
- `measured`: every item passed; the file stays as the record of its measures.

A measure adds its line, "Measured by the owner on <date>, <platform>, <how>: items … pass", which is never rewritten
afterwards; "but for what was not tried" keeps the untried part open. A checklist is written with the feature's last
PR, from its design's measure.

## The game data

From the NPCs' PR on (step 4's R7), `next` reads format 6 only, published on 2026-11-23 (from `next` 3951826, the
owner's go). A checklist that says "with format 5's data" runs from the last release, or on `next` with format 6's:
`bun run data:fetch <build>`, the client's build (3.7.14.18 since 2026-11-16).
