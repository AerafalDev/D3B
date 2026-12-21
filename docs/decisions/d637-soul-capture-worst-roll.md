# The soul capture's guard at the blows' worst roll (D637)

A part of [the decisions](README.md); each decision has one line in [the index](../decisions-index.md). It completes
[D632](d632-soul-capture-before-the-end.md), the guard it hardens, and the mounts spared of [D533](d533-mount-capture.md).

## D637: A cast that may kill a spared fighter or end a held fight at its blows' highest roll or critical hit, added up over the turn, is never planned

*2026-12-21, outside the roadmap's steps, the owner's report: « My latest fight against an arch monster didnt capture it, analyse
why and find a solution ».*

- **Found.** The capture of the session of 21 December, its last fight, a group of five with an archmonster of level 37, read with
  the bot's own events: spell 413 cast on round 1, its state 2 given « until round 3 »; the archmonster and three others killed on
  round 2, the state on; the state gone as round 3 began, the capture waiting its interval, one monster of 520 left. Round 3 struck
  it for 278, then a blow the server drew as a critical hit for the 242 left: the fight ended without the state, and no soul.
  Replayed through the AI with `SparesTheEnd` on, the turn's best plan left that monster 1 life at the middle of its rolls.
- **Why.** D632's guard drops a cast after which no enemy lives, as `Imagination.Cast` foresees it: each roll at its middle, a
  critical hit weighed by its chance. The search, paid for damage, brings the last enemy as near to death as that leaves it, where
  a high roll or a critical hit kills it. The mounts of D533 and the archmonsters spared ran the same risk.
- **Made.** `Imagination.MostTaken` gives the most life, shield first, a cast may take from each fighter: every damage, steal or
  fixed damage at its highest roll, as a critical hit when the level may land one, an effect only maybe selected, drawn or waiting
  for a trigger counted whole. The search, while it spares a fighter or the fight's end, adds up in each plan's node what those
  take beyond the foreseen (`Node.Surplus`), and holds a fighter alive only when its life and shield, as foreseen, exceed it:
  `KillsSpared` and `EndsTheFight` drop a cast that may kill so. Replayed, the same turn leaves the monster 188 at the middle of
  its rolls, and above none at their worst; round 4 brings the capture back.
- **Unchanged.** Nothing spared, the search as before: `MostTaken` is not called. The rules of D632, when it holds and for how long,
  are the same.
- **Left.** The spells an effect casts, bombs, glyphs and pushes' damage count at what `Cast` foresees of them, not at their worst.
- **Tested** in the engine: a blow whose highest roll, and one whose critical hit, would kill the last enemy is left; two blows
  each safe alone but not together, one cast; a spared fighter left for another enemy. Not seen in game.
