# The harvest's current tier alone (D599)

A part of [the decisions](README.md); each decision has one line in [the index](../decisions-index.md). The harvest by profession
it refines is [D165](d126-d175-step-6.md), the automatic place [D166](d126-d175-step-6.md) and [D391](d390-d392-step-9.md), the
levels a tour weighs [D417](d417-step-9-the-harvests-levels.md).

## D599: A harvest by profession may take only each profession's current tier and up, its levels read as they rise

*2026-12-01, outside the roadmap's steps, asked by the owner for a behavior that levels five professions together, in a session
started by the lead's. Refines D165, D166, D391 and D417.*

- **Why.** The owner's behavior « Balanced jobs » levels the farmer, lumberjack, miner, alchemist and fisherman by one ladder of a
  hundred steps, each a `harvest` node by profession, balanced, the place automatic. Every profession harvested every resource its
  level reaches, so the route stopped on maps for resources far below its level, and the place counted them. The behavior left them
  out by `Excluded` lists, written for each step from guessed levels: fixed at load, they could not follow the real levels, and a
  branch on every profession's level grows past any behavior.
- **Made.** `HarvestSettings.CurrentTierOnly`, off by default so that a profile stored before harvests as it did, advanced, in the
  section What beside the order, shown by profession only, labelled in English, French and Spanish; in a behavior, the `harvest`
  node's value `"CurrentTierOnly": true`. A profession's current tier is the highest level among those of the resources asked for
  that its level reaches (`HarvestTiers`): with the pack of 3.7.14.18, a farmer of 40 is at 40, its 60 still above it; a
  lumberjack of 60 at 60; a fisherman of 30 at 30; a miner of 15 at its first ore, its next at 20. A resource below the tier is
  outgrown, as if left out: a level only rises, so none comes back. One above the level was not harvested already, so in practice
  each profession harvests its best tier. A list harvests its resources whatever their tier, and `Base`'s have none.
- **Where.** The skills a map is harvested for, on the zone and on the way (D439), stopping a journey (D495) and every other zone
  or level of the map (D425, D495), are the zone's floored at the character's levels at each step (`HarvestZone.Floor`); the wait
  for a regrowth too. The tour (`HarvestTour`) weighs it with the levels it is given at each step (D417): a map seen holding only
  outgrown resources is left out, a graphic offering only outgrown skills foretells nothing (`HarvestZone.Foresee`), and an
  outgrown resource holds no map back as it grows. `AutomaticPlace.Reckon` counts no outgrown resource, so that each profession's
  top is its current tier's; the preview's place for each character too. The focus on the map shows no outgrown element as wanted.
- **The tiers are those asked for.** They are the levels of the resources the settings ask for, those left out aside, rather than
  every skill of the profession: a profession whose best tier is left out harvests the one below, rather than nothing.
- **Tested** on `HarvestTiers` (the farmer every 20 levels, the fisherman every 10, the miner's gap, `Base`, a level gained), the
  zone and its tour (a lumberjack of 19 then 20, the ash of level 1 and the chestnut of 20), the place's ranking and tops, the
  activity on the fake game, and the settings' reading. Not seen in game.
