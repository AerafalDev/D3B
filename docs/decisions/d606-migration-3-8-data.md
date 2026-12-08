# The 3.8 migration's tools and data (D606)

A part of [the decisions](README.md); each decision has one line in [the index](../decisions-index.md). The first of the
four sessions that move D3B from client 3.7.14.18 to 3.8.2.5.

## D606: The tools read client 3.8.2.5, its pack goes to format 17 for the Relative zones, and a variant of six spells is left out

*2026-12-08, roadmap session 3k (a), the owner's plan of four sessions for Ankama's 3.8 (tools and data, protocol, gameplay,
release); the lead's choices within it. Builds on D11, D27, D33, D187.*

- **Found** (`scripts/schema.cs` on the installed final client, 3.8.2.5, `Environment=release`). The schema failed on
  message `kxt`, whose `map<bool, string>` had no codec: Cpp2IL lifts only the first 260 bytes of its static constructor,
  though no method it knows starts there, and the calls to `FieldCodec.ForBool` and `ForString` come after. Message `hje`,
  of the same shape, is lifted whole and reads.
- **Made.** A map's key or value whose C# type protobuf writes one way only, `bool`, `string`, `bytes`, `float` or
  `double`, is taken without its codec when none is read (`FieldEncoding.SoleOf`); a codec read still has to fit, and an
  `int` or `long` without one still fails. Only `kxt`'s map needs it. The schema: 172,773 bytes, SHA-256 `8b9c2f99…`.
- **Found** (`scripts/extract.cs`). The client's `SpellZoneShape` names `Relative`, `c` (99), and no shape behavior class
  implements it. Its zones list up to 494 entries, signed numbers from -24 to 12, no cell of the map, where a zone's count
  was a byte. Spell variant 743 holds six spells of no breed (19); every other variant, 453, pairs two.
- **Made.** `SpellZoneShape.Relative`, which `SpellZones` gives no cell until its geometry is read in step (c);
  `SpellZone.CellCount` on two bytes, pack format 17; the extraction leaves out a variant of more than two spells and names
  it in its summary. Format 17 is published with the release of step (d), so step (c) may still change its layout.
- **Measured.** The pack of 3.8.2.5 against 3.7.14.18's, table by table ([client.md](../client.md#client-3825)): 15,688
  maps against 17,623, none of the 1,965 gone on the world graph; 20 breeds; 207 dungeons.
- **Rejected:** keeping a zone's count on a byte and cutting a `Relative` zone's list, which loses what step (c) must read;
  `SpellVariant` widened to a list of spells now, a model chosen before anyone knows how the client uses variant 743;
  following Cpp2IL's lift of `kxt` past its end, deep in a library D3B does not own, for one map whose encoding is not in
  doubt.

## D607: The readable protocol takes client 3.8.2.5's numbers, pinned by the client's code, and its mapping holds without captures

*2026-12-08, roadmap session 3k (b), the owner's plan of four sessions for Ankama's 3.8. Supersedes D42 and D43 where
they hold that the obfuscation keeps every field's number; builds on D11, D47, D54, D55, D60, D606; answers Q17's
first half and leaves it the rest.*

- **Measured.** 3.8.2.5 renames every obfuscated type and reshuffles every message's field numbers, the beta 3.8.7.16's
  too, adding and removing fields: the answer to Q17's first half is that a build changing its schema renumbers the game's fields. The
  envelope's oneof is now response 1, request 2, event 3, and its other fields are gone. The connection phase keeps its
  numbers; its character's breed becomes an int32. Ankama adds decoy fields, 200 in this build, which `ca` marks.
- **Made.** The readable `.proto` files carry 3.8.2.5's numbers. A request's field that 3.8 drops is removed, with the
  types only it used. A field that changes type takes its new one: `MapInformationRequest.map_id` int32,
  `FightJoinEvent.placement_time` int32, and `ObjectObtainedEvent.origin` an int32. A buff's triggers, now a message the bot
  never read, are left out. `Pins/3.8.2.5.json` pins 235 readable messages. `mapping.cs -- --without-captures` pairs 277
  messages with no failure and writes a mapping of format 29; with no pins it pairs 91.
- **How the pins were found.** The schema's original names, and nested types' original names, come first. Next come the
  beta's hand names, carried to the final by namespace and name length rather than by `ca names carry`, which disagreed
  on about a third of the protocol messages it carried. Last, structure. Every field the structure left open, in 123
  messages, was settled by reading the client's code: the builder of a request, or the handler of an event and the fields
  it touches: 91 by the code, nine by a guess, which client.md lists, the rest by structure.
  The code also corrected five pins: `ExchangeObjectMoveRequest` is `kew`, `PartyFollowMeRequest` `iml`,
  `FightNewRoundEvent` `jzd`, and the interactive's error and end are `ixf` and `ixc`.
- **Consequence.** `main` no longer reads 3.7.14.18: its numbers are gone with D42. The app's 1.4.0 and the release
  `client-3.7.14.18`, mapping 28, stay as they are. Until the owner's captures on 3.8.2.5 check the guesses with anchors
  (D428), the host may run with the static mapping only for those captures, with every bot idle.
- **Rejected.** Keeping 3.7's numbers and pinning each field's 3.8 number, then rewriting numbers on the wire for every
  frame (the translation's own remark, D47). That is the right model if every build reshuffles, as Q17 now says, but it is
  a new translation layer and not this session's step. The decision is left to the owner, before the next update: Q17 keeps that part.
  Trusting `ca names carry` for protocol messages was also rejected: on the 818 pairs it could check, it put events on
  requests.
