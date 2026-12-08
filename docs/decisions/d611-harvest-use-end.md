# The end of a use on client 3.8.2.5 (D611)

A part of [the decisions](README.md); each decision has one line in [the index](../decisions-index.md). The guessed pairs it
corrects are [D607](d606-migration-3-8-data.md) and [D609](d608-migration-3-8-gameplay.md), the use it ends
[D29](d024-d033-step-2.md) and [D75](d064-d090-step-4.md), the mapping's formats [D45](d034-d063-step-3.md).

## D611: The end of a use carries its skill on field 1 and its element on field 3, measured on the players' reports, and the mapping goes to format 30

*2026-12-08, the owner's « corrige fix tests et re publish release » after two players' reports, D3B-Z4CE-7C and
D3B-WCHQ-YF. Refines D607 and D609.*

- **Reported.** On app 1.5.0, a miner went idle after one iron node, and a harvester froze at its first nettle in the
  Plaines de Cania. Every use the two journals record on 3.8.2.5 ends `NotEnded`.
- **Measured** (the two reports' captures and one of the owner's, 12 ends of a use, counted by a throwaway reader under
  `artifacts/studies/` that prints no value). The server sends `InteractiveUseEndedEvent` (`ixc`) 3 s after the start,
  as in 3.7. Its field 3 equals the start's element 12 times out of 12, its field 1 the start's skill 12 times out of 12,
  and its field 2 never comes. The readable `.proto` had kept 3.7's numbers, element 1 and skill 2, one of D607's nine
  guesses, which the client's code could not settle since it never reads the message.
- **Why the bot stood still.** The skill read 0, so `ElementUse` never saw its end and gave up after the duration and its
  margin, and the character's state kept its use, so every later use was `Busy` and sent nothing. The regrowths were
  never learned either.
- **Made.** `element_id = 3`, `skill_id = 1`. A test in `ElementUseTests` builds the end from its wire numbers, not from the
  readable message, and fails on the old ones. A change to the readable protocol changes the mapping's contract, so the
  mapping goes to format 30: `mapping-30.binpb` of 3.8.2.5 is published beside `mapping-29.binpb`, which app 1.5.0 keeps
  reading.
- **Rejected:** matching the end on the element alone, which hides a wrong number rather than fixing it and would take
  another actor's end on the same element for the bot's; keeping format 29 and replacing its file, which would make
  1.5.0 refuse its mapping at start, since the file records the readable protocol's digest.
