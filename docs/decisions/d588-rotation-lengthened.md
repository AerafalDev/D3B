# The rotation lengthened rather than wait (D588)

A part of [the decisions](README.md); each decision has one line in [the index](../decisions-index.md).

## D588: When every zone of the harvest's rotation would wait, even hurried, five more sub-areas lengthen it once a run, the richest reachable it lacks, the quarter of the richest not asked

*2026-11-28, outside the roadmap's steps, the owner's « faudrait add 2 zones en + quand les autres sont déjà faites », then
« même 5 zones plutôt que 2 ». Refines D391, D587; builds D166, D586.*

- **Why.** With D391's defaults the rotation holds the whole pool, the ten richest sub-areas the character reaches, those under a
  quarter of the richest left out; a character with few rich sub-areas, the miner of D587, had nowhere else to go once all of
  them grew back, and waited, even after D587's hurry.
- **Made.** When `HarvestRotation.Next` and then `Hurry` find no zone, before the wait, the activity adds to the rotation the
  `HarvestRotation.Spares` (5) richest sub-areas of the ranking it lacks and the character reaches (`PlaceRotation.Beyond`),
  without the pool's quarter of the richest, and goes on to the nearest of them. It does so once a run (`Restart` lets it again);
  the zones added are marked `HarvestRotationZone.Spare` and kept when the rotation is drawn again, so that the next round does not
  wait as the first did. Only for the place the activity chooses, and not for a rotation of 1, which is the owner's choice to stay
  in the richest. The journal says which sub-areas were added (`RotationLengthened`).
- **Settled by the lead.** Once a run rather than each wait: added each time, the rotation would grow to poorer and farther
  sub-areas every round. The next richest rather than drawn: they are what the character loses least on. No floor: the miner's
  pool is small precisely because the floor leaves the rest out.
- **Not measured, tested on the types only** (`PlaceRotation.Beyond`): the waits and harvests an hour once it runs, and whether
  the journeys to the poorer sub-areas cost more than the wait they spare. To see in the journals: `RotationLengthened`, then the
  silences over 20 s.
- **Rejected.** A longer pool for every rotation: the rotation would go to the poorer sub-areas while the rich ones are ready.
