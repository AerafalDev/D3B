# The app's 1.2.1 (D589)

A part of [the decisions](README.md); each decision has one line in [the index](../decisions-index.md). The release before
it is [D585](d585-release-1-2-0.md).

## D589: The app's release after 1.2.0 is 1.2.1, holding the resources no bot saw counted, the harvest that hurries and the rotation lengthened rather than wait

*2026-11-28, the lead session of the owner's « fais une release », then « c'est merge fais la release » on the lead's
recommendation of 1.2.1. Builds D585 to D588.*

- **What it holds.** Three pull requests merged into `main` since 1.2.0: the automatic place counting a resource no bot saw
  (#461, D586); the harvest that hurries rather than wait, its bound from below a quarter over the shortest (#462, D587); the
  rotation lengthened by five sub-areas rather than wait (#463, D588).
- **Nothing to publish first.** The pack stays at format 15, the schema at 1 and the mapping at 27 on `client-3.7.14.18`; the
  release's three files were fetched and checked by `scripts/embed.cs` on `main` at `72abe326`. No migration of `d3b.db`.
- **Tagged.** `v1.2.1` on `main` once this entry is merged and its CI is green.
- **Not measured.** None of it has been seen in game yet: the sub-areas the unseen resources send the bots to, the miner's
  waits and harvests an hour, the sub-areas the rotation is lengthened with.
- **Rejected.** 1.3.0: three corrections of the harvest, no new option and no new format, are a patch.
