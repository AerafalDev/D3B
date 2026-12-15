# The spells the AI never casts (D621)

A part of [the decisions](README.md); each decision has one line in [the index](../decisions-index.md). The AI's conduct it extends
is [D590](d590-fight-conduct.md) and its settings' row [D596](d596-fight-conduct-settings.md); the character's spells it filters,
[D199](d176-d208-step-9.md#d199-the-characters-spells-mapping-format-11).

## D621: A player may list spells the AI never casts, one list for every character

*2026-12-14, outside the roadmap's steps, asked by the owner: « berserk spell on sacri usually leads to dying against mobs, i would
like to have a way to blacklist a spell from being used by a bot ». Extends D590 and D596.*

- **Why.** The AI casts what its search finds best this turn (D199, D220), and a spell whose price comes later, such as the
  Sacrier's Berserk, can lose a fight against monsters that the search does not see coming. The player knows which spells their
  builds should leave alone; the AI had no way to be told.
- **Made.** `FightConduct.ExcludedSpells`, the host's `Fights:ExcludedSpells`, spell ids separated by commas, none by default; a
  value that does not read stops the host, as the conduct's other values do. `ImaginedFights.Of` leaves those spells out of the
  character's own, before every judgement, placement and plan of the fight (`FightPlay`), so that the AI neither casts them nor
  counts on them. A companion's, a summon's and a monster's spells keep theirs, whatever their ids. Each bot reads the list at each
  plan, so that a change applies from its next one.
- **One list, the host's.** The owner chose it over a list per fight profile: a spell's id is its breed's alone, so one list serves
  every character, each leaving out its own breed's; and it covers every fight the AI plays, a fight profile's, a behavior's attack
  on the way (D604), a follower's, which a profile's list would each have to be added to.
- **The app.** A row of Settings, Bots, Fights, « Spells never cast »: the spells listed as chips, each with its remove button, a
  search box offering every breed's spells by name with their breed's (`SpellChoices`, both spells of each pair and the lineages'),
  so that « sacri » finds the Sacrier's, and the reset that empties the list. The names come from the pack once the host runs;
  before, a spell remembered shows as its id. Texts in English, French and Spanish.
- **Left.** The judgement of a group before attacking it (`GroupJudge`, D249) still counts the character's every spell: it reads no
  conduct, and a spell left out only makes it a little hopeful. A breed's spells the pack has no name for show by id.
- **Not chosen.** A list per fight profile, for the reason above. A list of spell names typed by hand: the names change with the
  language and the client, the ids do not.
- **Tested** on the conduct's reading, writing and equality, the imagined fight leaving out the character's spells alone, the
  settings' row (a spell chosen, removed, reset, remembered, read back) and the spells offered by name. Not seen in game.
