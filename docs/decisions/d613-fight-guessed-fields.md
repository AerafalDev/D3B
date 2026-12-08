# The fight's guessed fields on client 3.8.2.5 (D613)

A part of [the decisions](README.md); each decision has one line in [the index](../decisions-index.md). The guesses it
measures are [D607](d606-migration-3-8-data.md) and [D609](d608-migration-3-8-gameplay.md)'s, the first one corrected
[D611](d611-harvest-use-end.md), the cast history it restores [D179](d176-d208-step-9.md).

## D613: A sequence's author is field 4, the regeneration's end gives the life on 2 and the most on 4, a tackle's list is field 2, and the AP and MP sum holds, measured on a player's fights; mapping format 31

*2026-12-08, the owner's « Oui, tout » after report D3B-2VMS-TY: correct the sequence's author, measure the other guessed
fight pairs on the report's capture, then release. Refines D607, D609 and D611.*

- **Reported.** On app 1.5.1, an Eniripsa of level 196 ended its turns with AP left, the game answering « Impossible de
  lancer ce sort actuellement ». In the report's 14 fights, all won, the server refused 83 of the 171 casts it answered,
  all with text 175, where 3.7 refused 1.4 %; D3B's rules had allowed every one.
- **Measured** (the report's capture, by throwaway readers under `artifacts/studies/` that print counts, not values).
  `SequenceStartEvent` (`jxb`) carries its author on field 4, an int64 in the schema, in each of its 1,816 starts and the
  character's on 455; field 2, which the readable protocol read, never comes. `SequenceEndEvent`'s author is field 3, as
  read. `LifeRegenEndEvent` (`kwa`) sends fields 1, 2 and 4, never 3, and field 4 is never below field 2 in its 15: the
  life is 2, the most 4. `FightTackle`'s 10 tackles carry their list on field 2, none on field 1.
- **Why the bot stood still.** Its sequences' author read 0, so no cast was its own: its history stayed empty and a spell
  of one cast a turn looked castable again. It asked, was refused, asked again, then ended its turn. The life read 0 after
  each regeneration's end, the most being the life.
- **Confirmed as read.** The placement's two lists: the 10 cells D3B asked were all in field 2's, the challengers'.
  `FightIsTurnReadyEvent`'s fighter is the turn's in 133 of 148. The AP and MP sum: 3.8.2.5's server still carries what
  was spent as a negative part, `context`, so the sum is what is left, the sum and `spent` making the character's 11 AP
  each time. Still guessed: `DetailedCharacteristic`'s parts, which D3B only sums, and `PlayerSearch`'s other case.
- **Made.** `author_id = 4`, `life = 2`, `max_life = 4`, `tackler_ids = 2`, each with a test that builds the message from
  its wire numbers and failed on the old ones. Mapping format 31, `mapping-31.binpb` of 3.8.2.5 published beside 29 and
  30. Replayed with it (`fights.cs --live`), D3B's rules foresee all 83 refusals of the capture (56 casts a turn, 25
  intervals, 2 casts on a target) and still allow its 88 casts.
- **Rejected:** retrying another spell after a refusal, which would hide a history that is wrong rather than fix it;
  waiting for further reports to correct the other guesses, when this capture measured them.
