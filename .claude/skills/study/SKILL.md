---
name: study
description: Study how one behaviour of Dofus 3 works (a protocol exchange, a game rule, a data table) before designing or coding it, with each finding's provenance. Use before anything that reproduces the game.
argument-hint: "The behaviour, such as 'how the server answers a harvest request'"
---

1. Look for an existing study in `artifacts/studies/`, then in the C# version's measured docs:
   `git show main:docs/client.md`, `main:docs/client-game.md` (grep their headings first; they are large), then in its
   decisions: grep `main:docs/decisions-index.md` for the behaviour (one line per decision, about 600), and read the
   entries it points to in `main:docs/decisions/`. Many behaviours measured in game live only there (a fight's map
   drawn by the server, a dungeon's rooms, the casts the server refuses, the client's requests after a walk). Read
   `main`'s fetched tip (`git fetch origin main`): it is still fixed in maintenance. When the
   behaviour may have changed since a study was written, check the update notes
   (<https://www.dofuspourlesnoobs.com/mises-a-jour-dofus.html>, a summary of every Dofus update) for the builds
   between.
2. Give the `protocol-researcher` agent the behaviour and the questions the feature needs answered. It writes
   `artifacts/studies/<subject>.md`, which Git ignores since it quotes the client.
3. Read its summary. Each finding is `verified` (a capture or the client's data) or `inferred` (docs or another
   reference only). An `inferred` finding that decides the design becomes a question for the owner, or a capture the
   owner can take: say exactly what to do in game and what to record.
4. Cite the study and the provenance in the design and in the doc comment of the code that implements it, without
   quoting the client beyond names and values.
