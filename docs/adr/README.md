# Decisions

The decisions in force that are costly to reverse, one ADR each, in the MADR-minimal format of the `adr` skill.
Smaller choices are in their pull requests. An ADR is never rewritten: a later one supersedes it.

| ADR | Decision | Status |
| --- | --- | --- |
| [0001](0001-rewrite-in-rust-tauri-react.md) | Rewrite D3B in Rust, Tauri 2, React 19 and TypeScript, on Bun and Vite | accepted |
| [0002](0002-one-crate-folders-per-domain.md) | One Rust crate, a folder per domain, at most 10 code files per folder | accepted |
| [0003](0003-game-data-as-json-packed-in-the-app.md) | Game data as JSON from a .NET extractor, packed in the app | superseded by 0008 |
| [0004](0004-typed-ipc-with-tauri-specta.md) | A typed IPC generated from Rust with tauri-specta | accepted |
| [0005](0005-how-we-deliver.md) | Claude delivers through squash-merged PRs on protected branches | accepted |
| [0006](0006-releases-for-six-targets.md) | Releases for six targets through release-please, unsigned for now | superseded by 0023 |
| [0007](0007-the-updater-next-channel.md) | The rewrite updates from an `updater-next` channel, silently, with a restart bar | accepted |
| [0008](0008-world-data-first-in-five-languages-as-a-tar-gz.md) | The data folder holds the world first, in five languages, and ships as a `.tar.gz` | superseded by 0013 |
| [0009](0009-the-app-identifier-is-io-github-aerafaldev-d3b.md) | The app's identifier is `io.github.aerafaldev.d3b` | accepted |
| [0010](0010-flags-by-the-names-of-the-clients-enums.md) | Flags are written by the names the client's enums give them, read with Cpp2IL | accepted |
| [0011](0011-the-relay-redirects-configurl-and-rewrites-one-frame.md) | The relay redirects the client's `ConfigUrl` for the app's life and rewrites one frame by field path | accepted |
| [0012](0012-pins-per-build-over-our-own-proto-files.md) | The protocol decodes with prost over our own `.proto` files, paired with each build by committed pins | accepted |
| [0013](0013-a-new-data-format-is-a-second-asset-named-by-its-format.md) | A new data format is a second asset of the build's release, named by its format | accepted |
| [0014](0014-the-bot-runs-unreal-like-blueprints-set-per-character.md) | The bot runs Unreal-like blueprints, set per character | accepted; its single kind of setting amended by 0060 |
| [0015](0015-the-players-files-are-json-in-documents-d3b.md) | The player's files are one JSON per object in Documents/D3B | accepted |
| [0016](0016-blueprints-v2-a-typed-language-of-generic-nodes-lists-and-own-events.md) | Blueprints v2 are a typed language of compact values, generic nodes, lists and events of the player's own | accepted |
| [0017](0017-the-runtime-is-one-behaviour-per-kind-over-an-explicit-stack.md) | The runtime is one behaviour per kind over an explicit stack, advanced on a given clock | accepted |
| [0018](0018-the-d3b-file-is-one-readable-json.md) | The `.d3b` file is one readable JSON holding the blueprint's file | accepted |
| [0019](0019-the-blueprints-catalogue-is-written-whole-and-coded-in-slices.md) | The blueprints' catalogue is written whole and coded in slices with the actions that use it | accepted |
| [0020](0020-an-event-cuts-a-long-action-at-its-next-inner-step.md) | An event cuts a long action at its next inner step, and the action resumes where it was | accepted |
| [0021](0021-the-game-layer-reads-everything-early-and-acts-through-typed-acts.md) | The game layer reads everything early and acts through typed acts with deadlines | accepted; its one table of deadlines amended by 0028 |
| [0022](0022-every-runtime-wait-has-a-deadline-and-one-watchdog-guards-each-run.md) | Every runtime wait has a deadline and a typed outcome, and one watchdog guards each run | accepted; its one table amended by 0028 |
| [0023](0023-ci-tests-on-windows-releases-for-six-targets.md) | CI tests on Ubuntu and Windows; releases build six targets through release-please, unsigned for now | accepted; its versions superseded by 0026 |
| [0024](0024-a-fight-ai-of-mine-is-a-fight-blueprint-over-the-class-profile.md) | A fight AI of mine is a fight blueprint of its own, over the class's profile | accepted |
| [0025](0025-next-replaces-main-at-parity-on-every-os-with-the-roadmap-done.md) | `next` replaces `main` at parity on every OS, with its roadmap done and the blueprints finished | accepted |
| [0026](0026-next-versions-are-2-0-0-alpha-n-pre-releases.md) | `next`'s versions are `2.0.0-alpha.N` pre-releases | accepted |
| [0027](0027-at-most-two-open-checklists-per-workstream.md) | At most two open checklists per workstream, each workstream with its own "now" page | accepted |
| [0028](0028-acts-are-an-open-trait-tested-on-a-fake-game-at-the-view.md) | Acts are an open trait, each family's deadlines in its own table, tested on a fake game at the view | accepted |
| [0029](0029-each-workstream-adds-through-its-own-files.md) | Each workstream adds through its own files: ipc folders, the shell's contributions, the catalogue by family | accepted |
| [0030](0030-fights-are-a-domain-of-their-own-and-groups-belong-to-them.md) | Fights are a domain of their own, and the groups belong to the fight workstream | accepted |
| [0031](0031-the-interface-speaks-the-clients-five-languages-french-says-tu.md) | The interface speaks the client's five languages, and its French says « tu » | accepted |
| [0032](0032-an-ended-or-blocked-run-stays-connected-and-says-so.md) | An ended or blocked run stays connected, sends nothing and says so | accepted |
| [0060](0060-settings-come-in-shared-blocks-in-three-scopes.md) | Settings come in shared blocks, with a budget, in three scopes | accepted |
| [0070](0070-the-fight-ais-settings-weigh-its-search-per-character.md) | The fight AI's settings are a character's, and they weigh its search without replacing it | accepted |
