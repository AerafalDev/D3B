# 0070. The fight AI's settings are a character's, and they weigh its search without replacing it

- Status: accepted
- Date: 2026-12-01
- Decided by: the owner

## Context

The owner wants an AI a player can tune closely: a style in one click, switches, each spell of the class set. ADR
0024 put the class's profile under the fight blueprint; it did not say what a player sets without a graph. On `main`
the AI had no settings (D244), its preferences were never read (D301), its weights were tuned by hand and
flip-flopped (D390, D454, D460), and hard rules re-cast states already held (D420) and spells for nothing (D500).

## Decision

- **Per character**, in its tab: a value not set shows the class profile's, greyed, reset in one click.
- **A style in one click** (aggressive, balanced, defensive) sets the search's hidden weights and each switch's
  default; a switch the player changed stays theirs, marked, when the style changes.
- **Switches**: summon, distance (melee or ranged), flee under a life threshold, protect the allies, challenges.
- **Each spell of the class**: never (out of the search), the AI decides, or always: a strong preference, played
  whenever it serves and left with its reason otherwise (lesson "the AI says why").
- **A condition** bears on the spell's mode; outside it, the AI decides. Conditions come from a short list in menus,
  joined by AND.
- **An order of preference** breaks near ties with a small weight decreasing with the rank, never making a clearly
  worse move win.
- **The weights are never shown**: the expert's way is the fight blueprint (ADR 0024).

## Rejected

- A shared named profile, or both with copies: one more object to create and keep (`main`'s D395).
- Always as a hard rule, or two notches: it repeats D420 and D500 and replaces the search.
- Several rules per spell, or a strict sequence: a small program per spell, a hard rule again.
- Weights under Advanced: hand-tuned weights flip-flopped on `main`; the bench cannot cover every combination.

## Consequences

Each setting has a bench test showing it changes the turns it should, and each turn's trace names the settings that
weighed its choice. Review refuses a setting that bypasses the search. Left to design with the profiles: how
"let it play one action" (ADR 0024) reads a search, and where these settings sit beside the blueprints' (ADR 0014),
the challenges' setting of Combat and Chasseur included.
