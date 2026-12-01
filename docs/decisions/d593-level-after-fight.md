# The character's level after each fight (D593)

A part of [the decisions](README.md); each decision has one line in [the index](../decisions-index.md).

## D593: The character's level follows each fight's end, whose result names the level reached, and the characters' lines show the bot's before the one last listed

*2026-11-30, outside the roadmap's steps, the owner's "the app should periodically check for the character's level". Builds
D9, D99, D179, D544.*

- **Found.** `CharacterState.Level` was set once, from the server's confirmation of the character's choice, and nothing
  changed it: a character that gained a level in the session kept, for every bot logic that reads it (the hunting ground,
  the group's judge, the dungeons' least level, the automatic harvest's place, the shut maps, the world's criteria) and for
  the app, the level it logged in at. The characters' offline lines also showed the account book's level, the one the
  server last listed, before the bot's.
- **Measured already** (client-game.md, "The end"): a fight's result gives the character's level with its experience,
  which lies between that level's floor and the next's, so the level is the one the fight's experience reached.
- **Made.** `FightEnd.Level` holds the result's level, `null` when it gives none; on the fight's end `CharacterEvents`
  sets `CharacterState.Level` to it, which the bot and the app read at once (the studio's `LevelGained` node among them).
  `CharacterLineViewModel` and the report's sources take the bot's level first, the book's when there is no bot.
- **Settled by the lead.** Read from the server's own message rather than checked periodically: the game has no request
  for the level that D3B knows of, and the fight's end comes as the level changes, not some seconds after. The book is
  not written at each fight: its level is the one the server listed, written again at the next list or choice.
- **Not covered.** A level gained out of a fight, by a quest or an item, waits for the next fight's end: no message of it
  is measured. To measure in a capture: the messages after a quest's experience that raises the level.
- **Rejected.** Polling the level on a timer: no request is known to answer it, and a timer would lag the change it
  polls for. Recording each fight's level in the account book: a write per fight for what the next connection's list
  gives back.
