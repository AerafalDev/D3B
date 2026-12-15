# The harvest's lower tiers on the way (D617)

A part of [the decisions](README.md); each decision has one line in [the index](../decisions-index.md). The current tier it extends
is [D599](d599-harvest-current-tier.md), the harvest on the way [D439](d439-harvest-on-the-way.md) and the attacks on the way that
it mirrors [D604](d604-harvest-attacks-on-the-way.md).

## D617: A harvest taking only the current tier may take the lower tiers on the way, where it stands or crosses anyway

*2026-12-11, outside the roadmap's steps, asked by the owner for the behavior « Balanced jobs ». Extends D599 and D439, as D604 did
for the groups.*

- **Why.** « Balanced jobs » takes each profession's current tier alone (D599) on sub-areas ranked for the profession it levels, so
  that the route goes where the best resources grow. The owner asked for the lower tiers too, but only « if they come across, just
  like it happens with arch monsters » (D604). The shipped bot could not: a resource was wanted or not, and a wanted one makes the
  maps holding it worth a tour's journey, the detour the current tier was there to stop.
- **Made.** `HarvestSettings.LowerTiersOnTheWay`, off by default so that a profile stored before harvests as it did, advanced, in
  the section What under the current tier, shown by profession with the current tier alone, labelled in English, French and
  Spanish; in a behavior, the `harvest` node's value `"LowerTiersOnTheWay": true`. It means nothing without `CurrentTierOnly`.
- **Where.** The step's own targets: what the map the character stands on is harvested for, in the zone or out of it, and what a
  journey of the tours stops on a map it crosses for (`HarvestActivity.TakenOf`), take the outgrown skills back, after the others
  (their priority raised past every order's), so that a fight or a full bag cuts what is worth least. Everything else stays as
  D599 made it, on the floored skills (`TargetsOf`): the tour's probable maps, its forecast and its growing maps, the other zones
  and levels of a map (D425, D495), the stay for a resource grown back as the journey leaves (D495), the wait for a regrowth, and
  the automatic place. No journey goes out of its way for a lower tier, and the journey to the bank stops nowhere, as before.
- **Counted on the way.** A lower tier harvested on a map of the zone counts as a harvest on the way (`HarvestTour.HarvestedOnTheWay`):
  something done for the tour's going round (D488), nothing of the zone's, so that a zone swept for its current tiers and giving
  only lower ones still waits as one swept for nothing (D128).
- **A switch, not a list.** The tiers follow the professions' levels as they rise (D599), so a switch keeps the lower tiers on the
  way without a list to write again at each level; a list of resources on the way, as `AttackMonsters` is of monsters, would have
  to. A resource left out by `Excluded` stays out: it is not asked for, so it has no tier.
- **Not chosen.** A list of resources taken on the way, for the reason above. Staying on a map for a lower tier grown back as the
  journey leaves it (D495): that is waiting for one. Counting them in the place's ranking: the place is where the current tiers grow.
- **Tested** on the settings' reading, writing and visibility, and the activity on the fake game: a lower tier harvested on the map
  the character stands on, and a journey stopping for one on a map it crosses only with the setting on. Not seen in game.
