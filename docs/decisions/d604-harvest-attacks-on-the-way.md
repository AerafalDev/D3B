# The harvest attacks the groups it is asked to on its way (D604)

A part of [the decisions](README.md); each decision has one line in [the index](../decisions-index.md). The harvest on the way it
extends is [D439](d439-harvest-on-the-way.md), the fights the harvest meets [D144](d126-d175-step-6.md) and
[D481](d481-harvest-losses-go-on.md), the maps lost to a group [D582](d575-d579-owner-report-26-november.md), the route's fight
[D384](d369-d389-step-7.md) and the soul stones [D565](d565-capture-gear.md).

## D604: A harvest may attack, on the maps it stands on anyway, the groups holding a monster its profile names, then go on where its tour was

*2026-12-03, outside the roadmap's steps, asked by the owner for the behavior « Balanced jobs », in a session started by the lead's.
Extends D439 and D565; refines D144 and D582 for the harvest's own attacks.*

- **Why.** The owner levels a character of 41 by « Balanced jobs », `harvest` nodes on chosen sub-areas, and wants it to capture the
  archmonsters it happens to pass, its path unchanged: a fight profile lists the 105 mainland archmonsters whose highest grade is
  at most 50. The shipped bot could not: a harvest attacked nothing, a behavior's condition sees no group, and a state that fires
  on every map would cut the harvest each time and may draw its tour again.
- **Made.** `HarvestSettings.AttackMonsters`, the monsters by id of which a group must hold one, empty by default so that a profile
  stored before harvests as it did; `AttackLeastMonsters` and `AttackMostMonsters`, 1 and 8; `AttackOnlyWinnable`, on; and
  `CaptureSouls`, off. All advanced, in the section Care and fights, shown while the AI plays the fights, labelled in English, French
  and Spanish; in a behavior, the `harvest` node's values under those names. With no monster named, or the AI not playing the fights,
  nothing changes.
- **Where.** `HarvestAttacks` picks the nearest group of the map the character stands on that the settings let through
  (`MapFight.Allows`, as a route's fight, but none when no monster is named) and that the AI expects to beat (`GroupJudge.Beats`,
  D249, by levels before the server gave the characteristics, its `FightTactics` built at the first group judged). The step attacks
  it before anything is harvested there, after the upkeep, on the zone's maps and on those its journeys cross, but never in the haven
  bag or on a map a group beat the character on (D582); a journey of the tours stops on a map it crosses that holds one, as it does
  for a resource (D439). Nothing chooses a map for a group: no journey goes out of its way, and the journey to the bank stops
  nowhere, as before; the journey back from it is a tour's, so it stops as the others do. The walk onto the group and the attack are
  the route's (`MapFight.AttackAsync`, made public). A group the server answers no fight for, or the AI turns away, is left for the
  visit.
- **The fight.** A step that sent an attack began its own fight: `FightKind.Attack`, counted with the others on the card, « Groupe
  attaqué » while it lasts, « un groupe que la récolte a attaqué en chemin » in the journal, and something done for the tour's
  going round (`HarvestTour.Attacked`, D488). The AI plays it as every fight of the harvest. Won, the harvest goes on whatever
  `AfterFight` says, since its own attack cuts none of its steps, as the hunt's fights; lost, `AfterLostFight` answers it and the
  life is regained first (D481), but the map stays in the tours, a group chosen saying nothing of the map's own (D582 is for
  aggressions), and its groups are attacked on no more for the run, a restart after a failure (D519) included.
- **Resumed where it was.** The fight leaves the character on the map it began from: the next step goes on with the same tour, the
  same zone of the rotation and the same map, which is harvested then gone through or crossed as before. Nothing is drawn or
  ordered again.
- **Souls.** With `CaptureSouls`, before a group holding an archmonster the character wears the smallest soul stone it carries
  that captures the group's highest level (`SoulCapture.StoneFor`, D565), and the AI casts the capture (`CapturesSouls`). The
  empty stones are kept out of every banking, whatever goes to the bank (`Keeps`); the filled ones go as the deposit says.
- **Not chosen.** A detour to a group seen on a neighbour map: the owner asked for the path unchanged. Honouring `AfterFight` for
  the harvest's own attacks: a pause after each capture would defeat the ask. Shutting the map an attack was lost on: the map's
  resources are still worth the tour. The hunt's mount nets: not asked.
- **Tested** on `HarvestAttacks.Allows`, the settings' reading and checks, and the activity on the fake game: no group attacked by
  default, a group named attacked before the tree, one without a monster named left, the AI's cut and its absence, a journey
  stopping for a group on a map it crosses and going on without one, the harvest going on on the same map after a won attack whatever
  `AfterFight` says, a lost attack leaving the map in the tour, a group the server answers nothing for, the stone worn, the empty
  stones kept from the bank. Not seen in game.
