# The fishing's reach on water (D636)

A part of [the decisions](README.md); each decision has one line in [the index](../decisions-index.md). It refines the cells an
element is used from, [D424 and D425](d424-step-9-the-harvests-zones.md), and their floors, [D495](d495-harvest-floors-and-regrowth.md).

## D636: An element on water is used from a cell no further than the fishing's reach, 10; a zone with none that near does not reach it, and the tour goes to one that does

*2026-12-20, outside the roadmap's steps, the owner's report: the « Fishing for tier 2 stones » profile filling the chat with
« Acción imposible ».*

- **Found.** The chat lines were refused fishings, `UseEntry` with `Outcome = Refused` at the same minutes in the journal. Over the
  journals of 15 to 20 December, 50 such refusals fell on 5 elements of 4 maps (72619009, 72619524, 75498756, 167379975, map ids
  of 3.8.4.9), three of them never taken: each a fish with no walkable neighbour (water), on a map of two zones. With none, `ElementCells.UsedFrom`
  fell back to the zone's nearest walkable cells (D424) whatever their distance, so from the far zone the character stood 11 to 18
  away and the server refused. The character's level had nothing to do with it: the same skills were taken elsewhere the same hour.
  `MapHarvest.OtherZones` named no zone for an element on water (D425), so the tour never went to the zone that reaches it; on
  72619524 that zone has no way in at all.
- **Measured.** Every fishing skill of the pack has a range of 10 (`Skill.Range`); the other gathering skills 1, but three
  lumberjack's (10, 10 and 2), whose elements the fallback does not serve unless they stand on water. On 72619009, from the stand where a fish 11 away was refused, one 10
  away was taken a moment before, by `MapGeometry.Distance`, the measure the architecture already gave a skill's range.
- **Made.** `ElementCells.MostWaterReach`, 10: the nearest cells are kept only within it, so an element on water out of the zone's
  reach is skipped for the visit (`MapHarvest.Candidates`, `BotLog.OutOfReach`) and `ElementUse` answers `NoPath`, sending nothing.
  `ElementCells.UseZones`, which replaces `NeighbourZones`, lists the zones of the walkable neighbours, or for an element on water
  the zones with a walkable cell within reach, so that `OtherZones` names one and the tour goes there by D425's way, at most six
  map changes, or leaves the element alone.
- **Rejected.**
  - Passing each skill's range to `UsedFrom`: the fallback serves only elements on water, which only fishing has; doors and the
    world graph's exits use `UsedFrom` with no skill, and none of them used the fallback (D424).
  - Leaving the maps out of the owner's profile: their other fish are taken.
- **Tested** on `ElementCells` (cells 10 away kept, 11 not; the zones within reach), on `MapHarvest.Candidates`, `HarvestAsync`
  and `OtherZones` with a fake map whose tree stands on water. Not seen in game.
