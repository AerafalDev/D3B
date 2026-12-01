# Roadmap

Each step is designed with the owner before code (`feature`), delivered in small PRs, and **measured in game by the
owner** before the next one starts. The current step is in [docs/now.md](docs/now.md).

0. **Foundations**: the Tauri shell, typed IPC, packed data, i18n, the Claude setup, CI and releases for six targets.
1. **Game data**: the .NET extractor, cleaned up (`tools/extractor`), writing one JSON folder per client build; its
   `client-<build>` release; the app reads it. The world first (maps, world graph, positions, sub-areas, areas, zaaps,
   the world map and its tiles, texts in five languages); items, monsters and spells come with the step that reads
   them (ADR 0008).
2. **Observe** (milestone 1): the relay and the client's redirection, the protocol and its per-build mapping, and a
   live view of each character: where it is, its map, life, pods, what is around it, and a protocol inspector.
   Nothing is sent to the game yet.
3. **The bot's model**, designed from scratch, not ported: what the player tells the bot and how they see what it
   does. Starting points to study: default profiles with options, a node graph (blueprints) for anything custom,
   goals the bot plans for itself. It must fix what went wrong before: too many concepts, tedious to create, rigid,
   opaque ([docs/lessons.md](docs/lessons.md)). An interactive mockup is decided before any code.
4. **Act**: moving on a map and between maps, travel with zaaps and NPC ways, "the player wins" (a manual action pauses
   the bot), recovery after an interruption. Its first slice ([docs/play.md](docs/play.md), the owner, 2026-11-23)
   reads every family the C# version reads and brings a first harvest and a deposit all, so that D3B's Récolte
   automatique plays in game.
5. **Harvest and bank**, on the model of step 3: what the first slice leaves (regrowth learnt, withdrawing, items kept,
   resource bags, the professions' blueprints).
6. **Fights**: the fight state, the rules of a cast and a walk, the effects, the AI; then the hunting activity.
7. Then, each in its own design: several accounts and groups, the marketplace and crafting, treasure hunts and
   dungeons, the profession scripts of `vendor/metiers` as the acceptance test.

**Shared knowledge**, not designed yet: what only the server tells, learned from players' sessions into a hosted
database (free, its host to choose) and read back by D3B, which still works without it. It needs step 2's protocol;
when it comes, what it sends (no character or account name; timestamps, IP addresses, the content of bug reports) is
decided with the owner. The owner's needs, with what the C# version kept:

- **Fight placements**: the server draws a fight's map, often not the one left (107 of 163 fights), and its cells,
  which the client's data does not flag. The C# version kept, per map left, map fought on and set of cells: the map
  left with its area, sub-area and coordinates, the map fought on, its red (challengers') and blue (defenders') cells,
  how often and when seen (`Placements`, `main:docs/decisions/d253-d292-step-9.md`, D275).
- **NPCs on maps**, for quests later: the map, the NPC, its actor id, cell and direction, how often and when seen
  (`LearnedMapNpc`, `main:docs/decisions/d369-d389-step-7.md`, D383).
- **Bug reports**, and what else the owner adds.

## Before the switch

`main`, the C# app at 1.4.0, its last planned release, is in minimal maintenance: a protocol change or a blocking bug only. `next` replaces it,
and its releases stop being pre-releases, once all of these are measured in game (ADR 0025):

- **Parity with `main` 1.4.0**, measured by the owner on Windows x64 and by testers on macOS and Linux, x64 and ARM64.
- **Steps 4 to 7** above.
- **The blueprints finished**: the editor complete, (14) to (21) in [docs/now/studio.md](docs/now/studio.md), and ergonomic.
- **The owner's list** of quality-of-life improvements and new features, below; the owner adds and removes its items.

The owner's list:

- **A master played by hand still leads its followers** (a user's request, the owner, 2026-12-01; on `main` since
  1.4.0, D601): the player's hand on the master pauses its bot, yet its followers keep following it, join its fights
  and play them; a master paused from the app, or stopped, holds them where they stand. Behaviour by default, no
  setting. Fights' groups (`bot/group/`, [docs/now/fight.md](docs/now/fight.md)).

Set aside by the owner (2026-12-01): **characters drawn as in game**, still or moving on the map view with every part of
their look, too large for what it brings; not proposed again unless the owner asks.
