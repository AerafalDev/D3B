# The dungeon's boss room and its exit, again (D598)

A part of [the decisions](README.md); each decision has one line in [the index](../decisions-index.md). The rooms and the exit it
corrects are [D525 and D526](d520-d523-dungeons.md).

## D598: A room's groups that began no fight are attacked again before the room is won, the last room's failing the run, and an activity begun on the map the boss's win leads to leaves by its NPC

*2026-11-30, a fix from the owner's journal of Kardorim (dungeon 90), a session started by the lead's to fix it. Refines D525;
supersedes the last rejection of D526.*

- **Found** (the owner's journal of 30 November, a character alone, `UseZaaps` off). In rooms 1 to 4 the walk to the group
  arrived in about 1 s and the fight began 40 ms later. In the boss room, moved there at the fourth room's win, the walk was
  shown and never confirmed (4.5 to 7 s, `NotConfirmed`), no fight began, and D525 took the room as won: every room won, the
  exit was sought there, and the run failed on « no NPC of the last map ». Its restarts walked from the cell the unconfirmed
  walk ended on, to a group that had moved, and were refused in 40 ms. The same happened once in room 4, whose next room no
  way leads to. Why the client did not follow that walk is not measured.
- **Found.** After a pause, a reconnection or a restart of the host, the activity began on the map the boss's win led to
  (152835072) knowing no dungeon it was in: it travelled to the door, and no way leads there (`NoPath`, three times, then
  shut). The same activity that won the boss left in 7 s.
- **Made: the rooms.** Before a room's groups are attacked, a walk the client did not follow is let go of (D89). A room where
  no fight began and that still shows groups is not won: its groups are read anew and attacked again after 2 s, not measured,
  up to 3 times in a row. Then D525 holds where a room is left to win, the room won and the next walked to; in the last room,
  the boss's, the run fails saying no group could be attacked, rather than seeking an exit there, and a restart tries again.
- **Made: the exit.** On a map of the dungeon's sub-area that is no room, entrance or exit, the activity leaves by its NPC
  when it ran that dungeon, as before, or when the map shows an NPC who is no banker, whatever it ran: the dungeon is then the
  one it is in.
- **Rejected.**
  - The final map known from the sub-area alone, which D526 rejected for the fight maps: a fight map is never stepped on by the
    activity, but the sub-area of a test world, or of a dungeon whose sub-area holds a map outside, would be taken for one.
  - A longer wait before every room's first attack: the rooms 1 to 4 were attacked at once, and only the boss room's walk failed.
  - The room left won after the retries in the last room too: its exit is not there, and the failure's words would mislead.
