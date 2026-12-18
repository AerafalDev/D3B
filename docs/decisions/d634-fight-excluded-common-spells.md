# The common spells the AI never casts (D634)

A part of [the decisions](README.md); each decision has one line in [the index](../decisions-index.md). The list it widens is
[D621](d621-fight-excluded-spells.md); the common summons the AI already keeps as a last resort, [D503](d503-chaferfu-and-saoul.md).

## D634: The spells the AI never casts may be common spells too, such as the Summoning of Chaferfu

*2026-12-18, outside the roadmap's steps, asked by the owner: « ban non class spells, like chafer summon ». Extends D621.*

- **Why.** D621's settings row offered each breed's spells alone, so a spell every character has, whatever its breed, could
  not be chosen there. The AI already left out any id the list held, the common spells' included: only the app's box lacked them.
- **Made.** The box (`SpellChoices`) offers the common spells too: both spells of each pair the pack gives
  `SpellVariant.CommonBreed`, no breed of its list, named « (Common) » in English, « (Commun) » in French and « (Común) » in
  Spanish, so that « chafer » or « common » finds them. Measured on client 3.8.4.9's pack: 13 pairs, among them the Summoning of
  Chaferfu and of Arachnee, Release and Magnetism, and Weapon Skill. The row's line says so. Nothing changes in the AI or the
  host's setting, which take ids.
- **Not chosen.** Offering every spell of the pack: thousands of monsters' spells no character casts. Offering the spells the
  running bots' characters list: a choice that would come and go with the characters connected.
- **Tested** on the spells offered, a common pair among them, named in English and Spanish. Not seen in game.
