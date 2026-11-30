# 0029. Each workstream adds through its own files: ipc folders, the shell's contributions, the catalogue by family

- Status: accepted
- Date: 2026-11-30
- Decided by: the owner

## Context

Four sessions work at once on `next` (ADR 0027), each on its workstream. The audit of 2026-11-30 found the files
they would all edit: `ipc/mod.rs` and its flat folder, the shell importing every area's tab and view, the catalogue of
nodes in one list and the kinds' behaviours in one `match`.

## Decision

- **`ipc` has a folder per workstream** (`ipc/game/`, `ipc/studio/`, then `ipc/bot/` and `ipc/fight/`), and
  `shared.rs` for what they all read. Tauri takes one list of commands: `ipc::builder()` keeps a block per workstream,
  each adding at the end of its own. `src/bindings.ts` is never merged by hand: `cargo test` writes it again.
- **The shell names no area.** Each area that adds to it has its own `src/<area>/contributes.ts`, found by
  `import.meta.glob`: its editors and their actions, its side bar and panel views with their order, its status bar's
  items, and what stays mounted. A test keeps every name given once.
- **The catalogue and the kinds' behaviours by family** (`bot/catalogue/<family>.rs`, `bot/run/kinds/<family>`),
  each file answering for its own kinds; every fight's node, whatever its family, is in `catalogue/fight.rs` and
  `run/kinds/fight/`, the fight workstream's.

## Rejected

- One central list of the shell's contributions, a block per workstream: explicit, but a shared file each edits.
- Registering at run time (`registerEditor()` on import): it hangs on the imports' order, a side effect tests forget.
- The catalogue by workstream: its files would mix families, unlike `docs/bot.md`.
- The fights' nodes in the families' files: the bot and fights would edit the same files.

## Consequences

A new area, kind or command touches its workstream's files and, for a command, one line in its block. Review refuses
a shell file that imports an area and a fight's kind outside the fight's files.
