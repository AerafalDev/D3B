# 0025. `next` replaces `main` at parity on every OS, with its roadmap done and the blueprints finished

- Status: accepted
- Date: 2026-11-30
- Decided by: the owner

## Context

`ROADMAP.md` said `next` replaces `main` once step 2 is measured on Windows, macOS and Linux. That rule no longer
holds: `main`, the C# app, is at 1.2.1, marked Latest, and now in minimal maintenance (a protocol change or a
blocking bug only), while the owner works on `next`. Players switch only to an app that does at least what 1.2.1 does,
and better.

## Decision

`next` replaces `main`, and its releases stop being pre-releases, when all of these are measured in game:

- **Parity with `main` 1.2.1**: whatever 1.2.1 does (harvest and bank, solo and group fights, travel, the studio's
  features), measured by the owner on Windows x64 and by testers on macOS and Linux, x64 and ARM64.
- **`next`'s roadmap, steps 4 to 7** of `ROADMAP.md`: acting, harvest and bank, fights, then several accounts and
  groups, the marketplace and crafting, treasure hunts and dungeons, the profession scripts as the acceptance test.
- **The blueprints finished**: the editor complete ((14) to (21), listed in `docs/now/studio.md` and designed in `docs/bot.md`: variables, functions, events,
  comments, align and search, the keyboard, routes) and ergonomic, measured by the owner, not only coded.
- **The owner's list of quality-of-life improvements and new features**, kept in `ROADMAP.md`, "Before the switch":
  the owner adds and removes its items; the switch waits for each of them.

## Rejected

- Parity on Windows alone, other platforms waiting: the owner wants every platform's players served at the switch.
- Switching at the 30-minute harvest loop, `main` kept for fights: two "stable" apps to maintain for a while.
- Parity only, without the roadmap and the list: a rewrite players would have no reason to install.

## Consequences

The switch is far off: `main` stays in maintenance for its protocol changes until then. Each item is a checklist the
owner closes; the switch's release follows ADR 0007's order for the updater's endpoint.
