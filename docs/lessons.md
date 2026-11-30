# Lessons from the C# version

The C# version (`main`, .NET 10 and Avalonia, Windows only) reached harvesting, banking, AI fights, groups and dungeons,
then 1.2.1, in about 620 commits over a month. What it did well is kept; what went wrong is the reason for most of the
rules in `CLAUDE.md` and for the checks below. `main`'s decisions are cited as `main` D-numbers, in its
`docs/decisions-index.md`.

## What went wrong in the process

- **Designs changed after they were coded.** Plugins, then Lua, then blueprints; a gRPC host, then in-process; the
  studio shell built (7c to 7c4) then redesigned (7r) because it was impractical. → Every design is decided with the
  owner first, on a mockup for an interface, and nothing abstract is built without two real users.
- **Features piled up unmeasured.** About fifteen were tested only on a fake game or in headless renders. → A feature is
  done only when the owner measured it in game; the next one waits.
- **Process outgrew the code.** 423 decisions, 1.9 MB of docs, about 400 KB to read before each session, docs drifting
  from the code. → ADRs only for decisions costly to reverse, one short page per domain, `docs/now.md` under a page.
- **Profiles, routes and zones**: too many concepts, tedious to create, rigid, opaque. → Step 3 designs the bot's
  model from scratch.
- **Heavy tooling**: 900 lines of C# hooks, a 17 s build at every turn's end, a CI listing every script by hand. → A
  few short hooks, permissions for hard rules, CI that discovers what it checks.
- **Windows only**: hard-coded `%LOCALAPPDATA%` paths, `StandaloneWindows64` bundles, releases for `win-x64`. → Paths
  through Tauri, six release targets, platform code behind `cfg`.

## What went wrong in play: seven patterns

From 1.0.0 to 1.2.1 about 250 decisions answered reports from the game, and 113 commits are fixes. Each fix closed one
path to a bug and not the rule that would have closed them all. A workstream checks its design against these seven
before its first PR.

1. **An invariant, not a fix per path.** The idle kick was fixed about ten times in ten days (D481 to D576; the owner,
   D518: « faut le corriger une bonne fois pour toutes »). False pauses (D252, D445, D477), walk outcomes (D85, D456,
   D517) and unloading success (D452, D457, D568, D592) went the same way. → A recurring concern gets one system rule,
   tested once, before the first feature that leans on it.
2. **Replace, never add beside.** Two group-following mechanisms stayed live (D431, D476); banking was set both in the
   app and per profile (D405); a zone was added beside the sub-areas (D415); D575 reversed D564 the next day. → A PR
   that adds a mechanism for a need already covered removes the old one, or an ADR says why both stay.
3. **Every remembered fact declares its lifetime.** Shut maps were kept per tour, then per activity (D571, D581);
   refusals per run, then per host (D572); the level was read at login and never again (D593); "inside a dungeon" lived
   in an activity's memory. → Read the server's facts first. Anything remembered declares its scope (connection,
   session, character, world, build) and what invalidates it.
4. **Test the assembly the app runs.** D519's restart never worked through a real profile: the wrapper forwarded 9 of
   27 members, and the same gap broke mount captures and soul stones (D567). → Behaviour tests enter where the app
   enters.
5. **Constants have a provenance and are tuned offline.** About 70 delays in the C# bot, several duplicated; ×2 became
   ×1.25 in two days (D583, D587), 2 spare zones became 5 (D588). → One deadline table per family (ADR 0028), each
   value citing its measure; a planner's constant changes with before and after numbers from a replay or simulator.
6. **The real client is an actor.** It sends its own requests 3 to 135 ms after the bot's and closes what the bot just
   opened (D81, D563, D568, still open on `main`). → The client's reflexes are modelled as data, and the bot waits them
   out.
7. **The owner's session confirms, it does not discover.** 91 items "not measured in game", about 45 tested only on the
   fake game; 24 decisions cite probes thrown away; the first day of groups in game took 21 commits; seven releases in
   three days. → A committed analyzer of journals and captures with fixed indicators runs before each measure in game.

## The lessons, by workstream

Each line: the rule, then how it is checked, then `main`'s evidence.

### All workstreams

- An interface for an unshipped feature is not drawn: no empty section, no placeholder (D544 drew Planning, Combat and
  Variables, then removed them).
- Every visible word goes through the glossary and the `common` namespace for shared labels, in the client's five
  languages, the French in « tu » (ADR 0031). Check: a script fails on a forbidden synonym or a label duplicated under
  two keys. (Route, Trajet and Parcours for one thing; « tu » and « vous » mixed, on `main` and already on `next`.)
- A UI change is seen by the owner in the running app before the next one (D513 to D516 and D540 to D543 were checked
  on headless renders; using the app the same day gave D544 to D549).

### Game

- **The client's reflexes.** A table "after server event X, the client sends Y within T ms", built from captures, and a
  gate: an act sends only once the expected echoes arrived or their time passed. The fake game scripts the echoes.
  Check: on replays, no request of D3B inside an expected-echo window. (D81, D563, D568.)
- **A walk's outcome is the server's last word on the position**, never the first message of a batch. Check: one test
  per measured order (shown, refused, confirmed, all in one batch, unconfirmed); no use from a cell other than the
  server's. (D517: 57 of 101 refused walks arrived in the confirmation's batch.)
- **The player's hand.** The client's automatic requests are data, tested on the whole capture corpus. Check: no false
  pause on captures where only D3B played. (`PlayerActions.cs` grew into a list of exceptions: D252, D366, D445, D477.)
- **The snapshot is fresh.** Each field of the character has the server event that updates it. Check: a replay test per
  field, the level first. (D593.)
- **Server-side options are reconciled**, read and set to the difference at each fight and party event. Check: no join
  refused by a lock on replays. (D471, D476.)

### Bot

- **Unworn equipment stays in the bags by default**, as on `main`. Check: a deposit test with spare gear and the default
  settings. (D592; `next`'s "all but worn + `keep`", `keep` empty, would bank it.)
- **One inventory policy** (keep, deposit, never storable, unknown) for bank, chest, exchange and transfer. Unloading
  succeeds on pods, not on the bank's answers; silence, refusal and a full storage are three outcomes; "still full after
  depositing" is said before the journey. Check: table tests over item categories × settings; a silent bank on the fake
  game. (D452, D457, D568, D592.)
- **Liveness is ADR 0022's watchdog for every run, followers included.** An ended or blocked run stays connected,
  sends nothing and says so loudly (ADR 0032). Check: a 2-hour soak on the fake game dropping one answer a minute; the
  analyzer counts connections closed 1790 to 1799 s after D3B's last request. (D481 to D576.)
- **Progress is toward the goal**, not motion: a run that sends but neither harvests, banks nor reaches new maps for N
  minutes is blocked with its reason, and a repeated cycle of maps counts as no progress. Check: a tour of empty maps
  trips it. (D488: 58 rounds of one mine.)
- **One quiet state.** Stop and Play both bring the character back to it from every busy state (walk, use, dialog,
  exchange, storage). Check: stop at each wait of each action, Play, and the first request goes out within 5 s. (D563,
  D573, D576.)
- **The status line is a contract**: the step, on what, since when, what it waits for and until when, and why it
  blocked. Every act outcome and run state change goes in the History; one click exports a bug report with it. Check:
  each `Reason` and act outcome has its text. (The owner: the bot was opaque. `next` logs in `ipc` only.)
- **One harvest planner**: expected yield per minute from a probabilistic regrowth that forgets, not a bound that only
  rises, and no rule per report. Check: an offline simulator over the journals (harvests per hour, time without a
  request, empty arrivals). (About 23 decisions, D583 to D588; the bound sat at its ceiling, so the miner waited for ore
  already back.)
- **Transfers are idempotent**, computed from the inventory and storage snapshots, with no memory of what was carried.
  Check: kill and resume at every round. (D550 to D580, eight decisions in two days.)
- **One run control component** renders Play, Pause and Stop wherever they appear, through one store action. (Seven
  places started a bot on `main`, D514, D544, D548.)

### Fights and groups

The six pitfalls of the audit stand (a group fight never entered, a follower stuck on a refused map change, invisible
fighters, refused casts looping, turns passed with MP left, endless waits). Besides:

- **One following mechanism per capability** (move, join, ready), one documented fallback and a health check that
  switches. Check: a fake-game matrix, subscribed or not × level under 10 or not × door, zaap, bank, fight. (D431, D447,
  D456 and D476, D477 all live.)
- **A group coordinator with typed messages**, absolute deadlines on the injected clock, and each member's goal derived
  from the server's facts. Check: a deterministic simulation with a follower disconnected and a host restarted in a
  dungeon; no test hangs. (`GroupGate`, tests hung 14 min, D528, D529.)
- **No group wait without a bound**, fighting and healing included. Check: a follower that never finishes healing.
  (D490: 14 connections kicked on 19 November.)
- **One exchange module** with its measured timings in one place and one "to give" list for both sides. Check: replays
  of the group exchanges, one per mule, none empty or cancelled. (D442 to D482 in three days.)
- **The AI says why.** Each choice keeps the rule taken and the candidates refused with their reason, shown in the
  fight's History. Check: the bench prints it, and a turn passed with MP left has its reason.
- **The AI never blocks the relay**: bounded workers with hard deadlines. Check: a load bench of N bots planning
  recorded turns. (D508, D509: 10 s queues, 800 ms searches running 5.5 to 9.8 s.)
- **"Not entered" is an outcome of the fight entry.** (D594.)
- **The group is an object** (the owner's choice, 2026-11-30), designed with the owner on a mockup before its first
  code: its members, its leader, its
  shared settings set once, each member's effective values and state shown, its mode and why. (D430 refused it; the
  follower's inherited settings were invisible, D441, D446, D592; the owner could not tell where each member stood.)

### Studio and data

- **Settings come in shared blocks** (travel, bank, care, fight conduct), each declared once with one default, one
  label, and one place in every blueprint. Check: a test over the given blueprints. (On `main`, heal off and on, 50 and
  70, `LifeShare` 80; "go on full" an enum in one activity and a flag in two; `UseZaaps` in three sections.)
- **A budget of visible settings per block.** A new setting brings its journey and replaces one or goes under Advanced;
  a setting whose meaning changes gets a new id. Every setting a player may change has a row. (About 85 profile
  settings, half the bank's born of one report each; D405 then D436; nine host settings with no row, D590.)
- **Three scopes, each key in one**: the app, the character (its role, such as a mule), the blueprint. An inherited
  value shows greyed with its source, and resets in one click; no boolean only reveals other fields. (D579 put the mule
  in four profiles; D405's `OwnBanking`.)
- **Play a route or a blueprint on a character from its editor**, with no asset in between. (D395: four assets and about
  14 gestures; the shortcut, deferred in D397, never came.)
- **Tokens are the only source** of colours, states included, radii and sizes; a lint rule refuses raw hex and arbitrary
  values, and the existing ones migrate before views are added. (Four clean-ups, D547 to D560, left 244 local styles
  and 12 radii; `next` already has 167 hex colours in 45 files.)
- **One picker**, searchable and inline; dialogs only confirm. (Nine dialogs on `main`, six of them pickers.)
- **A first-run list with live checks** (relay ready, client found, first character seen), gone once done. (D543,
  D544.)
- **The UI runs on a fake host with data**, so any screen can be used at any time.

## What is kept

- The never-list (no detection evasion, no mass accounts, no payment automation, no Shield bypass, no proxy per
  account) and "nothing from the client is committed".
- The relay: the client's `version` file points its `ConfigUrl` at a copy of Ankama's configuration whose connection
  host is the relay on loopback; no injection, no password, restored on stop.
- A readable protocol over an audited per-build mapping; frames not understood pass through; an unknown build stops
  the bot.
- One actor per character over immutable state snapshots, injected time, cancellation and recovery.
- Tests on captures replayed through the relay, property tests for paths and line of sight, a golden-fight bench.
- One fight AI driven by the effects as data, not per-breed scripts.
- The measured references on `main`: `docs/client.md`, `docs/client-game.md` and its decisions
  (`docs/decisions-index.md`), read through `study`.
- **What `main` still learns.** `main` is fixed in maintenance (a protocol change or a blocking bug), and each fix is a
  behaviour of the game measured again, such as D594: a follower the server did not join into its master's fight. The
  workstream it concerns adds a line to its `docs/now/` page, under "From `main`", with the D-number and what `next`
  must do about it, until its design covers it.
- The harvest's measured behaviours, as cases for the planner's simulator: regrowth learned per skill, the richest
  sub-areas in rotation, a zaap only when it saves 5 maps, harvesting on the maps crossed but not on the way to the
  bank, going on full.
- The journal on disk and the bug report (D504), the command palette and the status bar.
- `scripts/fights.cs --turns`, the one committed analyzer of behaviour, which caught the fight regressions (D485 to
  D503): the model for the bench and the analyzer.
