# A master the player plays by hand still leads (D601)

A part of [the decisions](README.md); each decision has one line in [the index](../decisions-index.md). The group's chain it
refines is [D432](d429-d435-step-10-groups.md).

## D601: A master the player plays by hand still leads its followers; one the app paused holds them where they stand

*2026-12-01, a user's ask for main's last release, the owner's go and choice relayed by the lead session: the default, no
setting. Refines D432 and D66.*

- **Asked.** A player who plays the master by hand wants its mules to keep following it. Until now the player's first
  request paused the master's bot (D66, `PlayerActions`), and a paused master held its followers where they stood (D432),
  as the app's pause button does.
- **Made.** The bot tells the two pauses apart: `BotActor.IsPlayedByHand` is set as the player's request pauses it, and
  cleared by the app's pause, which then holds the group, and by the resuming. A master played by hand still leads
  (`BotSeen.Leads`): its followers copy its walks, change maps after it, join its fights by request, the AI playing them,
  and go to the door of the dungeon whose room it stands in, since no activity of the master's knows it then. A master the
  app paused, after a fight or at once, or disconnected, holds them as before. On the map the boss's win leads to, which is
  no room, the dungeon the follower is in names the master's while the master is inside it.
- **Made: the app.** A character played by hand is in a run state of its own, `RunState.PlayedByHand`: the run block, its tab,
  the properties and the command palette offer play, which resumes it, pause, which holds its group, and stop. Before, a
  paused character offered no pause, and nothing in the app could hold a hand-played master's group.
- **Not changed.** The master's own bot does nothing while the player plays it: no gate, no invitation, no fight's
  options. Its fight is the player's; a follower joins it once the server says it is open (D471), and is not waited for
  before the player says ready. The group's gate holds only the bot's own requests, never the player's. Tested on the fake
  game, not seen in game.
- **Rejected.**
  - A setting of the follower's or of the master's profile: the owner chose the default.
  - The master's bot leading as a bot while played by hand, inviting its followers and holding its own requests: the
    player's requests go past the gate, and the bot would act beside the player (D66).
