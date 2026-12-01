# Fights

The fight domain (ADR 0030): the fight's state, its rules, the AI of every class and its placement, then the groups
and the dungeons. Its state of work is [now/fight.md](now/fight.md), the mistakes of `main` it must not repeat
included; this page holds the design.

## The fight's reading

The fight's frame is read from the protocol into the domain's state (`fight::Fight`), which a character's view carries
as `fight` (the owner, 2026-12-01: one view for the bot, the AI and the app). `game/fight/` reads it; `game`'s
character only hands it each message. The fight workstream pins the fight families itself (the owner, 2026-12-01):
`protocol/game/fights.proto`, a fighter's shapes declared apart from a map's actor.

- **The fight**: from a fight's context to the roleplay's; its number (`FightStartingEvent`, which a join names),
  whether its turns began, the round, and whose turn it is (`FightTurnEvent` to `FightTurnEndEvent`).
- **Each fighter** (`FightFighterShowEvent` during the placement, `FightSynchronizeEvent` as the fight starts, which
  replaces them all): its id, what it is (a character's breed and level, a monster's id, grade and level, a
  companion's master), its summoner, alive or dead (the turns' order), its team as mine or theirs (from the
  placement's team, or the character's own fighter), and its cell: known from its disposition, its walks and the
  server's dispositions; unknown since the round when its visibility is not the one every captured fighter has.
- **The actions that move fighters, add them or take them out** (`GameActionFightEvent`, `fight_actions.proto`,
  `game/fight/actions.rs`): a death, a slide (a push, a pull), a teleport, a swap (each takes the other's cell, known
  or not), a carry (the carried stands on its carrier's cell, known or not, and goes with it until moved or its
  carrier dies) and its throw, and summons (each on its spawn's team, its summoner noted, its level not given).
- **Life, AP and MP** (`game/fight/points.rs`), by the rule the C# version measured: the life (characteristics 0 +
  11 + 97) read as a fighter is shown, then each loss and heal the actions say (`GameActionFightEvent`'s life lost
  and gained, a loss's permanent part lowering the max); a refresh's life is left out, the server saying the life no
  more. The AP and MP left are characteristics 1 and 23 as each refresh says them (`FightRefreshCharacterStatsEvent`),
  their number 6 minus the points spent; the actions' spending is left out, never counted twice. A mount equipped
  changes nothing in a fight: no rule of a mounted character there (the owner, 2026-12-01; the character's MP in each
  fight are its MP out of it, verified).
- **Casts and their refusals** (`game/fight/casts.rs`): every cast of the fight in order (`GameActionFightEvent`'s
  cast): its caster, its spell and level (none for a weapon's blow), its cell, its target, whether critical, its round,
  what a spell's limits per turn and per target count. A cast asked (`GameActionFightCastRequest`) waits for its
  answer: the playing fighter's cast, or an error text (`TextInformationEvent` of kind 1, `texts.proto`, declared with
  the game workstream's agreement), which the reading lists as a refusal with the caster, spell, cell, text and round
  (the owner, 2026-12-01: the reading pairs them, the bench counts them). An answer is owed within the turn: a new
  ask, the turn's end or the next turn's start drop it. A summon the character controls asks and casts under its own
  id. The reading sees only the client's asks: the bot's own never reach it (ADR 0021, the relay taps the client's
  bytes; the game workstream, 2026-12-01), so the cast act pairs its ask with the answer itself, as the walk act does,
  reading only what came after its send.
- **Cooldowns** (`RefreshCooldownEvent`, `game/fight/casts.rs`): each fighter's spells' cooldowns as the server says
  them, which it tells for every side, the enemies' included; a refresh sets the spells it names and keeps the others
  (`main`'s D480: replacing them lost a Zobal's mask's count, 166 refusals), a synchronization keeps them. The server
  lowers them itself as turns pass: nothing is counted down in the reading.
- **Buffs and states** (`FightEffectsEvent`, `fight_buffs.proto`, `game/fight/buffs.rs`): each buff as the server
  gives it (its uid on its fighter, kind, action, spell, grade, effect, value, parameter, who gave it, when it ends), a
  state being a buff of the state kind; one given again under its uid replaces it. It goes as the server ends it
  (`FightBuffEndEvent`) or removes it (an action naming its uid, or its spell; a dispel naming no spell waits for the
  server's ends, `main`'s D486). The reading lets none go on its own: the server ends each buff itself, its time over
  as a turn begins and those of a thrown fighter (verified), where `main` let them go before its word (D191, D193); a
  dead fighter keeps its own.
- **Marks on the ground** (`GameActionFightEvent`'s mark set, struck and removed, `game/fight/marks.rs`): each mark
  with its kind (a glyph, a trap, a bombs' wall, a portal, a Huppermage's rune, `main`'s D493), its author and side,
  its centre (none for a trap its enemies do not see), its cells a fighter may stand on, the spell that set it, the
  spell it casts and its grade (none for a wall), and when it ends; one set again under its id replaces it. It goes as
  the server takes it back: the reading lets none go on its own, the server taking each back itself (verified on
  glyphs, portals and runes; no trap nor wall captured). A
  portal's use (`main`'s D492) waits for the portals' moves, with the AI.
- **Not yet**: invisibility turning on and off (never captured: no frame shows it).

Replayed on the owner's 146 connections of 3.7.14.18 (2026-12-01, `game/fight/replay.rs`): 3,302 fights, the
character's own fighter on its team in each, none unseen, every one of 44,514 turns of a fighter read (3,085 were
summons' before the actions), 88 of 47,961 walks off the known cell (11,546 before), no frame not trusted; each
fighter's life read as the fight's turns begin, 69 of 7,054 deaths by another's blow of a fighter the reading had with
life left (damage missed), 74 turns begun by one it had at 0 (damage counted too high); a synchronization keeps the
life the actions left. What a refresh's life means in a fight is open: it is not read, as the C# version measured.
Casts: 450,168 read, a weapon's blow exactly when the action's id says one (303); the server answers a cast asked 28
ms after it. Of the 3,139 asked from the client's own frames, 3,021 cast on the cell asked, 6 refused, 112 left
unanswered (asked again at once, or after the fight's last blow). With the C# bot's frames decoded too (a local
probe, not the replays: they skip them), 37,872 asked, 37,697 cast, 58 refused (51 of them text 372, a weapon's blow in
a state that prevents fighting), 117 unanswered. Cooldowns, on the 2,550 fights the owner's folder held later that
day: 41,404 refreshes (19,737 of the character's, 1,289 of its summons', 5,164 of its allies', 15,214 of its enemies');
of 242,769 spells cast by a fighter whose cooldowns were told, 4 while the reading had the spell waiting (a count
kept too high; a count lost is the unit tests'), and no refresh of a fighter not read yet. Buffs, the same day:
294,159 given, each to a fighter read (225,613 of the whole fight); of 178,259 the server ended or removed (and
23,391 it named again, a removal then its end), 8 the reading did not hold, never given; of 1,718,249 buffs held by
the living as turns began, 18 past their round to end (107,894 with the server's ends left out). A local probe with
`main`'s rules, letting buffs go at their time, at a death and at a throw, found 31,257 gone before the server's
word, which then ended each of those let go at their time or at a throw. Marks, the same day: 6,246 set (1,698 glyphs,
56 portals, 4,492 runes, no trap nor wall captured, none hidden); of 5,919 the server named as they struck or went,
none the reading did not hold; of 23,446 held as turns began, none past their round to end (6,934 with the server's
removals left out).

## The AI's settings

Designed with the owner on a mockup on 2026-12-01 (ADR 0070). They sit in a character's tab, under a section
"Combat", each value not set showing the class profile's, greyed, reset in one click; a value of the player's is
marked by a bar, as the character's other settings are. They weigh the search; none replaces it.

From top to bottom:

1. **Style**: aggressive, balanced or defensive, one click. It sets the search's hidden weights (the risk taken,
   damage against survival, the approach; keeping the approach below 1 is proposed, A5 in
   [now/fight.md](now/fight.md)) and the default of each switch below. Beside it, "the class profile" or "changed,
   from the class profile".
2. **Switches**, each defaulted by the style:

   | Switch | Values |
   | --- | --- |
   | Summon | never, the AI decides, always |
   | Distance | melee, the AI decides, ranged |
   | Flee under | a share of life, 0 to 80% (0: never flee) |
   | Protect the allies | no, when threatened, always |
   | Challenges | ignore, the easy ones, all |

3. **The class's spells**, in the order of preference, each row: its rank (up and down), its name and AP, its
   conditions as chips and "+ condition", and its mode (never, the AI decides, always). "Back to the profile" resets
   the list.
   - Never takes the spell out of the search. Always is a strong preference: played whenever it serves, left with
     its reason in the turn's trace otherwise (a target out of range, a state already held, a move that kills the
     character).
   - A condition bears on the mode; outside it, the AI decides. The list: the target's life or mine (under, over a
     share), the distance to the target, the turn's number, enemies in melee, a state held or not (by me, by the
     target), the target a summon or a boss. Several are joined by AND.
   - The rank breaks near ties and adds a small weight decreasing with it; it never makes a clearly worse move win.
4. **The fight blueprint** (expert, ADR 0024): none by default, the profile playing; else a fight blueprint of mine,
   which plays "On my turn" and hands the turn back to the profile when it asks.

The search's weights are never shown. Each setting has a bench test showing it changes the turns it should; each
turn's trace (the lesson "the AI says why") names the settings that weighed its choice.

Still to design with the owner: the class profiles' defaults for each class (with data format 7 and the bench); how
"let it play one action" (ADR 0024, the profile's next rule) reads a search; where these settings sit beside the
blueprints' settings (ADR 0014), the challenges' setting of Combat and Chasseur ([bot.md](bot.md)) included; the
captures' settings (ADR 0024); the texts in the five languages (ADR 0031). The mockup's details on this page (the
bar, the flee range, the conditions' list) are its proposals, settled with the screen's PR.
