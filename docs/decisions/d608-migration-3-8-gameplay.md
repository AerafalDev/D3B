# The 3.8 migration's gameplay (D608)

A part of [the decisions](README.md); each decision has one line in [the index](../decisions-index.md). The third of the
four sessions that move D3B from client 3.7.14.18 to 3.8.2.5.

## D608: A relative zone turns its pairs of coordinates towards the cast, the lineages go into the pack, and the hard-coded ids stand

*2026-12-08, roadmap session 3k (c), the owner's plan of four sessions for Ankama's 3.8; the lead's choices within it. Builds
on D187, D199, D473, D523, D606.*

- **Found** (the client's code, the Dofus repository's `ca`, read only). A `Relative` zone (shape 99) builds class `dzl`,
  then carries the custom shape: its entries are pairs of coordinates from the cell cast on, a last odd entry unread, a
  cell off the map dropped, no damage step. Its forced direction is the one the pairs are written for: when it and the
  cast's (`of.pdc`, along an axis or exactly a diagonal, else none) both exist, the pairs turn (x, y) to (-y, x) as many
  times as `Convert.ToInt32(SignedAngle / 90)` modulo 4, half to even: 0, 0, 3, 2, 2, 2, 1, 0 by eighths clockwise.
- **Made.** `SpellZones` gives that geometry; `ZoneCells` never keeps a relative zone, its key ignoring the list;
  `FightTactics` aims one at each fighter's cell less each pair, turned by each quarter when the zone turns. 43 spells of
  monsters use it in 3.8.2.5, none of a breed's.
- **Found** (pack and `BreedLineages`). Variant 743's six spells are the Bellaphone's six lineages' (breed 21), given by
  the lineage's level, 2 to 6, with each lineage's Bellaura at 1; every grade asks the character's level 1, so
  `CharacterSpells` would have raised a lineage's spell listed at grade 1 to grade 5.
- **Made.** The pack holds the lineages (`BreedCatalog.Lineages`, `LineageSpells`), format 17 changed before any pack of
  it was published, and a lineage's spell keeps the grade the server lists. The Bellaphone has its colour in the studio;
  the AI plays its spells as any breed's.
- **Checked.** Every id D3B hard-codes names in 3.8.2.5 what it named in 3.7 (client.md, "The gameplay of 3.8.2.5"); none
  changed. The Source's dungeons (208 to 225) require no object, which D3B already reads as needing no key nor any key
  given; their keepers' replies are no key's. A teleport's cost is the server's and not in the data.
- **Rejected:** raising format 17 to 18 for the lineages, when no pack of 17 was ever published and D606 left it open;
  answering the Source keepers' « Entrer dans… » replies now, a mode told from the other by their texts alone and no door
  ever captured; setting the zaaps' cost to nothing on the patch notes' word, which only the server's list shows; aiming a
  relative zone by its farthest pair as a radius, which reaches every cell around and none of the far ones exactly.
