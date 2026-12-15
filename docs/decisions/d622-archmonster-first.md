# The archmonster first on its map (D622)

A part of [the decisions](README.md); each decision has one line in [the index](../decisions-index.md). The soul stones it extends
are [D565](d565-capture-gear.md), the hunt's choice of a group [D236](d209-d252-step-9.md) and [D387](d369-d389-step-7.md), the
harvest's attacks on its way [D604](d604-harvest-attacks-on-the-way.md).

## D622: A profile capturing souls attacks a group holding an archmonster before every other group of the map it stands on

*2026-12-14, outside the roadmap's steps, asked by the owner: « if there's an archmonster on the map, the bot should prioritize
this mob over every other mob in this very same map ». Numbered D622 because the open branches already hold D617 to D621.*

- **Why.** The hunt attacked the nearest group its settings allow, and the harvest the nearest it is asked to; an archmonster's
  group further away waited for a fight against a nearer one, and another player, or its own walk, could take it meanwhile. An
  archmonster is rare, the reason a profile captures souls.
- **Made.** With `CaptureSouls` on, `FightActivity` and `HarvestAttacks` order the map's groups by whether one holds an archmonster
  (`SoulCapture.HoldsArchmonster`, a monster flagged `IsMiniBoss`, as for the stone, D565), then by distance as before. Without the
  option, nothing changes.
- **Kept.** The order only: a group still has to pass what the settings ask (`GroupJudge.Allows` for the hunt, the monsters named
  and the AI's odds for the harvest), so an archmonster outside them is not attacked, and nothing chooses another map.
- **Tested** on the hunt and the harvest, a plain group nearer and an archmonster's further: the archmonster's attacked with the
  option, the nearer without. Not seen in game.
