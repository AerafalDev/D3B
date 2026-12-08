# Linux and macOS, by steps (D605)

A part of [the decisions](README.md); each decision has one line in [the index](../decisions-index.md). The platform it widens is
[D1](d001-d018-foundation.md).

## D605: D3B runs on Linux and macOS too, Windows unchanged, ported in steps: the core and a CI job first, then the packaging by Velopack on the three systems

*2026-12-08, outside the roadmap's steps, from issue #576 (an outside contributor's Linux port, on top of v1.4.0), the owner's
choice, macOS added by the owner. Supersedes D1's "Windows only"; builds on the installer's Velopack (D10 for the tools).*

- **Found** (issue #576). Ankama's launcher installs a native Unity client on Linux (`Dofus.x64`, `GameAssembly.so`) under
  `$XDG_CONFIG_HOME/Ankama/Dofus-dofus3`, whose `Dofus_Data/StreamingAssets/version` is writable as on Windows, so the relay's
  redirect works there. The contributor's port built and passed 3,267 tests on Ubuntu 26.04 and connected a 3.7.14.18 client
  through the relay; a long session was not run. Binding port 443 needs a privilege on Linux, and the launcher uses 5555.
  Ankama ships a native macOS client too; nothing of it is measured yet.
- **Made.** The app and the host are supported on Windows, Linux and macOS, Windows' behavior unchanged. The port lands in
  steps, each its own pull request:
  1. The core: the client found where each system's launcher installs it, the relay's default ports per system, the
     settings' texts naming no `Dofus.exe`, the tests on native paths, and a CI job building and testing on Linux and on
     macOS beside Windows'.
  2. The packaging by Velopack, which already makes the Windows installer and its updates: an AppImage on Linux, an app
     bundle and a `.pkg` on macOS, the release workflow run on a runner of each system, the build's pack, schema and mapping
     embedded as on Windows. No install script of the project's own.
  The steps come after the migration to the client 3.8, which changes the protocol and the data for every system.
- **Left.** macOS's app is neither signed nor notarized without an Apple Developer account: Gatekeeper asks the user to allow
  it at its first start. Whether `vpk` packs for another system than its runner's is not measured.
- **Rejected.**
  - The whole port at once: one pull request too large to review, and the packaging is the part that costs most to keep up.
  - The contributor's tarball and install scripts (`publish.sh`, `install.sh`): a second way to install and update beside
    Velopack's, kept by hand, and shell scripts outside the tools' convention (D10).
  - Staying on Windows only (D1): the client is native on Linux and macOS, the host was kept free of Windows code for this,
    and a fork would drift from the protocol and data work.
  - Wine or a Windows VM: unneeded where Ankama ships a native client.
