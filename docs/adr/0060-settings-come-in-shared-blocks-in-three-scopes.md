# 0060. Settings come in shared blocks, with a budget, in three scopes

- Status: accepted
- Date: 2026-12-01
- Decided by: the owner

## Context

The C# version's settings drifted: heal off in one activity and on in another, 50 and 70 for one threshold, "go on
full" an enum in one place and a flag in two, about 85 profile settings, half of the bank's born of one report each,
and nine host settings with no row (`docs/lessons.md`, "Studio and data", E1 to E3). On `next`, D3B's three blueprints
already repeat the same bank settings (`pods`, `bank`, `keep`) word for word in their files and in
`locales/*/given.json`, and a character's value of one is lost when the next blueprint lacks it (`bot::carried`).
ADR 0014 keeps a single kind of setting, a blueprint's variable set per character; ADR 0019 froze the file format.

## Decision

- **Blocks, declared once in Rust.** A block (bank, travel, care, fight conduct) is a catalogue entry
  (`src-tauri/src/bot/`) listing its settings: id, type, default, bounds, whether it is advanced, its place, and its
  words in the five languages (one shared locale area). A blueprint holds a block by declaring those variables with
  their ids and types, as today: the file format does not change (schema 2). A test checks that each of D3B's
  blueprints declares a block's settings exactly as the catalogue does. A player's copy keeps what it was duplicated
  with and may change it. A block joins the catalogue with the first action that needs it; fight conduct is decided
  with the fight workstream beside ADR 0070's settings.
- **A budget of visible settings**: at most 3 per block and 6 per blueprint, checked by a test; the others are
  advanced, folded under « Avancé » and unfolded when one differs from its default. A new setting replaces one or goes
  under Advanced. A setting whose meaning changes takes a new id; the retired ids are listed and never reused. Every
  setting a player may change has a row, in the app's settings or the character's tab.
- **Three scopes, each key in one.**
  - The app's: `AppSettings` (advanced tools, notifications), never in a character's tab.
  - The character's: the keys of a block. They belong to the character, and stay, dormant, when its blueprint lacks
    the block, to come back with one that has it: the bank is set once.
  - The blueprint's: its own keys (the zone, the profession), carried from one blueprint to another as today.
  - A value the character has not set shows greyed with its source (the blueprint's default) and a set one resets in
    one click. No boolean only reveals other fields: a choice (ADR 0019) says the options instead.
- **The ids stay**: `pods`, `bank`, `keep`, as D3B's blueprints already name them, so that no character loses a value.

## Rejected

- **A file of blocks that a blueprint references** (`"blocks": ["bank"]`, schema 3): one true source, but it changes
  the frozen format now, and the editor, Duplicate and the Get nodes would have to read variables a blueprint does not
  hold. To be weighed again when the choice type brings schema 3.
- **A `block` field on each variable**: a format change that keeps the duplication.
- **Losing a block's values at a blueprint switch**, as today: the player would set the bank again.
- **A character's role (a mule) now**: deferred to the groups and mules, when a use asks for it.

## Consequences

- `bot` gains the catalogue of blocks, its words leave `given.json`, and a test holds D3B's blueprints to it.
- The character's tab groups its rows by block, folds Advanced, and shows each value's source.
- `bot::carried` keeps a block's keys across a switch; `docs/bot.md` names the bank's ids as the files do.
