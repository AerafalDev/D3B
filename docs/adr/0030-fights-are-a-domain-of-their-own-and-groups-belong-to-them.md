# 0030. Fights are a domain of their own, and the groups belong to the fight workstream

- Status: accepted
- Date: 2026-11-30
- Decided by: the owner

## Context

The fight workstream (ADR 0027) builds the fight's state, its rules, the AI of every class and a bench of replayed
fights, then the groups and the dungeons. The fight's reading (step 4's F6) is the game layer's way in; the AI is
the largest part. On `main`, characters blocked before a group fight came back several times (D440 to D477), and the
AI aimed at invisible fighters' last cells.

## Decision

- **A `fight` domain** (`src-tauri/src/fight/`): the fight's state, then its rules, AI and placement. `game/fight/`
  fills it from the protocol; the AI reads it; a fight's acts follow the game's contract (ADR 0028).
- **A fighter's position has three cases from the start**: known, unknown since a turn, or supposed; the AI never
  aims at a cell it only remembers.
- **The groups are the fight workstream's**, in `bot/group/`: an explicit state machine of a group's entry into a
  fight, each transition on what the server says, with a deadline and a typed outcome (ADR 0022). The group's acts
  (invite, accept, follow) stay the game's.

## Rejected

- Everything in `game/fight/`: the AI and its bench in the game's domain, reading the game and deciding mixed.
- The groups with the game: the state machine deciding when to be ready is about the fight (joining, placement).

## Consequences

`CLAUDE.md` lists `fight` among the domains, which know nothing of Tauri. The fight workstream owns `fight/`,
`game/fight/`, the runtime's fight kinds, `bot/group/`, `ipc/fight/` and `src/fight/`.
