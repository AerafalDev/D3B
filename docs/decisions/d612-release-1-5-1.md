# The app's 1.5.1 (D612)

A part of [the decisions](README.md); each decision has one line in [the index](../decisions-index.md). The release before
it is [D610](d610-release-1-5-0.md).

## D612: The app's release after 1.5.0 is 1.5.1, the harvest's end read again, its mapping of format 30 published first

*2026-12-08, the owner's « re publish release » and choice of 1.5.1 over the lead's recommendation of 1.6.0. Builds D589,
D595, D610, D611.*

- **What it holds.** The end of a use read with 3.8.2.5's numbers (D611): on 1.5.0 every harvest stopped after its first
  resource.
- **Why a patch.** It corrects one bug and adds no setting nor behaviour. The mapping's new format would make it a minor
  release by D589 and D595's practice; the owner chose 1.5.1 so that players read it as the fix of 1.5.0.
- **Published first.** `mapping-30.binpb` and its checksum, uploaded to the release `client-3.8.2.5` beside
  `mapping-29.binpb`, which 1.5.0 keeps reading (`release.cs --publish`, after its dry run).
- **Known risks**, as D609 lists them less the end of a use: eight guessed field pairs, the AP and MP sum, the guild
  chest's move, following the leader and a party's kick, corrected when a bot meets them. The fix is not seen in game:
  measured on the reports' captures and in the tests only.
- **Tagged.** `v1.5.1` on `main` once this entry is merged and its CI is green.
- **Rejected:** 1.6.0, the format rule's number, which the owner declined for a fix and nothing more.
