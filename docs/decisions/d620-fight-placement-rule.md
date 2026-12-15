# The fight's placement by the distance to the enemies (D620)

A part of [the decisions](README.md); each decision has one line in [the index](../decisions-index.md). The judged placement it
sits beside is [D202](d176-d208-step-9.md) and [D478](d478-placement-turn-order.md); the host's conduct of the fights it joins,
[D590](d590-fight-conduct.md) and [D596](d596-fight-conduct-settings.md).

## D620: A player may have the AI take the free placement cell nearest the enemies, or furthest from them, instead of the judged one

*2026-12-14, outside the roadmap's steps, asked by the owner: « the closest available cell » to the enemies before readying up,
and « an option for furthest ». Numbered D620 because the open pull requests #587 and #589 already hold D617 to D619.*

- **Why.** `FightTactics.Place` judges each free cell as a turn's end, the damage the character may deal from there against the
  threat of the enemies playing before it (D478). Nothing let a player choose a plain rule instead: to close in at once for a
  fast farm, or to start as far as the map allows.
- **Made.** `PlacementRule` (`Judged`, `NearestEnemies`, `FurthestFromEnemies`), held by `FightConduct.Placement`, the host's
  `Fights:Placement`, `Judged` by default so that every host places as it did; a value naming no rule, a number included, stops
  the host as D590's flags do. Set from the app's settings too (Bots, Fights, Starting cell: Judged, Nearest, Furthest), each bot
  reading it as its next fight's placement starts (D596), labelled in English, French and Spanish.
- **The rule.** `FightTactics.PlaceByDistance`: among the team's placement cells walkable and free of any fighter, the one whose
  nearest living enemy is nearest, or furthest, by the map's distance (`MapGeometry.Distance`). The character's own cell wins a
  tie, then the first cell the server listed; it stays where it is when no enemy is placed. No search runs, no threat is weighed.
- **Groups.** Only a cell no fighter stands on is taken, so that each character of a group takes the next free one, as the owner
  asked. Two followers choosing at the same instant may still pick the same cell; the server swaps them, as for the judged
  placement (D450).
- **Not chosen.** The rule D478 rejected as the AI's way, blind to range and breed, a healer or an archer sent ahead: it stays a
  player's choice, never the default. A rule per profile or behavior: the conduct is the host's, as the spectators and the
  readiness are, and applies to every fight the bots play, the harvest's attacks included.
- **Tested** on the rule (nearest, furthest by the nearest enemy, an ally's cell left, a tie, no enemy), the setting's reading and
  writing, the app's row, and the fake game: the AI staying on the furthest cell where the judged rule moves it. Not seen in game.
