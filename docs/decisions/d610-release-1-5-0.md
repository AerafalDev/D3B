# The app's 1.5.0 (D610)

A part of [the decisions](README.md); each decision has one line in [the index](../decisions-index.md). The release before
it is [D602](d602-release-1-4-0.md).

## D610: The app's release after 1.4.0 is 1.5.0, playing client 3.8.2.5, its files published first

*2026-12-08, the owner's go (« go ») on the lead's recommendation of 1.5.0, after D609. Builds D589, D595, D602, D606 to
D609.*

- **What it holds.** Every pull request merged into `main` since 1.4.0: a keeper or an exit's NPC who tells a story heard
  out first (#574, D603); a harvest attacking the groups its profile names on its way, a setting empty by default (#575,
  D604); the migration to client 3.8.2.5, its tools and pack of format 17 (#578, D606), its protocol pinned and
  renumbered with mapping 29 (#579, D607), its gameplay, the relative zone and the Bellaphone's lineages (#580, D608), and
  `ClientVersion` 3.8.2.5 (#582, D609); `capture.cs` reading the envelope by the readable numbers (#581). D605 changed
  only docs.
- **Why minor.** A new setting, a new pack format and a new mapping format make a minor release, as D589 and D595 have
  it. The app now plays only 3.8.2.5, Ankama's build of 2026-12-08; no stored profile,
  route or setting is dropped, though their maps are not yet checked against the new pack (the plan's step 10).
- **Published first.** The release `client-3.8.2.5` with `data-17.pack`, `schema-1.binpb`, `mapping-29.binpb` and their
  checksums (D609), fetched and checked by `scripts/embed.cs`.
- **Known risks**, as D609 lists them: nine guessed field pairs, the AP and MP sum, and the guild chest's move, following
  the leader and a party's kick never seen in a frame, corrected when a bot meets them; the Source's keepers unanswered
  (D608). Not seen in game on 3.8.2.5.
- **Tagged.** `v1.5.0` on `main` once this entry is merged and its CI is green.
- **Rejected:** 2.0.0, when no stored profile, route or setting breaks; 1.4.1, when the release adds a setting and
  changes the pack's and mapping's formats.
