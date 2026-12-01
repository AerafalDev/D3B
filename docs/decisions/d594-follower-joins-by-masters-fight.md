# A follower the server did not join, mapping format 28 (D594)

A part of [the decisions](README.md); each decision has one line in [the index](../decisions-index.md).

## D594: A follower the server did not join joins its master's fight by the master's own fight number, read at the fight's start, mapping format 28

*2026-11-30, outside the roadmap's steps, the owner's report of a mule stuck as its master attacked, and the owner's choice,
"Oui, format 28", the lead's recommendation. Builds D431, D435, D448, D471, D475, D476, D579.*

- **Found** on the owner's run of 2026-11-29, 16:59 to 17:21 UTC: a master playing a fight profile and seven followers of
  the "Mule" profile, in a group the game follows (D476). The bots' journals (D504) show each mule entering 17 fights with
  its master; in the last one, which the master attacked a second after changing maps, six mules came in and one never did,
  standing on the map until the run was stopped.
- **Measured** in the game captures of that run (`scripts/capture.cs --messages --frames`, structure only): the stuck mule
  reached the master's new map with it, and its next walk was refused 0.26 s before the attack. When the fight appeared on
  its map, the server joined the six others in the same millisecond, as D476 measured, and not it. No member received any
  word of a member's fight (`PartyMemberInFightEvent`) in the whole run; across the owner's 129 captures of 3.7.14.18,
  none did. The bot's fallback, joining by request a second after the server failed to (D476), waited for that word, which
  also carried the fight's number: in a group the game follows, it could never fire.
- **Measured** for the number, over those 129 captures, without printing a value: `FightStartingEvent`'s field 7 equals
  the number every option update of the fight carries in each of its 3,683 fights, and the fight named by each of the 9
  joins sent. Every fighter receives it once, as the fight starts.
- **Made**, mapping **format 28**: `FightStartingEvent.fight_id`, kept as `FightState.FightId`. The fight a follower joins
  is its master's own, by that number, in its placement and on the map it began on (`FromMapId`); the party's word only
  while the number is unknown. The word stays as long as the follower's context, and one of a fight over or of another
  map hid the master's next, the review's finding. In a group the game follows, the follower still waits a second for the
  server, then joins by request and turns its options on again; a follower whose walk the server holds steps aside first
  (D448), as before. A change of the master's fight number wakes the follower. A join answered by nothing is sent once more, then never: taken from the master's own
  fight, the first may go before the server shows the fight on the follower's map, which was not measured outside a group
  the game follows (the /ship review's finding).
- **Tested** on the fake game: a follower the game follows, its master in an open placement and no word of the party,
  sends its join (red before, green after). The test where the server joins the follower now joins it in the millisecond
  of the attack, as measured, rather than after the master's own placement; the one that asked once now asks twice at most,
  and no longer sends the party's word of another map first, which the master's own fight on the follower's map outruns. Three more: an old word
  of another map or of a fight over does not hide the master's own fight (both red before the precedence), and a master's
  fight begun on another map joins nothing.
- **Not covered.** Why the server did not join the mule: the refused walk is the only difference measured, once. The
  mapping of format 28 must be published on `client-3.7.14.18` before an app that reads it (D24).
- **Rejected.** Reading the number from the fight's options seen on the follower's own map: they also come for other
  players' fights there, and they name no fighter; the master's own fight, in the same host, is unambiguous. Waiting for
  the game to rejoin the follower: the server joins only at the attack. Leaving the format as it is: no message the
  readable protocol has carries the number outside the party's word.
