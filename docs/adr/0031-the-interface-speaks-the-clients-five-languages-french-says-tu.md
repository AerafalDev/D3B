# 0031. The interface speaks the client's five languages, and its French says « tu »

- Status: accepted
- Date: 2026-11-30
- Decided by: the owner

## Context

The interface has French and English only (`src/i18n/locales/`), while the data already holds the five languages the
client holds (ADR 0008) and `main` spoke French, English and Spanish. No decision said which languages the interface
owes. Its French mixes « tu » and « vous » (five strings each), as `main`'s did, about 23 against 24 (`docs/lessons.md`).

## Decision

- **The interface supports every language the client holds**: today `fr`, `en`, `de`, `es` and `pt`, the codes of
  ADR 0008. A language the client adds is added to the interface. English stays the reference the others are checked
  against, key for key.
- **French addresses the player with « tu »**, everywhere; and every other language with its informal « you » (the
  owner, 2026-12-01): « du » in German, « tú » in Spanish, « você » in Portuguese (Brazil's).

## Rejected

- French and English only until `main` is replaced, the others after: the owner wants every client language.
- « Vous »: further from a game's tone.

## Consequences

- The studio and data workstream adds the `de`, `es` and `pt` folders, and each workstream then writes its keys in the
  five languages; the existing parity test covers them.
- The French strings in « vous » are rewritten in « tu ».
- Parity with `main` (ADR 0025) includes the five languages.
