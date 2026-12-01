# Spectators and the readiness, the host's choice (D590)

A part of [the decisions](README.md); each decision has one line in [the index](../decisions-index.md).

## D590: The host may let spectators watch the AI's fights and leave out the pace before its readiness, both off by default

*2026-11-30, outside the roadmap's steps, proposed by a contributor: a player who wants the AI's fights open to spectators, and
its readiness a little sooner. Refines D202, D216, D471; the default keeps both as they are.*

- **Why.** D216 has the AI refuse spectators in every fight it sets up, alone or leading a group, and D202 paces each of its
  actions, the readiness among them, so that the player sees what it does. Both are the owner's choices for the owner's game;
  a player who lets others watch, or who does not watch the placement, has no way to change either.
- **Made.** `FightConduct`, in `D3B.Bot.Fights`, read once as the host starts from two settings of its configuration, off by
  default: `Fights:Spectators` and `Fights:ReadyAtOnce`, a value that is not true or false stopping the host, as a delay out
  of its bounds does (D151). `Bots.Conduct` holds it, and each bot reads it through `BotActor.ConductOf` as its fight's
  placement starts.
  - `Fights:Spectators` true: the AI still closes a fight alone to other players and leaves a master's to its party, but no
    longer refuses spectators; a fight the server kept refusing them from the last, as it keeps a leader's options (D471), is
    opened to them, by the same toggle shown only when the fight shows it otherwise. A follower still sets no option.
  - `Fights:ReadyAtOnce` true: the AI says it is ready as soon as the server answered its placement, without the fight's pace
    before it (`Delays:FightAction`), still only while the fight is in its placement. The pace before the options and the
    placement stays, so that the player still sees the move.
- **In the app.** Both are the host's settings, kept in the app's `app.json` under `Host` as the others are; no row of the
  settings page sets them yet, which a later change may add beside the banking's (D405).
- **Tested** on the test game: the options toggled with spectators let in, a fight kept refusing them opened, and the
  readiness sent with the clock standing still. Not measured in game.
- **Rejected.** A delay of its own for the readiness, from zero: the delays are each raised from their measured least, never
  lowered (D151), and one that could be lowered would be the only one. Leaving the placement's pace out too: the move is what
  the player watches.
