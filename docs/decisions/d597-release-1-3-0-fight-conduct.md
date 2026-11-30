# The 1.3.0 holds the fight conduct's settings (D597)

A part of [the decisions](README.md); each decision has one line in [the index](../decisions-index.md). The release it
completes is [D595](d595-release-1-3-0.md).

## D597: The app's 1.3.0 also holds the fight conduct set from the app's settings

*2026-11-30, the owner's « faut mettre les dernières modifs dans la release », before `v1.3.0` was tagged. Refines D595;
builds D596.*

- **What it adds.** #483 (D596), merged after D595's entry: the AI's spectators and readiness, set from the app's
  Settings, section Bots, group Fights, saved in `app.json` and applied from each bot's next fight. With it, the 1.3.0's
  fight conduct no longer needs `app.json` written by hand, which its announcement can say.
- **Unchanged.** Nothing published: no format changed, the mapping of format 28 already on `client-3.7.14.18` (D595).
- **Tagged.** `v1.3.0` on `main` once this entry is merged and its CI is green, as D595 said, so that the tag holds #483.
- **Not measured.** The settings page with these boxes was seen only drawn headless, not in the running app nor in game.
- **Rejected.** A 1.3.1 for #483 alone: 1.3.0 is not tagged yet, and a release a few hours after another for one page's
  rows would only make players update twice.
