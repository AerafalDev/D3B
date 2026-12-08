# The app's 1.5.2 (D614)

A part of [the decisions](README.md); each decision has one line in [the index](../decisions-index.md). The release before
it is [D612](d612-release-1-5-1.md).

## D614: The app's release after 1.5.1 is 1.5.2, the fight's casts counted again, its mapping of format 31 published first

*2026-12-08, the owner's « Oui, tout » to correct, measure and release. Builds D612, D613.*

- **What it holds.** The fight's guessed fields measured and corrected (D613): the casts a turn and their intervals
  counted again, the life after a regeneration read again; and two timing-sensitive tests made deterministic (#585).
- **Why a patch.** It corrects bugs and adds no setting nor behaviour, as 1.5.1 did by the owner's choice (D612), though
  the mapping's format changes.
- **Published first.** `mapping-31.binpb` and its checksum, uploaded to the release `client-3.8.2.5` beside 29 and 30,
  which 1.5.0 and 1.5.1 keep reading.
- **Known risks.** `DetailedCharacteristic`'s parts and `PlayerSearch`'s other case are still guessed; the guild chest's
  move, following the leader and a party's kick were never seen in a frame. Not seen in game: measured on the report's
  capture, replayed, and in the tests.
- **Tagged.** `v1.5.2` on `main` once this entry is merged.
- **Rejected:** 1.6.0, for the format rule, as in D612.
