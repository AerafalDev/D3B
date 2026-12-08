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
