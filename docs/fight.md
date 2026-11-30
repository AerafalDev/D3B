# Fights

The fight domain (ADR 0030): the fight's state, its rules, the AI of every class and its placement, then the groups
and the dungeons. Its state of work is [now/fight.md](now/fight.md), the mistakes of `main` it must not repeat
included; this page holds the design.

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
