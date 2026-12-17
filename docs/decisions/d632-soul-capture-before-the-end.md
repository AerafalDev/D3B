# The soul capture on before the archmonster's death and the fight's end (D632)

A part of [the decisions](README.md); each decision has one line in [the index](../decisions-index.md). The capture it completes is
[D565](d565-capture-gear.md), the mounts spared before their taming [D533](d533-mount-capture.md).

## D632: While a soul stone is worn and the capture's state is off, the AI kills no archmonster and does not end the fight; three turns held without a capture and it fights on

*2026-12-17, outside the roadmap's steps, asked by the owner with a fight's end showing an archmonster killed and no soul: « make
a fix so that the bot only lands the final blow on an archmonster mob after checking if it has the soul capture spell used ».*

- **Why.** D565 left it open: spell 413 puts its caster in state 2 « Capture d'âme » for 2 turns and comes back every 3, and the
  AI struck as it would any monster. A fight whose archmonster died, or that ended, on the turn between two casts captured no
  soul. Measured in the pack of the client 3.8.4.9: the spell's level 2063 asks `HS=2768` (a stone worn) and gives the caster
  effect 950 value 2, duration 2.
- **Made.** On the main's turns and its summons', with `CapturesSouls`, an archmonster among the enemies, state 2768 on the
  character and state 2 not, `FightPlay` spares the enemy archmonsters alive (`FightKnowledge.Spared`, as the mounts of D533)
  and sets the new `FightKnowledge.SparesTheEnd`: the search drops any cast after which no enemy but summons lives
  (`FightTactics.EndsTheFight`), since the souls go to the stone as the fight ends. Both are kept, the archmonster spared too,
  lest the server count the soul at the archmonster's death rather than at the end, which no fight has measured.
- **The way out.** A character's turn held so, with no capture cast in it, is counted; a turn that casts it starts the count
  again. The rule gives one such turn between two casts. At 3 the fight's capture is over (`SoulsOver`) and the archmonster is
  fought, the journal saying so: a capture that cannot come back, AP taken or a stone the server takes but which never puts the
  state, would otherwise leave the fight waiting on it.
- **Unchanged.** No stone worn, a capture the server refused, a follower's turns, or no archmonster: the AI plays as before.
- **Tested** in the engine (the cast that ends the fight dropped, an enemy summon left struck instead) and on the fake game (the
  killing blow held with the capture waiting its interval, struck with the state on, struck anyway after 3 held turns). Not seen
  in game. Left: a group's follower's blows, which this does not hold.
