# The harvest's safe journeys (D591)

## D591: The harvest's journeys go round the sub-areas above the character's level and the maps a group beat it on, crossing the fewest only when no other way leads, a setting on by default

*2026-11-30, outside the roadmap's steps, the owner's ask (the harvest of "Balanced jobs" never attacked, on its place or on its
way); a session the lead started analysed it, and the owner chose a new setting on by default over one off by default or
`SafeLevel` widened. Builds D71, D166, D582.*

- **Measured** on the pack of client 3.7.14.18, read by a throwaway program: 4,190 of the 5,135 monsters carry
  `aggressiveZoneSize` 3, `aggressiveLevelDiff` 50 and `aggressiveAttackDelay` 10,000, among them Astrub's Pious and the
  Kanigs of level 150 to 158 that beat the Pandawa of level 83 thirty-one times in the Dents de Pierre and the Village des
  Kanigs (D582); 883 carry 0. The client's data does not tell an aggressive group from another. Read literally, the monster
  attacking any character at most 50 levels above it, it would leave 138 of the 190 sub-areas where resources grow out for a
  character of level 83, Astrub's among them. A sub-area's highest monster's level less 20, D582's figure, counts the
  scaling monsters at their last grade, 200: the Île de la Cawotte, the Souterrains and the Territoire des Bandits would stay
  out until level 180. A sub-area's own level, which `SafeLevel` reads, follows its monsters: the Dents de Pierre is of level
  150.
- **Measured** on the world graph, on foot, about 330 pairs of maps drawn among those the automatic place could choose: for a
  character of level 83, 42 % of the shortest journeys crossed sub-areas above its level, 904 maps in all; going round them
  left 29, the median journey 6 changes longer, the tenth longest 28; 6 of 338 had no way without one. At level 120, 24 % and
  334 maps, 8 left.
- **Made.** `WorldPathRules.AvoidedSubAreas` and `AvoidedMaps`: entering a vertex of either costs the pathfinder 100,000 over
  its change, more than any path of the graph entering none, so the search crosses the fewest such vertices first, then makes
  the fewest changes, a zaap landed on and an NPC's way counted as a scroll. Nothing becomes unreachable. `BotActivity.JourneyRules`
  lets an activity amend the rules of all its journeys, its banking's too, which `WorldTravel.RulesOf` asks through
  `BotContext.JourneyRules`. `HarvestSettings.SafeJourneys`, on by default, advanced, in the place's section: the harvest's
  journeys go round the sub-areas above the character's level, none while its level is unknown, and the maps a group beat it
  on (D582), but for the sub-areas of its rotation's zones, which the profile chose or `SafeLevel` already keeps safe.
- **Not measured in game.** How much longer the harvest's journeys take with zaaps, and whether an aggression still comes on
  one: to see in the journals, the fights of kind aggression and the travel entries' changes.
- **Rejected.**
  - The client's aggression fields: they set the Pious of Astrub as the Kanigs.
  - The highest monster of a sub-area less 20: the scaling monsters' last grade shuts low sub-areas.
  - Learning in game which maps hold aggressive groups, from the groups seen, the aggressions met or the map's flag of
    aggressive monsters (D236): the most exact, but nothing is measured yet, no capture holds an aggression, and it needs the
    database and perhaps the mapping; later.
  - Maps left out of the graph's search: a character standing in a sub-area above its level, or whose bank lies behind one,
    would find no way at all.
  - `SafeLevel` widened to the journeys, or a setting off by default: the owner's choice.
