# The app's 1.3.0 (D595)

A part of [the decisions](README.md); each decision has one line in [the index](../decisions-index.md). The release before
it is [D589](d589-release-1-2-1.md).

## D595: The app's release after 1.2.1 is 1.3.0, holding the host's fight conduct, the equipment kept out of the bank, the level after each fight, the picker that scrolls and the follower the server did not join, its mapping of format 28 published first

*2026-11-30, the owner's « publish -> release ». Builds D589, D590, D592, D593, D594.*

- **What it holds.** Five pull requests merged into `main` since 1.2.1: the host's choice to allow spectators and to ready
  the AI at once (#465, D590); the equipment kept out of the bank and the guild's chest, a profile setting on by default
  (#466, D592); the character's level following each fight's end (#467, D593); the character and route picker that
  scrolls a long list (#468); a follower the server did not join joining its master's fight, mapping format 28 (#480, D594).
- **Published first.** `mapping-28.binpb` and its checksum on `client-3.7.14.18`, by `scripts/release.cs --publish`; the
  pack stays at format 15 and the schema at 1. The release's three files were fetched and checked by `scripts/embed.cs`
  on `main` at `b051bf4c`. No migration of `d3b.db`: a profile stored before reads `KeepEquipment` on.
- **Tagged.** `v1.3.0` on `main` once this entry is merged and its CI is green.
- **Not measured.** None of it has been seen in game yet: the fights with spectators allowed or the AI ready at once, a
  hunt whose loot drops gear, a level gained in the session, a follower the server did not join.
- **Rejected.** 1.2.2: two new settings, one on by default, and a new mapping format are more than a patch, as D589's
  reason for its own number says.
