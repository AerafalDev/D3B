# The app's 1.4.0 (D602)

A part of [the decisions](README.md); each decision has one line in [the index](../decisions-index.md). The release before
it is [D595](d595-release-1-3-0.md).

## D602: The app's release after 1.3.0 is 1.4.0, main's last, holding the dungeon's rooms attacked again, the harvest's safe journeys and current tier, the keepers' other wordings and a master played by hand still leading, its pack of format 16 published first

*2026-12-01, the owner's « prépare la release », main's last release before it holds only protocol changes and blocking bugs
(development moved to `next`). Builds D595, D598, D599, D600, D601.*

- **What it holds.** Six pull requests merged into `main` since 1.3.0: a dungeon room's groups attacked again when the walk
  to them went unconfirmed, and an activity begun on the map the boss's win leads to leaving by its NPC (#507, D598), the
  fix of a user's report of a dungeon fight restarting; the harvest's journeys going round the sub-areas above its level, a
  setting on by default (#539, D599); a harvest by profession taking only each profession's current tier and up, a setting
  off by default (#540, D599); the keepers' other wordings for a key or the keyring, a user's report of the Cache de
  Kankreblath (#558, D600); followers still following a master the player plays by hand, and the app's pause offered on it
  (#559, D601); the test of the harvest's advanced settings listing both of D599's (#560).
- **Published first.** `data-16.pack` and its checksum on `client-3.7.14.18`, by `scripts/release.cs --publish`, extracted
  on `main` at `c3a1c6bb`; the schema stays at 1 and the mapping at 28. The release's three files were fetched and checked
  by `scripts/embed.cs` on `main` at `c3a1c6bb`. No migration of `d3b.db`: a profile stored before reads `SafeJourneys` on
  and `CurrentTierOnly` off.
- **Tagged.** `v1.4.0` on `main` once this entry is merged and its CI is green.
- **Not measured.** None of it has been seen in game yet: a dungeon room whose attack walk the client did not follow, the
  harvest's journeys and tiers, a keeper's other wordings, a master played by hand with its followers.
- **Rejected.** 1.3.1, the number first asked: two new settings, one on by default, and a new pack format are more than a
  patch, as D589 and D595 have it; the owner chose 1.4.0.
