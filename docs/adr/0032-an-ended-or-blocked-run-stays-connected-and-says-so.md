# 0032. An ended or blocked run stays connected, sends nothing and says so

- Status: accepted
- Date: 2026-11-30
- Decided by: the owner

## Context

ADR 0022 guards each run with a watchdog that blocks it after 10 minutes without a request. It does not say what the
character's connection becomes then, or when a run finishes. On `main` such a run left the connection idle until
the server's 30-minute kick, and the kick came as a surprise every time (`main`'s D481 to D576, `docs/lessons.md`).
D3B never feigns a player and never logs in.

## Decision

- **A run that finishes or blocks keeps the connection** and sends nothing more for the character.
- **It says so loudly**: the status line gives the state and the reason, and the app notifies the player. The server's
  idle kick that may follow is then expected, not a surprise.
- The watchdog of ADR 0022 covers every run, a follower's included.

## Rejected

- Disconnecting the character cleanly: D3B would close a session the player opened.

## Consequences

The bot workstream gives the finished and blocked states their notification, and their text in the status line.
