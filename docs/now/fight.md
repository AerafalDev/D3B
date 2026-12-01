# Now: fights, then groups and dungeons

_Updated 2026-12-01._ Only this workstream's sessions edit this page (ADR 0027); [docs/now.md](../now.md) is the index.
Under 150 lines (`bun run rules`). Its checklists are named `fight-…`; at most two open before a new feature PR.

Owns `src-tauri/src/fight` (the state, rules and AI, ADR 0030), `game/fight/`, the fights' nodes and behaviours
(`bot/catalogue/fight.rs`, `bot/run/kinds/fight/`), the groups (`bot/group/`), `ipc/fight/` and `src/fight/`.

## The state

Step 6 ([ROADMAP.md](../../ROADMAP.md)), ADRs 0024 and 0030. In code: the fight's frame and the actions that move, add
or take out fighters, with their life, AP and MP, the casts, their refusals, the cooldowns, the buffs and states, the
marks on the ground, read into `fight::Fight` (`game/fight/`, [fight.md](../fight.md#the-fights-reading)), replayed on
the owner's captured fights; the AI and its bench next. Data format 7 (spells, effects, states, monsters) is published
(#525). The AI's settings are designed ([fight.md](../fight.md#the-ais-settings), ADR 0070, the owner on a mockup,
2026-12-01). Below, the inventory of `main`'s fight and group mistakes, each with how `next` prevents it by design and
the test that proves it; a test is _owed_ until its PR names it here.

## The inventory of `main`'s mistakes

Read from `main`'s decisions (D244 to D596), its fight reviews of 19 and 26 November and the audit of 2026-11-30.
**V** a fact measured on captures or the client's data, **I** inferred or never measured.
C1 to C7 are the lessons of [lessons.md](../lessons.md#fights-and-groups) in their order: one following mechanism per
capability, a coordinator of messages, no unbounded group wait, one exchange module, the AI says why, the AI off the
relay, "not entered". The preventions are proposals until the owner settles each in its PR or an ADR.

### The AI

| # | On `main` (decisions) | Cause | `next` would prevent it by (proposed, the owner decides) | The test |
| --- | --- | --- | --- | --- |
| A1 | Aimed at invisible fighters' last cell; a refused cast banned the spell for the fight, 3 turns passed (D407) | `Combatant.IsVisible` set by nothing, never reset; no capture holds an invisible fighter **V** | A position of three cases (ADR 0030): the AI aims only at a known cell, an unknown or supposed one through a zone or a revealing spell | `fight::state` `only_the_living_known_fighters_are_seen` (done); the reading's case owed on a capture (a monster's, [fight-captures](../checklists/fight-captures.md) 1.6; else a built, inferred situation) |
| A2 | Refused casts looping, then banned too long (D407, D510); weapon blows refused with text 372 in a state that prevents fighting (D511) | Refusals handled per case; a state's flags not read | A cast is an act with a typed refusal (ADR 0028); a refusal bans (spell, cell) for the turn, a silence the spell after two turns; a state's "prevents fighting" from format 7's flags, checked before the cast | Fake game: a cast refused, then silent, each ending typed; bench: refusals per fight under its threshold |
| A3 | Pandawa casting Sobre and Saoul in a loop, four rounds (D420, D470, D496, D503) | A state already held counted as a gain; AP and MP floored at 0 (the server goes to -1 **V**); buffs not keyed by their spell; the bot replanning on states changed mid-turn | The judge never counts a state already held at the turn's start; AP and MP signed; each buff kept with its spell, ended by the server's own buff ends (D486) | Bench: no state cast twice in a turn; a unit test per rule on a recorded turn. Buffs kept with their spell, ended by the server: `buffs::a_buff_goes_as_the_server_ends_or_removes_it` and the buffs' replay (done); the judge and the bench owed |
| A4 | Turns passed with MP left: 179 of 238, then 33 left (D472, D487) | Every cell in range scored alike and a tie ended the turn | The approach is part of the judge from its first version, a walk winning a tie; empty turns a metric of the bench, each with its reason (C5) | Bench: empty turns with MP left under the threshold, none without a reason |
| A5 | The next turn's weight flip-flopped, 0.8 to 1.1, passing with kills in reach (D390, D454, D460) | Weights tuned by hand on reports; at 1 or more a blow now is worth no more than next turn's **V** | The next turn's weight a bounded type, below 1, which no style or setting can pass; a weight changes only with a bench run before and after | A unit test over every style and setting; bench: kills in reach taken |
| A6 | "Summons last" removed the spells that summon and hit, then let the common Chaferfu in (D408, D462, D503); a control spell cast for nothing (D500) | A spell classed by one effect | Spells classed by all their effects from format 7 (damage, heal, shield, boost, malus, move, summon, state); the summon setting weighs the summon part only | A unit test per class of spell; the lance's throws kept with summons off |
| A7 | The group reply foresaw 4.1 times the blows taken; tuned by weights instead (D454, D460) | The enemies imagined choosing their target badly; allies not playing in the reply | The reply measured on the bench, foreseen against dealt, before any weight | Bench: the reply's ratio within its threshold, alone and in groups |
| A8 | Allies hit for 13,619 life (D485) | No weight on blows to allies; push collisions not modelled | Damage to allies and collisions in the judge from the start | Bench: damage to allies per fight under its threshold |
| A9 | Rules the data lacks coded inside the AI and guessed: the lance (D465, D489, D498), portals coded from Dofus 2 (D468, then D492), carrying (D474) | No place for measured rules | Measured rules as tested tables in `fight/rules`, each citing its measure; none coded before a capture shows it | A test per rule on its recorded turns |
| A10 | Cooldowns erased by two events, buffs wiped by a dispel (D480, D486) | Events applied one by one, tested by hand | The state built on whole replays; a divergence from the server's own lists (fighters, turn list) is a failing test | The reading replayed on every captured fight, no divergence; cooldowns: `cooldowns::a_refresh_sets_the_spells_it_names_and_keeps_the_others` guards the merge, the cooldowns' replay a count kept too high; buffs: `buffs::a_removal_of_a_spell_takes_its_buffs_and_a_dispel_waits_for_the_servers_ends` and the buffs' replay (done) |
| A11 | Searches on the relay's thread pool, 10 s queues, 5.5 to 9.8 s against 800 ms (D508, D509) | The AI in the relay's pool, its budget per branch | C6: bounded workers off the relay, a hard deadline for the whole search, its best plan so far kept | A load bench: N bots planning recorded turns, the relay's p99 and no search past its deadline |
| A12 | One AI, no strategy, preferences never read (D244, D301); the why only in a command line | "How it fights is the AI's alone" | Settings that weigh the search (ADR 0070), a profile per class, the fight blueprint (ADR 0024); C5, each choice keeping its rule and the candidates refused with their reason | Bench: each setting changes its turns; each turn has its trace |

### The groups

| # | On `main` (decisions) | Cause | `next` would prevent it by (proposed, the owner decides) | The test |
| --- | --- | --- | --- | --- |
| G1 | Characters stuck before a group fight: a follower not joined, the master never ready, the fight locked (D440, D445, D471, D475, D476, D477) | Guessed states; the server keeps a fight's lock into the next one **V**; the client's own "not ready" 0.5 s after a join taken for the player **V** | `bot/group`'s entry machine (ADR 0030) on the server's facts: the fight listed open, each member placed, then ready; server toggles read and set back at each fight; the client's echoes never the player's hand | Fake game: a lock kept, a join refused, a follower late, the client's "not ready" |
| G2 | A follower the server did not join stayed stuck (D594) | `PartyMemberInFightEvent` never sent (0 of 129 captures **V**) | C7: "not entered" an outcome of the entry; a join by the master's fight number (`FightStartingEvent` field 7) | Fake game: a join unanswered ends "not entered" within its deadline |
| G3 | A follower re-asking a refused map change for 30 min, then all kicked (D451, D453, D456, D464, D490, D517) | Refusals untyped; group waits unbounded | A refused map change typed with a budget of tries and another cell (the game's act); every group wait bounded, the master going on alone past it | Fake game: a refusal in a loop, the expected outcome within its deadline |
| G4 | Followers fighting or healing waited for without bound; 14 connections kicked (D490); followers outside the restart net (D519) | Waits with no deadline; the net for the master only | C3: each wait bounded, fighting and healing included; every follower under its watchdog (ADRs 0022, 0032) | Fake game: a follower that never finishes healing; the master never silent past the bound |
| G5 | Coordination by shared state (`GroupGate`, 386 lines), tests hung 14 min (D528, D529) | Mutable state in one process | C2: a coordinator of typed messages (go to, join, bank round), absolute deadlines on the injected clock, each member's goal from the server's facts | A deterministic simulation: a follower disconnected, a host restarted in a dungeon; no test hangs |
| G6 | Two following mechanisms alive, each rule twice (D431, D447, D456, D476, D477) | The game's following added beside the bot's | C1: one mechanism per capability (move, join, ready), one documented fallback, a health check switching | Fake game: subscribed or not × level under 10 or not × door, zaap, bank, fight |
| G7 | The group exchange found by trial, its 30 s and 3.5 s timings written two and three times (D442 to D482; D458 **V**) | No exchange module | C4: one exchange machine, its timings in the fights' deadline table, one "to give" list for both sides | Replays of the exchanges of 19 to 21 November: none empty or cancelled |
| G8 | Spectators and "ready at once" as settings off by default, applied from the next fight (D590, D596) | Server toggles assumed fresh | The fight's options a wanted state, read and set back at each fight; in the shared fight-conduct block | Fake game: an option kept from the last fight is set back before ready |
| G9 | Endless waits: a busy character, a walk the server holds, no progress (D456, D484, D519, D573, D576) | Waits without deadline | ADR 0022 from the first act; a fight's acts with deadlines in the fights' own table (ADR 0028) | Fake game: a silence at each step, each ending typed within its deadline |

### Rules `main` measured that the data does not carry

Owed as tested tables (A9), each citing its decision: the lance stays down until killed or thrown again (D498, **V** on
199 of 221 turns); portals chain to the nearest, a walk or push ending on one teleports, passing over does not, 2% per
cell (D492 **V**); carrying sets three states, no throw captured in Dofus 3 (D474, **I**); AP and MP go below 0, a
dispel ends only dispellable buffs (D470, D486 **V**); a wall push's damage and a stopper's half (D491 **V**); no weapon
blow in the states that prevent fighting (D511 **V**); the fight's options listed after the placement cells, the lock
kept between fights (D471, D475 **V**); an exchange's ready answered only 3.5 s after its last change (D458 **V**).
Unexplained on `main`: 17 refused casts of the Pandawa's carry, and why the server did not join the mule (D594).

## From `main`

- D594: a follower not joined into its master's fight; `main` joins by the fight's number. `next`: G2, with the game's
  F6 reading that number.
- D590, D596: spectators and "ready at once" as fight settings; `next`: G8.

## The references for the AI

No level-200 captures (the owner, 2026-12-01: the tournament server is out of reach). The AI builds on `main` and
Bubble, and does better:
- **`main`**: step 9's decisions (D176 to D292) and the game's reports up to D511 and D594, its code under
  `main:src/`, `scripts/fights.cs --turns` (the analyser that found the regressions), and the owner's fight captures.
- **Bubble** (`bubble-emu-v2-develop`, an emulator): read for ideas only, never translated nor copied (`CLAUDE.md`);
  `main` measured its damage formulas on Dofus 3 (D195: 334 of 335 casts within, the spells' own cast effects not
  foreseen), so a formula from it decides nothing until a capture or the client's data verifies it.
- **Doing better**: each PR taking a behaviour from `main` or Bubble says what `next` does better, against the
  inventory above, and which bench measure proves it.
- **The bench** replays the captured fights and, for what no one captured, situations built from format 7's data;
  each case is marked verified (a capture) or inferred (built). It runs locally only, on the owner's captures and the
  game's data, neither of which CI has: no fight threshold in CI; each fight PR shows the bench's numbers, before and
  after (the owner, 2026-12-01). The reading's replays (`game/fight/replay.rs`) already work so.

## Next

1. The AI's settings: designed (ADR 0070); coded with the AI (4), each with its bench test.
2. The capture plan on the owner's characters ([fight-captures](../checklists/fight-captures.md)), with what stays
   without a capture.
3. The fight's state read from the captures (`game/fight/`): done (the frame, moves, life, casts, cooldowns, buffs,
   marks).
4. **The AI, next**, with format 7: spells, effects, the AI of every class, to parity with `main`'s step 9. A new
   session designs it first as a stack of PRs (`feature`) and writes no code before the owner approves the stack.
   It reads this page's inventory (each row names what the AI must prevent and its test), ADRs 0024, 0028, 0030 and
   0070, `docs/fight.md`, and `main`'s step 9 decisions through `study`. Its inputs are in place: `fight::Fight`
   (`fight/state.rs`) and its reading (`game/fight/`, five replays in `replay.rs`). Its first PRs are likely format
   7's spells and effects read into `fight/`, the cast act (pairing its own ask with the server's answer, below),
   then one class's AI with the bench: empty turns, refusals, outcomes, local only, its numbers in each PR.
5. The groups (the group as an object designed on a mockup first), then the dungeons.
6. The catalogue's 6·Combat slice (and Chasseur), beside 4: hunt, attack a group, challenges, captures
   ([bot.md](../bot.md#the-catalogue-complete-2026-11-23)).

## Measured, for the AI (2026-12-01, the owner's captures)

- The server ends every buff and takes back every mark itself; the reading lets none go on its own (`main`'s D191
  and D193 let them go early).
- The server tells every side's cooldowns, the enemies' included, and lowers them itself.
- The bot's own cast asks never reach `game::Character` (ADR 0021): the cast act pairs its ask with the answer (a
  cast, or an error `TextInformationEvent`), as the walk act does; the reading pairs only the client's.
- A summon the character controls casts under its own id; a mount is equipped but never ridden in a fight.
- Open: what a characteristics refresh's life (97) means in a fight; the AP and MP rule is `main`'s, inferred.

## Waiting on the owner

- ADR 0070's open questions (`docs/fight.md`, the AI's settings): the class profiles' defaults, how "let it play
  one action" reads a search, where the settings sit beside the blueprints', the challenges' and captures' settings.
- Which classes the AI covers first, with the stack's design.
- The checklist below, measured in game.

## Open checklists

- [the fights captured](../checklists/fight-captures.md): open, on the owner's usual characters.
