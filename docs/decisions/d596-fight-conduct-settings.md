# The fight conduct in the app's settings (D596)

A part of [the decisions](README.md); each decision has one line in [the index](../decisions-index.md).

## D596: The app's settings set the AI's spectators and readiness, applied from each bot's next fight

*2026-11-30, outside the roadmap's steps, asked by the owner as the 1.3.0's announcement told players to write them in
`app.json`; applying them at once chosen by the owner, as the lead recommended it. Refines D590; builds D151 and D405.*

- **Why.** D590's two settings, `Fights:Spectators` and `Fights:ReadyAtOnce`, could be changed only by writing `app.json`'s
  `Host` section by hand, and took effect at the host's next start.
- **Made.** The Settings page, section Bots, has a group Fights below Banking, with one box for each: "Let spectators watch the
  fights" and "Ready as soon as placed", off by default, each with its bar and its reset when on, as the banking's zaaps. A box
  changed sets `Bots.Conduct` and writes `app.json` under `Host` (`FightConduct.ToConfiguration`, a value left off not
  written); the page shows the conduct the host runs with, its command line's included, and one changed while the host got
  ready wins, as the delays do. A box writes its own key alone, so that what the host's command line set for the other is not
  kept in `app.json` for the next starts.
- **Applied at once.** Each bot reads the conduct as its fight's placement starts (`BotActor.ConductOf`, D590), so that a change
  applies from each bot's next fight, a fight already placing keeping the one it read. Nothing else holds it: the host need not
  start again.
- **Tested** on the view model (the bots' conduct and `app.json` after each box, the reset, the conduct the host runs with, the
  one remembered) and on the page drawn headless in English, French and Spanish. Not seen in the running app.
- **Rejected.**
  - Taking effect at the host's next start, as D590 had it: the bots already read the conduct at each fight, as they read the
    delays and the banking (D151, D405), which apply at once; a setting of the same page that waited for a restart would be the
    only one among the bots'.
  - The rows in the Banking group, as #465 suggested: they are not the bank's; a group of their own says what they are.
