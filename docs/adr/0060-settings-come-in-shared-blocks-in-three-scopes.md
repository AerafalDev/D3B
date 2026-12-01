# 0060. Settings come in shared blocks, with a budget, in three scopes

- Status: accepted; amends 0014's single kind of setting for a block's dormant keys
- Date: 2026-12-01
- Decided by: the owner

## Context

The C# version's settings drifted: heal off in one activity and on in another, 50 and 70 for one threshold, about 85
profile settings, nine host settings with no row (`docs/lessons.md`, "Studio and data", E1 to E3). On `next`, D3B's
three blueprints repeat the bank's settings (`pods`, `bank`, `keep`) word for word, in their files and in
`src/i18n/locales/*/given.json`, and a character loses its value of one when its next blueprint lacks it
(`bot::carried`). ADR 0014 keeps one kind of setting, a blueprint's variable; ADR 0019 froze the file format.

## Decision

- **Blocks, declared once in Rust** (bank, travel, care, fight conduct): each setting's id, type, default, bounds,
  whether it is advanced, its place, and its words in the five languages, in one shared locale area. A blueprint holds
  a block by declaring those variables, as today, so the format does not change (schema 2); a test holds D3B's
  blueprints to the catalogue. A block's ids are the block's: a variable holding one is that setting exactly, or its
  blueprint has a problem (the owner, 2026-12-01), since a character's value under that id is the block's. A block joins with the first action that needs it; fight
  conduct is decided with the fight workstream.
- **A budget**: at most 3 visible settings per block and 6 per blueprint, by a test; the others are Advanced
  (« Avancé »), folded, unfolded when one differs from its default. A new setting replaces one or goes under Advanced;
  a setting whose meaning changes takes a new id, the retired ones never reused. Every setting a player may change has
  a row.
- **Three scopes, each key in one.** The app's (`AppSettings`), never in a character's tab. The character's: a block's
  keys, which stay, dormant, while its blueprint holds no variable taking them, and with no blueprint, to come
  back with one that does (the bank is set once), and ADR 0070's fight settings, whose source is the class profile, outside the budget. The
  blueprint's: its own keys, carried as today. A value the character has not set shows greyed with its source, and a
  set one resets in one click. No boolean only reveals other fields: a choice (ADR 0019) says the options.
- **The ids stay** `pods`, `bank`, `keep`, as the files name them, so that no value is lost.

ADR 0014 and 0019 refuse a setting outside a blueprint; a dormant key is not one a player sets outside a blueprint, but
a blueprint's value kept for the next one that declares it, and is never shown nor run while dormant.

## Rejected

- **A file of blocks a blueprint references** (schema 3): one true source, but a format change now, and the editor,
  Duplicate and the Get nodes would read variables a blueprint does not hold. Weighed again with the choice type.
- **Losing a block's values at a switch**, as today; **a character's role (a mule)** now, deferred to the groups.

## Consequences

- `bot` gains the catalogue; its words leave `given.json`; the tab groups rows by block, folds Advanced and shows each
  value's source.
- `bot::carried` keeps a block's keys across a switch, and a new version's notice no longer counts them as dropped.
