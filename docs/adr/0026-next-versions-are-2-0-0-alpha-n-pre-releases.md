# 0026. `next`'s versions are `2.0.0-alpha.N` pre-releases

- Status: accepted
- Date: 2026-11-30
- Decided by: the owner
- Supersedes 0023's versions (its first item "Versions" only; the rest of 0023 holds)

## Context

`next` versioned from 0.10.0 (ADR 0023), above the C# version's old 0.9.0, up to v0.14.0. `main` has since released
1.0.0 to 1.2.1, marked Latest, so `next`'s 0.x sort below it and read as older. Release 0.15.0's PR was closed
unmerged by the owner on 2026-11-26.

## Decision

- **Versions are `2.0.0-alpha.N`**, tagged `v2.0.0-alpha.N`, published as pre-releases: above 1.2.1, and never
  `main`'s Latest. release-please counts them (`versioning: prerelease`, `prerelease-type: alpha`); the first,
  `2.0.0-alpha.1`, is forced by `release-as`, which the PR after it removes.
- **The updater stays on `updater-next`** (ADR 0007) until `next` replaces `main` (ADR 0025); 0.14.0 updates to
  `2.0.0-alpha.1` there, semver ranking it higher.
- **The MSI** needs a numeric version: the release workflow sets `bundle.windows.wix.version` to `2.0.0.N` from the
  tag. The other installers and the updater read `2.0.0-alpha.N`.
- Release 0.15.0's branch and its `autorelease: pending` label go; its changelog's entries come back in alpha.1's.

## Rejected

- Reopening 0.15.0: the collision with `main`'s 1.x stays.
- `2.0.0-beta.N`: says more than the app does; nothing acts in game yet.
- Numeric `2.0.0-N`: no MSI step, but the version reads less clearly.
- No MSI in the alphas: one target fewer for the testers.

## Consequences

Windows Installer ignores the fourth field when comparing versions; Tauri's MSI template allows downgrades, so an
alpha MSI should be replaced in place by the next one and by 2.0.0: the first alpha's checklist measures it on Windows.
Forgetting to remove `release-as` after alpha.1 makes release-please propose alpha.1 again.
