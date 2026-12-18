# Architecture

Where the bot is going, and how what exists is built. The reasons behind each choice are in [the decisions](decisions/README.md),
found through [decisions-index.md](decisions-index.md); the order of work and what each step did are in
[roadmap.md](roadmap.md); where the project stands today is in [status.md](status.md). The sections below describe the code
as it is, step by step, with the decisions that made it: the solution and the module model, the data pack, the relay and the
protocol, the bots' run time (state, behaviors, activities, banking, harvesting, fights), the desktop app and its studio, the
database, the engine and its AI. What a section marks as "the target" is not built yet.

## Overview

```text
Official client (Unity)                 scripts/ (file-based apps, D10)              release artifacts, per client build
Dofus_Data/StreamingAssets/** ────────► extraction: Unity readers ───────────────►  data pack (MemoryPack + zstd)
GameAssembly.dll + metadata   ────────► mapping: schema, captures, matching ─────►  schema, protocol mapping
                                                                                             │ shipped with the app (D172)
                                                                                             ▼
D3B.App (Avalonia, ShadUI) ── runs in its own process (D91) ──► the bots' host: Generic Host, Kestrel
installed and updated by Velopack from the releases (D171, D173)
D3B.Host: the same host, without the app                          │ BotBuilder: default modules, storage (D5)
                                                                  ▼
                                                                one async actor per bot (D9)
                                                                  │ acts through
                                                                  ▼
official client, one per account ──── its configuration, ──► D3B.Network: Kestrel   ────►  Ankama's connection
started by the official launcher      then a rewritten       on a loopback address         server, then game server
                                      address (D35, D51)     (D8, D23, D36, D52)
```

The host refuses to start when the protocol mapping it loaded does not match the installed client's build (D11), built in
session 3e (D48).

## Projects

Confirmed at step 1 (D19). Every project exists in `D3B.slnx`; those with no code yet are empty class libraries, and
each step adds the references it needs.

| Path | Role |
| --- | --- |
| `src/D3B.Core` | Modules and `BotBuilder`, shared abstractions. |
| `src/D3B.Network` | Kestrel transport, framing, codec over `IDuplexPipe`. The only project referencing `Microsoft.AspNetCore.App`, with the host. |
| `src/D3B.Protocol` | Classes generated from the readable `.proto` files, a build's mapping, its matching and audit, and the per-build translation. |
| `src/D3B.Data` | Data pack format and runtime readers: maps, cells, world graph, world maps' tiles and their coordinates' index, items, spells, monsters, interactives, texts. |
| `src/D3B.Engine` | Pure logic with no I/O: cell and world pathfinding, line of sight, fight simulation. |
| `src/D3B.Bot` | The bot's run time: actor, state, recovery, activities and their settings, pages, the harvesting and fighting modules, the default modules, and the host's composition the app and `D3B.Host` share. It knows nothing of the studio (D393). |
| `src/D3B.Studio` | The studio's model, on top of `D3B.Bot` (D393): the project's assets (`D3B.Studio.Assets`), behaviors and their node catalog (`D3B.Studio.Behaviors`, `.Nodes`), and routes and their actions (`D3B.Studio.Routes`), with the behaviors module that registers them. |
| `src/D3B.Host` | The bots' host without the app, for measurements: its entry point alone, with the database (D91, D100). |
| `src/D3B.Storage` | D3B's database, SQLite through EF Core and its migrations: the accounts seen, what the bots learn, the runs and the characters' variables, which the app and `D3B.Host` share (D100, D312). It references `D3B.Studio`, so the references run `D3B.App` to `D3B.Storage` to `D3B.Studio` to `D3B.Bot` (D393). |
| `src/D3B.App` | The Avalonia desktop app, which runs the bots' host in its process (D91). |
| `scripts/` | Inspection, extraction, release and mapping tools, and the bench of the fights' effects, as file-based apps. |
| `tests/` | One test project per `src/` project that has logic. |

## Modules

Built at step 1, in `D3B.Core` (D20); the external plugins went at step 7 (D102, D109), then the Lua scripts that
replaced them (D116, D119). Mods come as blueprints at step 7, after step 6 (Mods, below):

- A module implements `IModule.Build(BotBuilder)`. It registers services, message handlers, activities, settings and UI
  pages. `BotBuilder` wraps the Generic Host's builder and is an `IHostApplicationBuilder`: a
  module registers through `Services`, `Configuration` and `Logging`, and `Build()` returns the `IHost`.
- A module is built as soon as it is added. It requires another by calling `bot.AddModule<T>()` first in its `Build`.
  Adding a module type twice builds it once.
- A group (`IModuleGroup`) lists modules in order; whoever adds it may disable some. `DefaultModules`, in `D3B.Bot`,
  gathers the standard modules: so far the data module (D31), the protocol module (D48), the network module (D36), the
  bots module (D67), the harvesting module (D127) and the fighting module (D236), then, as
  the steps write them, the rest. D3B's own
  features are modules like any other, so they can be disabled, and later replaced (D20).
  The behaviors module (D314) is not in the group: it is `D3B.Studio`'s, which `D3B.Bot` does not reference, and the storage module
  adds it, so the app and `D3B.Host` have it; a host with no storage adds it itself (D393).
- The host's composition, `BotHost` in `D3B.Bot.Hosting`, which the app and `D3B.Host` share (D91), adds
  `DefaultModules`, logs what it built, gets the pack of the installed client's build ready (Game data, below), then its
  protocol (Network and protocol, below), and starts the host, or says why it did not (`BotHostStart`). The app and
  `D3B.Host` add the storage module (D100). `D3B.Host` then runs until it is stopped; the app, until its window is
  gone.
- A module's page (D96), registered with `AddPage` (`D3B.Bot.Pages`) and listed by the bots module in the
  `PageCatalog`, is an Avalonia control the app makes, in its process (D91), from a factory: the contract names no type
  of the UI's framework, and a host without the app never makes a page. The page gets a `PageContext`: the host's
  services, the app's language and the module's texts in it (`PageTexts`), and the window's refresh.
- Texts the app shows for a module, a page's title or an activity's name, are `LocalizedText`s (`D3B.Bot.Localization`):
  the same in every language, or the module's own resources, in English, French and Spanish (D96, D554).
- An activity's settings (D98), in `D3B.Bot.Settings`: a class whose initial values are the defaults, which the module
  describes in code as it registers the activity, `AddActivity<TActivity, TSettings>(id, name, settings => ...)`, each
  property a setting of a kind, a flag, a number, a text, a choice or the game's professions, areas, sub-areas and
  resources, one or a list, with its name, bounds and help; lists ordered or not, values sought within another setting's,
  settings shown under a condition, sections and rules; sub-areas suggested by a resource setting, percentages, and a
  preview the activity reckons from its settings and the pack, figures and the maps of its zone (D127); and, since 6e, what
  an earlier version stored read once the rest is (`ReadsEarlier`), the professions that gather, `Base`'s among them
  (`Gathering`), a list of resources leaving out (`Excluding`), sub-areas suggested by resources the activity reckons, a
  number's unit, a preview telling each character playing the settings what they lead to for it (`PreviewPlayer`,
  `PreviewPlayerNote`), and presets, settings ready to play that D3B stores once as profiles (`Preset`, D165 to D168).
  `ActivitySettings` reads and writes them as JSON and checks them, with the game's values (`GameReferences`) once the pack
  is there; the activity receives them through its constructor.
- The activities the app starts are listed by the `ActivityCatalog`: the modules' activities, fixed once the host is
  built (D93); D3B's first is the harvesting module's (D127).
- A module may get something ready before the host starts, such as its database, through an `IHostPreparation`: the
  first that fails stops the host, which says why (D100).

## Bot run time

The bots run in `D3B.Bot`: what each part does today, with the decisions that made it so, found through
[decisions-index.md](decisions-index.md). The order the parts were built in is in [roadmap.md](roadmap.md), by session.

- **One bot per character** of an account (D65). `Bots`, in `D3B.Bot.Runtime`, registered by the bots module
  (`BotsModule`) as an `IGameObserver`, ties a game connection to the bot of the character its server confirms the
  client chose, its account the one the connection phase identified by the ticket (`GameSession.Account`, D65). A bot
  outlives its connections: a new one takes the old one's place, the state starting over from what the server sends.
- **The actor**, `BotActor`: one `Channel<T>` inbox read by one loop, no lock on its state (D9; its inbox messages are `BotInput`, a condition waited for `BotWaiter`, D399). The inbox gets every
  message of its character's game connection, both sides, from the relay's read loops; the loop turns each into the next
  state and tries it on the behaviors' expectations. Commands from the app come at step 5.
- **The state**, `CharacterState` in `D3B.Bot.Characters`: an immutable snapshot of what the server said of the
  character, its name and level, the level again at each fight's end (D593), map, sub-area, cell and the path it walks, the map's own interactive elements and the
  use the character is in (D75), the map's NPCs, the dialog with one and the exchange with the storage (D80), the zaaps
  it knows, a zaap's dialog with its costs and the haven bag it is in (D83), the map's monster groups, each its cell and
  its monsters at their grades and levels (`MonsterGroups`, `MapMonsterGroup`, D239), whether it fights (D88), whether the server
  may still hold a walk the client did not follow (D89), inventory, kamas, weight, how full it is, and professions, and
  when its account's subscription ends, which the connection phase's identification said (D72), its fight (D179), and
  its party, an invitation it has not answered and the last fight a member of its party is in (D435), and what is left of
  each alteration, by its id, with whether the server listed them yet (`Alterations`, `HasAlterationSnapshot`, D501).
  `IsBusy` gathers what makes every behavior answer `Busy`: a walk, a use, a dialog or exchange, a fight.
  `CharacterEvents` turns each message into the next snapshot, pure functions; logic code reads snapshots.
- **Behaviors** are async methods given a `BotContext`, the state, the pack's maps, world paths and banks, the clock and
  the game connection to send through, and run one at a time by `BotActor.RunAsync`. A request waits until the client
  drew the map, its display time after the server placed the character, half a second measured (D77, D151). A behavior
  expects its answer before it sends its request (`Expect`), so the loop sees the expectation before any answer. An
  interruption cancels it, off the loop:
  the player acting, the connection closing, a fight beginning (D88), the host stopping (`BotInterruptedException`).
  Anyone may wait for what a bot's state becomes (`BotActor.WaitUntilAsync`), as a follower will at step 10, and a
  behavior for its own state, with a delay (`BotContext.WaitUntilAsync`). A bot stops through its loop: taking the stop in,
  the loop ends its inbox, and a wait or a start it still takes in behind the stop fails as one sent after it, since a
  fight's pilot left waiting there held the host's stop forever.
- **The player wins** (D66): a request the player sends that acts on the character (`PlayerActions`) interrupts the bot's
  behavior, and the bot pauses until it is resumed. What the client sends by itself after an action is not the player's:
  a request to leave is the player's only while the character is in a dialog or an exchange (D81), but for a dialog whose
  question offers no reply, which the client closes by itself (D253), and a readiness taken back from a character that is
  not ready, which a follower's client sends by itself as it joins its master's fight (D445).
- **Walking on a map** (D69): `MapWalk`, in `D3B.Bot.Movement`, finds the path in the pack's cells, sends its turning
  points, and is over once the server answers the client's confirmation; a refusal, no answer or no confirmation in time
  ends it too, a refusal coming after the walk was shown, before the confirmation's response, making it refused (D517), and
  the character walking already makes it busy. A walk the client does not confirm leaves the character
  on its last cell, where the server has it (`BotContext.SettleWalkAsync`, D85); the server may still hold it, and
  refuses what is not a walk from there, so a step aside comes first (`MapWalk.ReleaseHeldWalkAsync`, D89), and a refusal
  does not let it go: only a walk shown does (D456). Out of a fight a refusal holds it too, the client's confirmation of a
  walk being sometimes its previous one's (D464). No two bots of the host walk to one cell at once (D456): a walk claims
  the cell it ends on before its request goes (`BotContext.ClaimAsync`, `MapMates`, one per host in `Bots`), waiting while
  another bot claims it or walks to it, 5 s at most, and a step aside keeps clear of the cells the others stand on, walk to
  or claim (`BotContext.TakenCells`). A walk of no
  step is never sent: the server closes the connection of one. The client does not follow a walk ending on the cell its
  previous walk ended on, even on another map (D260): the state keeps that cell (`CharacterState.LastWalkEnd`), and such a
  walk goes in two, to the path's cell before its last, or a step aside first when it has one step. Out of fights every
  path goes round the map's action cells (`RoleplayPaths`, `WorldPathfinder.ActionCells`, the cells `CellPathfinder` avoids
  but as its start or destination), crossing one only when no other way is left: the server moves a character that only
  crosses one, measured in a mine (D488).
- **Using an element** (D75): `ElementUse`, in `D3B.Bot.Interactives`, walks to the nearest cell the client uses the
  element from, asks for the skill by the id the server gave it on the element, and waits for the start or the refusal,
  then for the end of a use that lasts, such as a harvest. Nothing is sent for an element the map does not offer the
  skill on; the character walking or using answers `Busy`.
- **Changing maps** (D73, D76): `MapChange` follows one step of a path through the world. It walks to the nearest cell
  the map is left from, another than the one its previous walk ended on when there is one (D260) and than those the host's
  other bots stand on, walk to or claim, claimed until the character left (D456), so that a door's cells are taken in turn;
  a step aside that did not let a held walk go asks nothing (`NotWalked`). Then it asks for the neighbour, walks onto a map action's cell, or uses a door, and waits for the
  new map, then for what is on it, which the client asks for. The server answers nothing to a change it refuses, which
  ends after its delay, and refuses a door's use with an event. A teleport (D83) is one request from where the character
  stands, refused with an error text (D84); `MapChange.LeaveHavenBagAsync` leaves the character's haven bag, back to the
  map it was entered from. A journey may ask the character to stay once its walk to a scroll's or a door's cell arrived, before
  the change is asked for (`MapChangeOutcome.Stayed`, D495). An NPC's way (D253) talks to the NPC from where the character stands, waits the client's display
  time before each reply, gives the offered reply that leads on, and waits for the new map, which comes with the dialog's
  end or as the NPC is talked to; a question offering none of the way's replies is left, the way refused, and one offering
  no reply that the client leaves open on the new map is left by the bot.
- **Travelling** (D74): `WorldTravel` finds the path to the maps sought, follows its first step, and finds it again from
  where the character stands, until it arrives. A change that fails leaves its transition out of the journey, which
  fails after three, or when it goes on too long, a way none of whose cells the character can walk to counting none (D495); a teleport that fails leaves every teleport out, and one the server
  refuses from a map is never asked from it again for the bot's life (`BotActor.NoTeleportFrom`, D248), nor an NPC's way
  whose dialog offered none of its replies (`BotActor.NoNpcWays`, D253). The bots' pathfinder goes through the ways
  through an NPC's dialog measured in game (`NpcWays.Measured`), Incarnam's portal and the boat to Sarakech (D266), which
  `Bots` gives it. A journey from the
  character's haven bag leaves it first. An activity may end a journey on a map it reaches where it has work, its
  information received (D259). The criteria are answered on the state (`WorldTravel.FactsOf`), and teleports
  on the zaaps it knows and the kamas it carries (`WorldTravel.RulesOf`, D83), none when the running activity takes no zaap
  (`BotActivity.UsesTeleports`, the profile's `UseZaaps`, D436). A teleport counts as as many map changes as
  the running activity says (`BotActivity.TeleportChanges`, `WorldPathRules.TeleportChanges`), so that a zaap is taken only
  when it saves that many, and never on a tie with a walk (D167). The running activity may amend the rules of all its journeys, its
  banking's too (`BotActivity.JourneyRules`, through `BotContext.JourneyRules`), such as the harvest's safe journeys going round
  sub-areas and maps (D599). A journey may also seek zones of maps, vertices of the world graph
  (`TravelAsync(maps, zones, ...)`, D425): the character has arrived when its vertex, found from its cell, is one of them, so another zone
  of its own map is reached by leaving the map and coming back. An activity may also end a journey on the map it is about to leave,
  asked at the walk's end with the state the character came onto it with and the state now (`stayOn`, D495).
- **Banking** (D79, D80): `Banking`, in `D3B.Bot.Banks`, goes where a banker stands, the nearest bank's inside still
  sought, talks to him, gives the reply of his the question offers, puts the stacks asked for in by one request and the
  kamas by another, and leaves. A journey there that says no path while a way to a bank leads from where the character
  stands, a way that failed on it left out, is not travelled, not without a bank, so the caller tries again (D517).
  The activities' deposits, a group master's too, leave out a quest's objects, which neither the bank nor the guild's chest
  takes, and what weighs nothing (`StoredItems.IsDeposited`, D568). The hunt's, the harvest's and the dungeons' also leave out the
  equipment the character does not wear while their profile keeps it (`KeepEquipment`, on by default; `StoredItems.IsEquipment`, the
  inventory's equipment tab), which their `Keeps` says, so that a master's group's bank leaves it with every member too (D592); the
  hunt's also the items and the types of items its profile keeps (`FightSettings.KeptItems`, `KeptTypes`, D635); the
  transfer between the bank and the guild's chest does not ask. `BankDirectory`, one per host and shared by its bots, holds the banks' insides
  (`WorldInsides`), the bankers and their replies, the insides the server showed holding no banker, and the maps where a
  banker's question offered none of the bank's replies, refused for the run (D251). Walking, using,
  changing maps and travelling answer `Busy` during a dialog or an exchange, which the server refuses a walk during.
  Whether the journey to the bank may teleport, and the share of pods at which a bot banks, are the host's general settings
  (`BankingPreferences`, `Banking:FullAt` and `Banking:UseZaaps`, D405), which a profile answers with its own (`OwnBanking`,
  `FullAt` in `HarvestSettings` and `FightSettings`); a profile that takes no zaap takes none to the bank either
  (`BankingPreferences.UseZaapsOf`, D436); a journey makes the changes it may again from the path on
  foot once a teleport failed (`JourneyBudget`).
  The open storage keeps its stacks (`OpenStorage.Stacks`, `StorageItem`), from its content as it opens and each stack the
  server says changed or removed (D551), and the inventory each stack a list take adds (D580). `StorageMoves` moves one stack,
  or part of it, into or out of the open storage, the bank's or the guild chest's, by `ExchangeObjectMoveRequest` (negative to
  take out), takes a list of the bank's stacks whole by `ExchangeTransferToInventoryRequest` (`TakeFromBankAsync`, cut short by
  the pods, D580), and says how it ended (`StorageMoveOutcome`), a refusal told by the client's information text; `GuildChest.GoToGuildChestAsync` and
  `OpenGuildChestAsync` go to and open the nearest chest, the zaap rule given.
- **Activities** (D87), in `D3B.Bot.Activities`: a `BotActivity`, written by a module, chooses each step
  from the state, a behavior's worth of work; its other hooks have defaults: when the character is full and how it is
  unloaded, what each interruption leads to, how the character is recovered. `BotActor.StartActivity` runs one at a
  time (`ActivityRun`): each step, unloading and recovery a behavior started once the bot can act, connected, placed,
  out of a fight and not paused, so the run waits, with no delay, for the player to resume the bot, the client's new
  connection to take it back (D65) or the fight to end (D88); a fight begun between two steps, which cut none, is the
  activity's as one that cut a step (D273). A full character is unloaded before the next step.
  Nothing of the activity's position is kept: the next step starts from the state. An activity that fails keeps its
  error (`ActivityRun.Failure`), which the app shows (D103); one that is `IDisposable` is disposed once over.
- **The run's restart** (D519): an activity that `RestartsAfterFailure` (the harvest's and the hunt's, by their profiles'
  `RestartAfterFailure`, on by default) is not ended by a step's error, an unloading that did not unload, or no progress for
  `ActivityRestarts.NoProgress` (10 min with no map changed, no fight begun, no pod gained or banked, no life coming back
  (`BotActor.LifeAt`); a watch of the run's own, on from the run's start (D567),
  cancels the behavior it waits on, the connection gone, the player's hand, a fight, `BotActivity.WaitingUntil` and an
  activity that says it would not restart excused).
  The run puts the character back in order (`Recovery.SettleAsync`, status `Restarting`), waits 30 s doubled for each
  restart of the last hour, 8 min at most, then `BotActivity.Restart` begins the activity anew, its counts kept. A failure
  that `ActivityException.IsFinal`, or the seventh of an hour (`ActivityRun.GaveUp`), ends the run; a stopped run is never
  restarted. The journal says each restart (`ActivityRestartedEntry`), the card why (`ActivityRun.LastRestart`). `Bots.Restarts`
  holds the numbers, a test's own.
- **The activities the app starts** (D93): a module registers each one, by an id unique in the host and a name in the
  app's language (D96), with `AddActivity<T>`, or `AddActivity<T, TSettings>` with its settings (D98), and the bots
  module lists them in the `ActivityCatalog`; one is made, with the host's services and its settings, for each start.
- **Recovery** (D89): before going on after an interruption, `Recovery.SettleAsync` lets a use and a walk end, leaves a
  dialog or exchange still open, and lets go of a walk the server holds, each wait bounded.
- **The recovery ladder** (D518): an action that failed, a journey or a banking, climbs one rung of a `RecoveryLadder` before
  it is tried again: twice as it is, then the character put in order (`Recovery.SettleAsync`), a step aside
  (`MapWalk.StepAsideAsync`), and out of its map by the exit nearest a walk away (`MapChange.LeaveByNearestExitAsync`, no zaap
  nor NPC); with no rung left (`RecoveryLadder.Height`), the action fails. `TryAsync` tries an action up the ladder, the
  harvest's and the hunt's bankings so; the harvest climbs it once per failed journey, a journey arrived putting it back at
  its foot.
- **A busy character at a step's start** (D484): the harvest's and the hunt's steps wait through a `BusyWait` for a
  character walking, using, in a dialog or exchange, or on a map not known yet, 10 s a step. Busy a minute
  (`BusyWait.Bound`), it is put back in order with `Recovery.SettleAsync`; still busy a minute later, the activity fails
  saying what held (`BusyKind`), which the run then restarts (D519). A step finding the character free, an interruption, or steps stopped over 20 s (a pause between two)
  starts the count again. Before a run's first step, `ActivityRun` leaves at once a storage, a dialog or an exchange the character
  is in (D573), such as the bank a stopped run left open, which no step of the new run opened, and settles a walk or a use it finds
  going or a walk the server holds (D576), such as the walk a stopped harvest sent and the client never confirmed.
- **An activity's report** (D131): what it does, how far it is, what it counts, its warnings and what it looks at on the
  map (`BotActivity.Report`, `ActivityReport`), replaced whole and read by the app; its texts name the game's values by
  their ids (`GameText`, in `D3B.Bot.Localization`). One that cannot go on says why (`ActivityException`); a run keeps the
  name it was started under (`ActivityRun.Title`), and when it started and ended.
- **Harvesting** (D127 to D130), in `D3B.Bot.Harvesting`, registered by `HarvestingModule`: `HarvestActivity`, its settings
  `HarvestSettings` and their zone `HarvestZone`, the skills to use, the sub-areas and their maps, the insides apart. Each
  step harvests the wanted resource the server offers at the character's level, the first asked for then the nearest, or
  travels to the nearest map of the tour still to go through (`HarvestTour`): the probable maps first, then those of the
  world map, then the insides. `HarvestSightings`, one per host, remembers what each map holds, kept in the database (D584); a map never seen is
  foretold by its elements' graphics (`HarvestZone.Foresee`, D138), and a tour leaves out the maps seen empty, those
  whose graphics all offer none of its skills, and those without elements; an interior of a sub-area that also holds maps on a
  world map (`SubAreaInteriors`, `HarvestZone.Interiors`, the houses of a town, shared with `HuntingGround`) is gone through only
  once seen holding a wanted resource or foretold by a graphic (D416), or, last, while its sub-area lists a wanted resource no map of it
  showed nor is foretold to hold, as the ore of a mine (`HarvestZone.Listed`, D444), and a map is probable only for what the character's level may
  harvest (`HarvestTour.Know`, given at each step, D417). An element beside cells of another zone of its map only is out of reach from the
  character's zone (`ElementCells.UsedFrom`, D424): once the map is done the tour wants that zone, a vertex of the graph, as one more place
  (`MapHarvest.OtherZones`, `HarvestTour.OtherZones`, once per tour, a way of six map changes at most, D425), the visited, regrowth and sighting
  sets staying keyed by map, and the elements left for a visit by map and zone. A part of the character's zone it cannot walk to,
  a mine's ledge below a cliff, holding wanted elements (`MapHarvest.OtherLevel`, `MapLevel`), is the tour's next place once the map
  is done, once per tour (`HarvestTour.WantLevel`, `TakeLevel`): the journey goes to the neighbour on the side the ledge touches,
  and the character scrolls back from a cell straight across one of that edge's cells leading to it (D495). Full at its
  share of pods, it banks at the nearest bank, what the settings say, each failed banking tried again up the recovery ladder
  (D518), and the next step goes back; still full, it says why (a failure `IsFinal`). A failed journey climbs the ladder too,
  the sixth in a row failing the activity. A fight, a new connection and the player's pause resume it. `HarvestPreviews` reckons what settings lead to for the
  app. Banking waits the client's display time, half a second measured, after the banker's question and after the bank
  opens, so that the client shows its windows before D3B closes them (D132, D151).
  Its card and figures are `HarvestReporter`'s, and its bags, food and wait for life `HarvestUpkeep`'s; the food item types are `Food.Types` (D399).
- **Harvesting, grown in 6c**: a resource of `Base`, such as a well's water, is asked for as any other, without a level,
  and placed by the graphics learned (`GameReferences.IsBase`, `PlacesOf`; `GraphicPlaces`, an index of every map's
  graphics built once, D150); a sub-area's maps reached only far round from its main part are isolated and left out
  unless the settings take them, last (`HarvestZone.Isolated`, D149). A fight that cuts a step is a protector's when it
  began within a second of the character's own use ending (`BotContext.UseEndedAt`, `FightBeganAt`, D273), else an
  aggression; the activity
  then resumes, pauses the bot (`InterruptionResponse.Pause`, `BotActor.Pause`) or stops, as its settings say, and the
  journal names the kind (`BotActivity.Describe`, D144). `Regrowths`, one per host, learns how long each resource takes to
  grow back from every map a bot is on (`RegrowthLearner`): whole when a bot stayed on the map, else a bound from above on
  a later visit, and a bound from below when a visit finds an element a bot harvested still growing, at most a quarter over
  the shortest time known (`Regrowth.Ceiling`, D583, D587); a tour holds back the maps whose wanted elements all still grow back, by `HarvestSightings`' elements,
  and waits for the first rather than D128's minute (D145), an element another harvested reckoned from when a bot first
  saw it so (`SightedElement.DisabledSince`, D262), and a map seen still growing once it should have grown back waits a quarter
  of the shortest time more (D583, D587). When no zone of the rotation has a map ready by the reckoning, `HarvestRotation.Hurry`
  has the tours hold their maps back only until the shortest time known (`HarvestTour.Hurried`) rather than wait, and the next
  rotation calms them (`HarvestRotation.Calm`, D587). Before a step, the activity opens a resource bag and, under its
  share of life, eats the profile's food in one request (`ObjectUse.UseObjectsAsync`, the life reckoned by `BotActor.LifeAt`,
  D148, D153, D156), or with none chosen the stack that heals the least of those whose use only heals, by the pack
  (`Food.StackToEat`, D257), until its life is whole; with nothing to eat, it regenerates back to its share alone, looking
  at its life each 10 seconds at least (D258); full, it may deposit in the guild's chest (`GuildChest`, D147), what the chest leaves going to the
  character's own, the unloading done once the bags are no longer full though the bank took none of it (D568). A profile going
  on full (D578: `HarvestDepositPlace.GoOnFull` beside the two chests, `GoOnFull` in `FightSettings` and `DungeonSettings`)
  never leaves for the bank on the pods: `IsFull` says no and `Watches` holds no pods, so that neither the run, nor the studio,
  nor a master's group (`GroupBank.ShareOf`) banks on them, and the card warns once the character carries as much as its pods
  allow or more (`FullPods`, `ActivityTexts`'s `WarningFull`). Three harvests in a row the server refuses while the character
  is so full end the harvest, final, saying so (`FullRefusals`): every element of the zone would be refused in turn and the
  tours go round it for nothing, while one refusal may be another player's harvest first; the server's refusal over the pods
  is not measured. Between two steps the run lets `BotDelays.BetweenSteps` pass, the client's display time at least (D154).
  An activity gives its figures (`BotActivity.Statistics`,
  `ActivityStatistics`), and a run keeps the character it started with (`ActivityRun.StartedWith`, D146) and counts the
  fights that end while it goes on, the AI's and the player's: won, lost, the character's deaths, the experience and kamas
  they gave (`ActivityRun.Fights`, `RunFights`, written by the bot's loop beside the journal's `FightEndEntry`, D505).
- **Harvesting, grown in 6e**: the resources by profession, the professions chosen, `Base`'s among them, but those left
  out, the nearest first or the highest level first, or a list as before (`HarvestMode`, `HarvestOrder`,
  `HarvestZone.TargetsOf`, D165); the place chosen, or chosen by the activity for each character at each tour, the sub-area
  where the learned graphics place the most of what it can harvest at its levels, each 20 levels below a profession's
  halving a resource's worth, not above the character's level, the isolated maps the tour leaves out counting for
  nothing, a resource no bot saw counting on 17 % of the maps of the sub-areas listing it, those listing over 40 left out
  (`AutomaticPlace.UnseenShare`, `MostListed`), until a bot sees it (`HarvestPlace`, `AutomaticPlace`, D166, D264, D586), its name before
  the tour on the card; a zaap only when it saves the profile's number of maps, 5 by default (`HarvestSettings.ZaapSaving`,
  D167), and none on any journey when the profile takes none (`HarvestSettings.UseZaaps`, D436). The module reads a profile stored before as it harvested, and gives six presets (D168).
  By profession, a profile may take only each profession's current tier and up, the highest level of the resources asked for
  that its level reaches (`HarvestSettings.CurrentTierOnly`, `HarvestTiers`, D599): the zone floors its skills at the levels of
  each step (`HarvestZone.Floor`, `CanUse`, `Foresee`, `WantedAt`), so that the map, the journey, the tour and the automatic place
  leave the outgrown ones out, a level gained dropping the tier below at the next step. With `HarvestSettings.LowerTiersOnTheWay`
  (D617), the step's own targets take them back, after the others (`HarvestActivity.TakenOf`): the map the character stands on and
  a map a journey crosses are harvested for them, while the tour, the stays, the detours and the place still leave them out, a
  lower tier taken in the zone counting as a harvest on the way.
- **Harvesting, rotating** (D391): a place the activity chooses is several sub-areas in turn, not one (`HarvestSettings.Rotation`, 10
  by default). `AutomaticPlace.Reckon` ranks the sub-areas and gives each profession's top, the sub-area drawing its highest-level
  resource on the most maps, one no bot saw reckoned on its lists (D586); `PlaceRotation.Draw`, shared with the fight, draws the rotation from the ten richest the character
  reaches (`SubAreaReach`), those worth under a quarter of the richest left out, the tops kept up to half the count and the rest
  drawn at random, the richer likelier, an unreachable one replaced by the next. Each zone of the rotation has its own tour
  (`HarvestRotationZone`); a tour done or held back by growing resources, `HarvestRotation.Next` goes, of the zones that have
  maps to go through, to the nearest not yet gone to since the draw, by the world graph's map changes from where the character
  stands, the zone just left last, else to the one left longest ago (D506); when none has, even hurried (D587), the five
  richest reachable sub-areas the rotation lacks lengthen it once a run (`PlaceRotation.Beyond`, `HarvestRotationZone.Spare`,
  kept at the next draw, D588), and the activity waits only when none has still (`WakeAt`); once every zone was left, the rotation is drawn again at the character's levels. A journey to the zone's maps
  that ends with no way, asked again of the graph with no way left out and from a zone of a map the graph leaves, marks them
  `HarvestTour.NoWay`: left out of this tour and the next ones until a level, the subscription or the zaaps known change (`Know`),
  the zone kept in the rotation, the activity ending unreachable, a failure the run restarts from, once nothing of it is left
  (D571). Those marks are the activity's `HarvestShutMaps`, shared by all its tours and kept through a restart and a sub-area drawn
  again (D581), which also holds the maps an aggression was lost on, the fight's `FromMapId`, left out of the tours and not harvested stood on
  until the character is within 20 levels of the highest monster it fought (`FightEnd.HighestMonsterLevel`, D582). The preset of every profession sets `HarvestOrder.Balanced`: the tops are taken in the
  order of the professions harvested least lately and `HarvestBalance`, which counts the last 50 harvests by profession, gives
  the resources of a map their priority. The journey to the tour's next map stops on the first map it crosses where the server
  offers a wanted element it can reach, even one the tour holds back as growing (D392), even out of the zone (D439), and even on
  a map gone through or crossed in the tour, unless the element's use failed there in this tour
  (`HarvestTour.LeaveElement`, D507), a harvest out of the zone counting for D488's going round (`HarvestedOnTheWay`): out of the zone the step takes the profile's resources and marks the map
  `HarvestTour.Cross`, apart from the maps gone through, so the tour's progress and `HasHarvested` stay the zone's. The journey to the bank stops nowhere. Any journey
  of the tour stays on the map it is about to leave where a wanted element it can reach is offered that was not as it came
  (`MapHarvest.Regrown`), and harvests it there, crossed already or not (D495).
  With monsters named (`HarvestSettings.AttackMonsters`, D604), `HarvestAttacks` gives the nearest group of the map stood on (one holding an archmonster first when it captures souls, D622) that
  holds one, within the sizes asked (`MapFight.Allows`) and, unless the profile says otherwise, that the AI expects to beat
  (`GroupJudge.Beats`, its own `FightTactics` built at the first judgement): the step attacks it after the upkeep and before any
  harvest, out of the haven bag and the maps an aggression was lost on, through the route's `MapFight.AttackAsync`, the soul stone
  worn first when it captures souls (`SoulCapture.StoneFor`); the journeys of the tours stop for one as for a resource. The fight
  is `FightKind.Attack`: won, it resumes whatever `AfterFight` says; lost, `AfterLostFight` answers it and the map's groups are left
  alone, the map itself kept in the tours. The empty soul stones stay out of the bank (`Keeps`).
  A use whose walk the server cut by moving the character to another map, as a map action's cell does, leaves the map it
  began on gone through, or crossed out of the zone (D488). The step's state is read once, and the server's map may reach it
  after the use ended, a walk's refusal coming first: a use whose walk did not arrive leaves its map (`_unarrivedOn`) for the
  next step to look at again when it starts within `BotDelays.BetweenSteps` and a second: a bank's journey, a pause or a
  recovery between takes longer, and may move the character itself. A tour whose journeys arrive three times in a row with nothing done since the one before
  (`HarvestTour.Arrived`, `IdleArrivals`: no harvest, no map gone through, left out or crossed, no zone entered) goes round:
  it gives up its other maps and zones (`GiveUpRemaining`), ends as any other, and the journal (`TourGoneRound`) and the
  card (`HarvestReporter.RoundWarning`, until the next harvest) say so.
- **A zone as the place** (D415): `HarvestPlace.Zone` and `FightPlace.Zone`, beside Automatic and Chosen (the sub-areas, stored as before), with a
  `Zone` setting, a zone's id (`SettingKind.Zone`, `ActivitySettingsBuilder.Zone`, a rule asking one). The zone is the studio's file, which `D3B.Bot`
  does not see (D393), so the activities read it through `IPlaceZones` (`D3B.Bot.Activities`), an optional parameter of their constructors as
  `BankingPreferences` is, which `ProjectZones` (`D3B.Studio.Assets`, registered by `BehaviorsModule`) implements over the `AssetLibrary` and
  `ZoneMaps.Resolve`, the maps kept until the project's version changes. `HarvestZone.Of` and `HuntingGround.Of` take them as `within`: the
  sub-areas are those the maps lie in, the maps those of the zone the world graph holds (the hunt keeps the interiors the zone names). The
  activity reads it when it starts and a preview at each call (`PlaceZoneKey` tells a preview a zone changed); a zone gone ends the run with
  `FailZoneGone`, one holding no map with `FailNoZone`.
- **Fights** (D179), in `D3B.Bot.Fights`: the character's state holds its fight (`CharacterState.Fight`, `FightState`) from
  the fight's context to the roleplay's: its phase, the character's team and both teams' placement cells, whether the
  character is ready, the fighters by id (`Fighter`: team, cell, life and most life, AP and MP, level, breed or monster and
  grade, summoner), the turns' order, the round, whose turn it is and whether the character may act, and how the fight
  ended for it and what it gained (`FightEnd`). `FightEvents`, pure functions, take every fight message before the
  character's do, so that a fighter's walk, the character's among them, moves it with no path to confirm; AP and MP come from
  the characteristics alone, life from the losses and heals announced. The journal writes a fight's end once
  (`FightEndEntry`). The client acknowledges the sequences and says it is ready for each turn by itself; the bot sends
  nothing in a fight until 9e. Since 9d (D193), each fighter also holds its characteristics as the server last gave them,
  its buffs (`FightBuff`), from which its states and spells' modifiers come, each ending as the turn the server named
  begins or as the server ends it (`FightBuffEndEvent`, D225), a removal of a spell's buffs taking that spell's alone and
  a dispel taking none itself, the server ending each buff it takes and keeping those not dispellable (D486), its cooldowns, each spell as the server last named it (D480), the casts it chose (`CastHistory`), and who carries it; the state holds the sequences open
  (`FightSequence`), and moves a fighter on a slide, a carry and a throw. `FightCombatants` gives the engine the fighters.
  Since 9e (D199, D203), the character's state holds its spells as the server listed them and its transformed form's, the
  fight's state the spells the server's context lists for the fight, the character's own and not a summon's it controls
  (D279), and the team's options; a turn puts the fight in its fighting phase, as a client that rejoins a fight gets no
  fight's start. Since 9f4 (D279), the fight's state holds the marks on the cells as the server sets and takes them back,
  glyphs, traps, bombs' walls and portals (`GroundMark`), which `ImaginedFights.MarksOf` gives the engine; since D492, a
  teleport from a portal onto another of its team closes both until a turn begins (`GroundMark.IsUsed`). Since D461, it
  holds the fight's challenges (`FightChallenge`), each with its bonus, its targets as the server last named them
  (`FightChallengeTarget`, with the fighters allowed to strike it) and its result; `FightPlay` logs each challenge once, as its
  loop next sees it or at the latest as the fight ends, then its result as the fight ends. The bot sends none of the challenges' requests yet. Since D466, each turn plays for the fight's
  first easy challenge (`FightPlay.ChallengeOf`: its completion criterion in the pack's `ChallengeCatalog` read as a
  `TurnChallenge`) while the activity's profile asks it (`BotActivity.Challenges`, a follower its master's) and the fight is
  not judged risky; a plan that leaves it leaves it for the fight, and once a plan of the turn kept it, the turn's next plans
  keep it at any price (`TurnChallenge.KeptThisTurn`). Since D497, the owner's eleven more challenges of the blows and the
  kills too: `FightState.FirstElements` keeps the element of each fighter's first blow on the other team and
  `FightState.StruckEnemyId` the enemy the character's team struck last, and `FightChallenges.TurnOf` fills them in with the
  target the server named, read again before each plan of the turn.
- **The bot fights** (D198, D202, D235, D244), in `D3B.Bot.Fights`: `FightPilot`, one per bot, made by `Bots`, waits for
  a fight not over that the AI plays (`BotActor.Fights`): every fight under the host's `Fights:Alone`
  (`BotActor.FightsAlone`), else the running activity's own as its profile says (`BotActivity.FightsItsFights`); out of an
  activity, the fights are the player's. The bot connected and not paused, it runs `FightPlay` once the step the fight cut
  is over (`BotActor.RunInFightAsync`). `FightPlay`, one behavior, the same AI for every character: it waits until the
  server showed the character and its cells, judges the odds (`FightTactics.Odds`), prudent for the fight when it would
  lose (`TacticWeights.Prudent`, D198), beside allies of its group fearing the enemies' threat less (`TacticWeights.Group`,
  D454, its next turn weighed as alone, D460, an ally a bot of the host fighting as a mule counted as none, its blows out of the odds too
  (`IFightTeam.FightsAsMule`, `ImaginedFight.Without`, D579), closes the fight and blocks spectators (D216), unless the host's
  `Fights:Spectators` lets them in (`FightConduct`, D590, set from the app's settings too, D596), sets the challenges' bonus the
  activity's profile asks once the server answered the client's own (`BotActivity.ChallengeReward`, D438; a follower its master's,
  D446), places the character
  (`FightTactics.Place`, the threat there only that of the enemies the server's turn order lists before its first turn,
  D478; instead, when the host's `Fights:Placement` says so, the free cell nearest an enemy or furthest from them,
  `FightTactics.PlaceByDistance`, D620) and says it is ready, after the fight's pace unless the host's `Fights:ReadyAtOnce` leaves it out (D590); each turn it plans (`FightTactics.Plan`) from the fight as the AI imagines
  it (`ImaginedFights`, `CharacterSpells`, a lineage's spell at the grade the server listed, D608; the spells the host's
  `Fights:ExcludedSpells` lists left out of the character's own, D621), its sword's blow among its casts (D220), sends the plan's first walk or cast,
  waits for the server's answer and the client's acknowledgement, plans again, the states it began the turn with held by
  every plan of the turn (`FightKnowledge.TurnStates`, D503), and ends its turn as soon as the plan is
  empty. A character whose profile fights as a mule (`BotActivity.FightsAsMule`, D579: a flag `Mule` in the follow's, the
  hunt's, the harvest's and the dungeon's settings) is placed with `TacticWeights.Mule`, the prudent fear and no reach of its
  own, sets its bonus and says it is ready as any other, and ends each of its turns at once, at the fight's pace, acting nothing. The odds, the placement and every plan are searched on `FightSearches`, the host's threads for the AI, half its
  cores (two at least) and below the normal priority, made by `Bots` at the first fight: the thread pool, which the relay's reads and
  writes run on, is never held by a search (D508).
  A summon of the character's the client controls plays its turns the same, the fight imagined from its view, its
  spells its grade's (`FightState.IsOwnTurn`, D271), and so does a companion of the character's, such as the Astrub Knight
  (`Fighter.MasterId`), its spells those the server lists for it (`FightState.ListedSpells`, D443), protecting its master
  as a summon protects its summoner (`Combatant.MasterId`). Every request but the turn's end waits `BotDelays.FightAction` first, the owner's
  0.3 s (D479), and every wait ends with the fight. A cast the server refuses with an error text is not weighed again that turn
  on that cell, and the next turn weighs it anew, since what the server refuses depends on what it sees (D407); one it
  leaves unanswered is not cast again that turn, and not that fight once a second turn left it unanswered (D510). The player's placement, readiness, casts, walks and turn's ends pause the bot
  (`PlayerActions`), not a turn's end the client marks as its own (D252): in its inactive state, whose first in a fight
  the journal says (`BotEvent.ClientInactive`, D366), and which the game session withholds from the server while the AI
  plays, so that the AI's turn goes on (`IRequestWithholder`, D367). An activity that fights its own has the fight
  answered once over (`BotActivity.OnFightOver`, `BotActor.LastFightEnd`): harvesting resumes, pauses or stops as "After a
  fight" says, a lost fight as "After a lost fight" says, resumed once its whole life is regained, however
  many in a row (D481); the hunt's three in a row end it (D198). The
  character's state keeps every characteristic the server gives out of fights (`CharacterState.Characteristics`,
  `CharacteristicTotals`, D263). The strategies of 9g, a profile each character played, are gone (D244).
- **Groups** (D430 to D432, D437), in `D3B.Bot.Groups`, registered by `GroupsModule`: `FollowActivity`, the "Follow"
  activity, its one setting the master (`FollowSettings.Master`, `SettingKind.Character`, a character of the accounts page
  by `CharacterKey.ToId`). A follower is in its master's group while its activity runs (`GroupDirectory`, `Bots.Groups`, at
  most seven, no follower leading). Each bot has a gate (`IActionGate`, `BotActor.Gate`), which `BotContext.SendAsync` goes
  through: the master's, `GroupGate`, holds the requests that start an action out of a fight while a bot follows it, but
  its walks and map changes (D447), before which it only leaves a party another leads that lacks a follower and invites its followers (D457),
  and for those it holds leaves such a party, invites its followers by name, and waits with no delay until each is connected, not
  paused, out of a fight, on its map and in its party (`GroupChain.Missing`), the party it is in whoever leads it, one
  another leads kept while it holds each follower (`GroupChain.HoldsAll`, D471), the card saying whom for
  (`BotActor.WaitingFor`); a follower missing five minutes of one wait, but fighting or healing, is left behind, and out of the
  group's bank, until the master finds it with it or it leaves the map it was left on (`GroupGate.LeaveBehindAfter`, D490),
  the journal saying so; its own requests go past it (`BotContext.SendNowAsync`). So every profile leads unchanged. The
  follower's steps keep the party (its master's invitation accepted, others refused, a party its master is not in left, the automatic
  options turned off at each party joined, D437's measure), then follow in real time (D447): with its master it copies
  each of its walks as the server shows it, to the cell the master walks to, else it changes maps towards the master by
  the world's paths, whatever the others' order, a whole journey only when its master is more than one change away
  (D456), a step aside after three changes failed in a row by a way of one (`MapWalk.StepAsideAsync`, D464), each in its own haven bag as the master is in his
  (`GroupChain.Together`); the master's party's order (`GroupChain.Order`) is only the card's and the bank's (D442). A wait reads the bots it waits on before
  deciding (`BotSeen`), so that no change made between the decision and the wait is missed (`GroupWaits`). A master the player
  plays by hand (`BotActor.IsPlayedByHand`, set by the player's first request and cleared by the app's pause or the resuming)
  still leads (`BotSeen.Leads`, D601): its followers copy its walks, change maps after it, join its fights and enter the
  dungeon whose room it stands in, or the follower's own on the map the boss's win leads to; a master the app paused, or
  disconnected, holds them where they stand (D432), and the app offers that pause on a character played by hand
  (`RunState.PlayedByHand`). In a fight
  (D440), each bot has a part too (`IFightTeam`, `BotActor.Team`, `GroupFight`), which the AI asks during the placement
  (`FightPlay`), from the fight itself: a master with followers, or whose fight the server locked to its party, refuses
  spectators only, opens a fight the server kept closed from its last (D471), each option toggled only when the fight
  shows it otherwise, and says it is ready once each follower on its map is placed; a follower in its master's fight sets
  no option, and any other fight is closed and refused to spectators as one alone. The follower joins its master's fight by request
  (`FightJoinRequest`) as its party is told of it on its map, its master's own state saying the fight is in its placement
  and open (`FightState.IsOpen`): its options listed, after the placement's cells, and the one that closes it off (D475).
  Before any action (D441), the gate waits too for each follower's life over the share the master's profile heals under
  (`GroupLife`, the life its activity watches), and the follower with its master eats what only heals, else regenerates.
  A group the game can follow (`GameFollowing`, D476: every account subscribed, every follower of level 10 or more, the master
  leading its party) turns the game's options on instead: the follower's client walks after its leader and the server joins
  it to its leader's fights and sets it ready. The follower then copies no walk while it follows, asks to follow again on its master's map
  while it does not (`CharacterParty.FollowsLeader`, from the server's answers and words), goes by its own paths once the
  game did not bring it to its master's new map within 10 s, and joins by request a fight the server did not join it to
  within 1 s, its options turned on again: the server tells no member of such a fight, so the follower finds it in its
  master's own state, its number read at the fight's start (`FightState.FightId`) and the map it began on, before any
  word of the party (D594); the master's gate asks its members to follow it while one with it does not.
  Its client's walks and map changes, out of a fight, are not the player's while it follows (`PlayerActions`, D477), and in
  its master's fight it places itself once and leaves its readiness to the server (`IFightTeam.LeavesReadyToTheGame`,
  `IsPlaced`): the master waits for it placed, its being placed waking that wait (`GroupDirectory.Touch`).
  A master whose activity banks unloads through its group's bank (D442, `IGroupBank`, `BotActor.Bank`, `GroupBank`), which
  its run asks before each step: a follower full at the pods the activity watches takes the group to the bank, each
  follower gives the master what it carries by an exchange, its whole stacks in one request and a part of one by a move
  (D482), its readiness once 3.5 s passed with no change (D458)
  (`CharacterState.Exchange`, `GroupGifts`, the round in
  `GroupDirectory.Collect`), and the master deposits, first and again when an exchange does not conclude, all it does not wear but its food (D452),
  the stacks the bank left, such as a quest's objects, left for the rest of that unloading (D457); the stacks an exchange
  left are offered no more in that unloading, the round telling the follower which and whether the food goes
  (`GroupCollect`), and a profile depositing all but what is worn (`BotActivity.DepositsAll`) banks the group's food too (D459).
  What the master's profile keeps (`BotActivity.Keeps`, the round's `GroupCollect.Kept`) neither the master deposits nor a
  follower gives, and a profile watching no pods may still take the group's bank (`BotActivity.BanksTheGroup`), each member full
  as its `IsFull` says of it, then hears of it (`BotActivity.OnGroupUnloaded`): a dungeon's, keys and keyring kept (D529).
  A master in a dungeon says which (`BotActivity.DungeonInside`): the follower goes to its door and talks to its keeper with
  its own key or keyring, waits there without one or turned away, and inside a dungeon its master left talks to the exit's NPC
  of its map (D528, `DungeonDoors`, shared with the dungeon's own activity). The other way, a master gives a follower what it
  lacks by an exchange the follower asks once a round (`GroupDirectory.Hand`, `GroupHanding`), the master moving its stacks in
  and saying it is ready first (`GroupHand`), such as a dungeon's key at the door (D569).
- **Fighting** (D236, D241, D245 to D249, D259), in `D3B.Bot.Fighting`, registered by `FightingModule`: `FightActivity`, its
  settings `FightSettings`. Each step heals, then on a map of the zone walks onto the cell of the nearest group the
  settings allow (one holding an archmonster first when the profile captures souls, D622), monsters or families of monsters chosen, a family a race (`ChosenMonsters`), with no judgement of its
  strength: the group's size and exclusions are all the settings ask, and the place is chosen for the character's level (D387,
  which supersedes D249's and D267's turning away of groups; `GroupJudge.OddsOf` and the rest stay for `scripts/fights/HuntBench.cs`
  alone, nothing in `src/` calls them),
  and sends `AttackMonsterRequest`, measured from the group's own cell (D239); a group the server answers nothing for is left
  for the visit. Else it travels to the nearest map of the zone left, stopping on the first map of the zone on its way
  that holds such a group, gone through or not (D259), isolated maps last when the settings take them
  (`HuntingGround`: the sub-areas chosen, or the one whose monsters are worth the most at the character's level among
  those of at least 10 maps on a world map; a sub-area that also holds maps on a world map loses its interiors, D388; the maps reached only far round left out, `IsolatedMaps`, shared with
  harvesting's zone), the tour starting again once every map was; chosen by the activity, the ground is a rotation of sub-areas
  as harvesting's (`HuntingGround.Rank`, `FightRotationZone`, D391). Its fights are its own, the AI playing them; it counts
  them won and lost, banks its loot, and answers a lost fight as harvesting does, three in a row ending it. With its flag
  `FarmAnomalyFragments` on (D501), it drinks a carried Minor Uchronic Elixir through `ObjectUse` when alteration 50 is absent
  or at 0, before a step or an attack, and waits for the grant, three uses not granted in a row ending the tries. With its
  flag `CaptureMounts` on (D533), the families ticked of Dragodindes, Muldos and Volkornes (`BotActivity.MountRaces`, races
  21, 155 and 183), the main, never a follower nor a summon, tames a wild mount with the taming spell its worn capture net
  gives (`MountCapture.TamingSpells`) before any blow, its mounts spared meanwhile, and says once a fight that it wears no
  net when it holds no such spell; a taming the server does not take ends the fight's capture, and a species' net tames
  only its species (`MountCapture.RacesFor`). Before attacking a group (D565), the main wears in the fight consumable slot,
  position 31, through `ObjectWear` and `ObjectSetPositionRequest`, the best carried net for the group's mounts that its
  Éleveur level allows (`MountCapture.NetFor`, `Nets`), or, with its flag `CaptureSouls` on and an archmonster in the group,
  the smallest carried soul stone that captures the group's highest level (`SoulCapture.StoneFor`, `Stones`), saying in the
  journal when none fits; in the fight, against an archmonster, the main casts the soul capture, spell 413, on itself
  whenever the rules allow it, before the blows (`BotActivity.CapturesSouls`), until the server refuses one. Its
  sub-areas are suggested by the
  monsters chosen (`GameReferences.SubAreasLiving`). `FightPreviews`, one per host, says in the profile editor what the
  settings lead to: the ground's mini-map, its maps, monsters and their levels, the nearest bank (`NearestBank`, shared
  with harvesting's) and isolated maps, and the place for each character (D246). Harvesting's fights are the AI's as its
  profile's "The AI fights" says (D235).
  Its third mode, `Items` (D623 to D625), fights for goals, `FightSettings.Goals`, a list of `ItemAmount` (`SettingKind.ItemAmount`):
  each step counts them (`FightGoals`) in every stack of the bags and in what the account's bank held when last read
  (`BankLedger`, one per host, `Bots.Ledger` and `BotContext.Ledger`, which each `BotActor` tells what the bank held as it
  closes, whatever opened it, D627, kept in the database),
  goes to the bank first when no run read it yet and the bags alone miss a goal, and ends the activity once each is met. The
  place chosen by the activity is then ranked by `DropPlanner` (each unmet goal's expected drops per monster met over what it
  lacks, summed, through `HuntingGround.RankBy`, the pack's drops' conditions answered by `D3B.Engine.Criteria`, one it cannot
  answer counted), drawn again as a goal is met; a goal no monster the character may face drops is set aside
  (`DropPlanner.Unplanned`, judged again at each level gained), the activity failing finally once only those are left. The journal says a goal met, set aside or
  dropped only under a condition the bot cannot check in an `ActivityNoteEntry`, whose `GameText` the app writes in the
  player's language. `GameReferences.ReachOf` (`DropPlanner.ReachOf`) tells the editor an item no monster drops, or drops only
  under such a condition.
- **Dungeons** (D520 to D529, D569), in `D3B.Bot.Dungeons`, registered by `DungeonsModule` as `dungeon`: `DungeonActivity`, its
  settings `DungeonSettings`, the dungeons chosen in the form as `SettingKind.Dungeon` (`GameReferences`, each with the least
  level it lets in from). It reads the dungeons of the pack's `DungeonCatalog` the profile
  lists, and each step does what the character's map wants: in a room of one of them, that one is run; else the next of the list
  in turn after the one last entered whose level the character has and whose keyring, when the dungeon is on it, or every
  required object it carries, those it cannot enter, whose door three journeys did not reach or whose keeper turned it away
  in the run left out (D524) until a restart, the run ending when none is left, a restart changing nothing of a level or a
  key; it travels to that dungeon's entrance map; on it, it talks to each NPC the server shows there, bankers aside, until
  one lets it in, each reply chosen among those the question offers (`NpcTalk`'s chooser, D522): the keyring's first, then the
  key's, then the keeper's confirmation, else a story's single reply no list names, 12 a talk at most (D603). In a room, its information come and a group shown within 5 s, it regenerates to the
  profile's share of life, then fights the room's groups through `MapFight`, the AI playing each, and the server's move after a
  win makes the next step the next room's (D525); a room is won by a fight won in it, or with no group it can attack, its groups
  attacked again up to 3 times when no fight began, a held walk let go of first, the last room's then failing the run (D598); from
  a won room the server did not leave the nearest room not won in the run is travelled to through the graph. A fight lost leaves
  the dungeon for the run. With every room won, or on the map of the dungeon's sub-area the boss's win leads to, which an activity
  begun there knows by an NPC shown (D598), it talks to the NPCs there until one lets it out by a reply of the pack's exits,
  a story's single replies taken as at the door (D603), and counts the run (D526), done once the profile's `Runs` are. Out of every dungeon it banks the loot of its fights, keys and
  the keyring kept, once its weight and the most a run of the next dungeon brought reach the banking share (D527); never inside.
  The keeper's and the exit's talks are `DungeonDoors`', which a follower uses too. A master leaves out of its turn a dungeon one
  of its followers connected and not left behind cannot enter, its level, or its key when its own spare keys, beyond what its
  own entry needs, do not cover every follower lacking one (`DungeonKeys`, D569), or whose keeper turned one away
  (`FollowActivity.TurnedAwayFrom`) (D528, the host's `Bots`); at the door, before the keeper, it gives each follower lacking a
  key one of its spare ones by an exchange (`GroupHand`), three exchanges in a row not concluding shutting the dungeon for the
  run (D569); it says which
  dungeon it is in (`DungeonInside`) for its followers to enter behind it; and its group banks together, as each member is full by
  the same estimate, every member keeping its keys and the keyring (D529, `BanksTheGroup`, `Keeps`).
- **The zaaps' discovery** (D499), in `D3B.Bot.Zaaps`, registered by `ZaapsModule`: `ZaapDiscoveryActivity`, the "Discover
  the zaaps" activity, with no setting. It seeks the activated zaaps of the pack's atlas the character does not know as it
  starts (`ZaapTargets`); each step finds the nearest left by the world's path with the zaaps known so far, travels there,
  a teleport counting as 5 changes (D167), and waits 5 s on its map for the server's list of the zaaps known, which comes as
  the character enters an unknown zaap's map. A zaap no path leads to, whose journey fails, or that the list does not name
  is given up for the run; the activity is done once none is left, and fails in a haven bag it cannot leave. Its report
  counts the zaaps discovered of those sought, warns of each given up, out of reach or not taught, and draws them as a zone.
- **The transfer** (D550 to D552), in `D3B.Bot.Transfers`, registered by `TransfersModule` after the zaaps':
  `TransferActivity`, "Transfer between bank and guild chest", with `TransferSettings`: the direction, everything or the items
  chosen by category (`ItemCategory`, the inventory's tabs), type (`SettingKind.ItemType`) and item, the types and items left out
  (`TransferFilter`), the quantity of each item, what to do with a refusal (`TransferRefusal`), a dry run and the zaaps. A step
  with nothing carried goes to the source, puts back what the destination refused, takes out what the settings choose and the free
  pods hold, weighed with the pack's weights, and leaves; a step with something carried goes to the destination and puts in what it
  took: before its takes a round notes each stack's own share, and a put takes only what a stack holds above it. `TransferBags`, one per host, keeps those shares and the items carried for each character with the game connection their ids are of, so that a run started on the same connection puts in first what the last one, stopped, carried (D563); a storage closed under the takes is opened again, three openings in all. `EmptyBagsFirst` puts in the bank, at the run's first step, all the bags hold but what is worn (D564): from the bank, nothing of it
  counted as moved and the round's takes following in the same opening (D575). A put in the bank sends every stack carried whole by
  one request, as the deposits do, then a stack at a time one its take joined to the character's own (D577). A take out of the bank sends by one list the stacks it
  takes whole, weighed so that the pods hold them all, then a stack at a time what it takes in part; a list the pods cut ends the
  opening's takes, one the bank refuses goes a stack at a time (D580). In the chest, a stack at a time. `TransferBags` also keeps, for each character and each way, the items the destination refused for good (`NotExchangeable`, `TypeRefused`), by their ids in the tables, which a run begins with given up (D572). Openings climb the recovery ladder (D518); a missing right, a place out of reach or a
  character too loaded ends it, final. Its report counts the objects moved and each item, and warns of each item given up.
  From the bank into the bags (`TransferDirection.BankToBags`, D634), a round takes and leaves, and the transfer is done: what it
  took stays in the bags as the character's own, `AtMost` counts what the bags already hold, and `EmptyBagsFirst` is passed by.
- **The maps' graphics** (D138), in `D3B.Bot.Interactives`: `GraphicSkills`, one per host, holds what the server said the
  elements of each graphic offer, every skill seen, none for an element that offers none; `GraphicLearner`, an observer of
  the game connections registered by the bots module, teaches it from every map's information any bot receives, by the
  elements the server lists on the map, whatever the activity. D3B's database keeps it from one run to the next.
- **The NPCs of the maps and their dialogs** (D383), in `D3B.Bot.Npcs`: `KnownNpcs`, one per host, holds the NPCs the bots saw on
  each map (`KnownMapNpc`: actor id, cell, direction, how often seen), the questions they asked with the replies offered
  (`KnownNpcQuestion`) and what followed each reply (`KnownNpcOutcome`: another question, the end, a new map or an exchange,
  counted); `NpcLearner`, an observer of the game connections, teaches it from every map's information and every dialog,
  the requests of the player's client and D3B's own alike, a reply being followed by what comes within a second.
  `KnownNpcs.OnMap` is the reading. Ids only: the server sends no NPC's name nor a dialog's text. D3B's database keeps it
  from one run to the next.
- **The journal** (D112, D113), in `D3B.Bot.Journal`: each bot's last 2,000 entries (`BotActor.Journal`), written by the
  behaviors once an action is over, with its outcome and duration: a walk asked for itself, a map change, a use, a
  travel, banking; then the bot's connection, pause, resuming and fights, and its activity's start, interruptions,
  unloading and end. An action begun within another (`BotContext.BeginAction`) is one deeper, and a walk made for
  another action has no entry. Entries name the game's ids, never the protocol's messages. `RecentItems<T>` keeps them,
  read by the app as they come.
- **The journals on disk** (D504), in `D3B.Bot.Journal`: `JournalRecorder`, a hosted service of `BotsModule`, reads every
  second what each bot's journal and `HostProblems` got since its last pass and appends it through `JournalFiles` to
  `Journal:Directory` (`%LOCALAPPDATA%\D3B\journals`), a folder a source (`<account>-<character>`, `host`) and a file a UTC day,
  a day's file stopping at 20 MB; it writes once more as the host stops and is flushed by a report or a save before they
  read. `JournalText` writes a line: the UTC time, then the record in the invariant culture, the same text a report holds.
  `JournalRetention` deletes the oldest day files past 7 days and 250 MB (`Journal:Retention`), as the host starts and at
  each new day.
- **The trace** (D349, D350), written by `D3B.Studio.Behaviors`, its records in `D3B.Bot.Runtime` (D393): each bot's last 1,000 decisions of its behaviors' runs
  (`BotActor.Trace`, `TraceEntry`), apart from the journal, which says what the bot did: a state entered or none holding,
  an urgent state's cut, a rule played or failed, each step of an action or activity played, done, cut or failed with
  what it said it does, and a threshold the activity watches as it comes to hold or stops holding. Each line names its
  run by when it began, for the studio's trace and 7g's history.
- **The host's problems** (D114): `HostProblems`, a logging provider, keeps the host's last 2,000 warnings and errors
  that name no bot.
- **Delays** (D151, D152): every delay goes through `TimeProvider`, and every wait of a behavior reads `BotDelays`
  (`BotContext.Delays`): the client's display time after a map and after a window, 0.5 s measured and up to 3 s; the
  server's answer, 3 s; a walk's arrival, 1 s, and each of its steps, 0.5 s; the new map, 10 s; a use's end, 2 s; a
  deposit's follow-up, 1 s; recovery, 30 s. Each is its measured value by default, the least, raised only, a fixed value
  never drawn at random. `Bots.Delays` changes them for every bot at once, and a request waiting for the map reckons its
  display time again once waited. The host reads them from its configuration in seconds (`Delays:Display`,
  `Delays:Answer`, `Delays:WalkArrival`, `Delays:WalkStep`, `Delays:Placed`, `Delays:UseEnd`, `Delays:BankFollow`,
  `Delays:Recovery`), and one below its measured value stops it, saying which. An activity's own delays stay its own,
  such as `HarvestActivity`'s.

## Network and protocol

Built in session 3b (D35 to D38): the relay of the connection phase, in `D3B.Network`, registered by the network module
(`NetworkModule`, in `D3B.Bot`, after the data and protocol modules, and requiring the protocol module, D48); in session
3f, the game connection (D51 to D53); in session 3h, the game read and acted on (D60 to D62).

- MITM only (D23): Kestrel takes each official client's connection, and D3B opens the matching connection to the server.
  Both sides are a `ConnectionContext` (D8). `RelayServer` runs Kestrel's server as a hosted service, with no web host,
  on `Network:Address` (127.0.13.59): `Network:Ports` (5555 and 443) for the connection phase, `Network:Game:Ports`
  (5556) for the game, each endpoint giving the relay its route (`RelayRoute`). A port it cannot take stops the host
  (D36, D53).
- How a client reaches D3B (D35): the player starts it from the official launcher. While the host runs, `ClientRedirect`
  points the client's `ConfigUrl` at a copy of Ankama's configuration whose connection host is D3B's address, a `file:`
  URL, and gives the client Ankama's back when the host stops; it follows the launcher rewriting the file.
  `scripts/client.cs` checks it and restores it after a crash. No `hosts` line, no elevation.
- `RelayConnectionHandler` finds the connection's server through `UpstreamLocator`: for the connection phase, the
  connection host Ankama's configuration names, on the port the client chose; for the game, the server whose ticket the
  client presents. It relays the bytes as they are, both ways, any number of clients at once. A side closing closes the
  other. With an `IRelayInterceptor` in the services, it asks it for each connection's `IConnectionInterceptor`, showing
  it the connection (`IRelayConnection`), reads each side as frames, shows it each whole one, and holds the frames it
  asks for until whole, forwarding what it gives in their place; a frame not whole within 5 s, or longer than 64 KiB,
  goes on as it came, and a side that is no frames is watched no more (D49, D51). Through the connection, D3B sends the
  server frames of its own: each goes between two of the client's frames, at once or once the client's frame in
  progress has gone whole, and fails when the connection closes or its client's bytes are no frames (D61). Nothing is
  ever sent to the client.
- The game connection (D51 to D53): the connection phase's interceptor has the server's frames held from the client's
  server selection to its answer, and rewrites a success understood whole, its host to D3B's address and its ports to
  the game listener's, keeping the real game server and the ticket in `GameServerSelections`. The client speaks first on
  the game connection, its first frame presenting the ticket: the game listener reads that frame before connecting
  anywhere, finds the selection waiting for its ticket among the frame's values by the wire format alone
  (`ProtobufValues`), and connects to that selection's server. A connection presenting no ticket waiting is closed.
- The game, read (D62): `RelayDecoder`, the relay's interceptor, gives each game connection a `GameSession`, which
  decodes every frame through the translation (`DecodeGame`, D58), shows it to every `IGameObserver` in the services,
  and logs it at the debug level by what it carries, never by what it holds. It rewrites no frame of the game, and
  holds the client's only while its bot's `IRequestWithholder` asks, the AI playing a fight, so as to withhold from the
  server the turns' ends the client sends by itself in its inactive state: given no bytes for a frame it held, the relay
  forwards nothing (D367). An observer sees each session start, then each frame of both sides, from the relay's read loops: the bots post
  what they see to their inboxes (D9, D67). A game session knows its account once the client's first request presented
  the ticket the connection phase gave it (`GameAccounts`, D65).
- The client's other connections, to the launcher, Haapi, the chat and the CDN, do not go through D3B.
- The bot acts through that connection (D60): `GameSession.SendAsync` sends the server a readable request, encoded
  whole by `ProtocolTranslation.EncodeGameRequest` with the id -1 that every request of the first milestone carries,
  between the client's frames. D3B sends only the requests that start an action: walking, changing maps, using an
  element, acting on an NPC, replying, moving a stack or kamas into the storage, leaving a dialog, teleporting, leaving
  the haven bag. The client follows the server's answers as after its own actions, confirming a walk once arrived and
  asking what is on a new map, so D3B never sends those; the bot learns that an action is over from what the server
  answers.
- Framing, measured (D38): a varint length, then a protobuf message, in the clear. `FrameReader` reads frames from a
  `SequenceReader<byte>` without copying; it was measured with BenchmarkDotNet, dropped in D400. The game
  connection's envelope carries an `Any` whose type URL is `type.ankama.com/` and the obfuscated message's name,
  measured (D56); the connection phase has none.
- The obfuscated schema, built in session 3c (D39, D40): `scripts/schema.cs` reads the installed build's protocol from
  its IL2CPP code with Cpp2IL, its structure from the metadata and the encoding of every field from the machine code,
  and writes it as a `FileDescriptorSet` beside the build's pack, `schema-1.binpb`. `scripts/capture.cs --schema` reads
  captures with it, field by field; with `--messages`, the game's frames by the messages their type URLs name, in order
  and with their time, `--mapping` naming the readable ones (D178).
- The readable protocol, built in session 3d for the connection phase (D42) and in session 3g for the game's first
  messages (D55, D56): `.proto` files of our own in `src/D3B.Protocol/Connection/` and `src/D3B.Protocol/Game/`, which
  Grpc.Tools compiles into Google.Protobuf classes at build. Their numbers are the wire's of 3.8.2.5 (D607): a build that
  changes its schema renumbers the game's fields, so the files follow one build, and 3.7's numbers are gone (Q17, settled
  in part by D607). `ReadableProtocol` lists them. A game event marked
  `(d3b.readable.partial)` declares only the fields bot code reads; a request is whole.
- The mapping, built in session 3d (D43 to D45), in `D3B.Protocol.Mapping`. `scripts/mapping.cs` loads the build's
  schema (`ProtocolSchema`) and pins (`src/D3B.Protocol/Pins/<version>.json`), measures anchors in the build's captures
  (`CaptureAnchors`, by structure and type URLs only, the connection phase's in the captures' directory and the game's
  in its `game` directory, with the messages the game's frames carry), pairs every readable message and enum with its
  counterpart (`ProtocolMatcher`: pins, anchors, fields, then structural scores; `google.protobuf.Any` is its own
  counterpart), audits the result (`ContractAudit`, which counts what partial messages leave out apart from its notes),
  and writes it beside the pack, `mapping-28.binpb` (`MappingFile`, D342, D383), only when it holds. For what is left open it
  lists the build's messages that fit, which the maintainer pins (D54). The mapping records the schema's SHA-256 and the
  readable protocol's digest (`ProtocolDigest`); `MappingFile.FormatVersion` changes with `mapping.proto` or that
  digest.
- The per-build translation, built in session 3e for the connection phase (D47): `ProtocolTranslation`, in
  `D3B.Protocol.Translation`, exists only for a build whose mapping holds the contract and pairs every readable field and
  value with its own number, since the readable classes read the wire as it is. A frame is decoded once and understood
  only when its message encodes back to its length; one that is not is passed on as it is, and never rewritten. A game
  frame's type URL names the build's message, which the mapping turns into the readable one (`DecodeGame`, D58); a frame
  of a partial message is read without being understood whole (D55).
- The version gate (D48, D172): the protocol module (`ProtocolModule`, in `D3B.Bot`) registers `ProtocolSource`, which
  finds the build's schema and mapping beside its pack on this machine, else among the app's own, and the translation,
  which the host asks for before it starts. Without a mapping that holds, the host logs what fails and the commands mapping the
  build, `scripts/schema.cs` then `scripts/mapping.cs`, which need no capture, and exits with code 1.
- The connection phase, decoded (D49, D51): `RelayDecoder` gives each connection phase a `ConnectionPhaseSession`, which decodes every frame through the translation and logs it by the readable fields
  its oneofs hold and its length, never a value, a frame not understood being a warning, and rewrites the server
  selection's answer.
- The official client logs in by itself, through Haapi and the login handshake. D3B never does (D23).
- Captures (D37, D409): each connection's raw reads go to a `.d3bcap` file in `%LOCALAPPDATA%\D3B\captures`. The game
  connection's go to its `game` directory, apart from the connection phase's that the mapping tool reads (D53), and
  are recorded by default (`Network:Captures:Game`, on): `RelaySettings.RecordsGame` and `GameCapturesDirectory`. The
  connection phase's holds the account's login token and stays opt-in (`Network:Captures:Enabled`, which records the
  game's too; `RecordsConnection`, `ConnectionCapturesDirectory`). `CaptureRetention` (`Network:Captures:Retention:Days` and
  `:Megabytes`, 7 and 1,024, 0 lifting a limit) is applied by `RelayServer` when it starts: it deletes `game`'s captures
  past the age, then the oldest while the rest is over the size, and a capture still open never, since it opens each one
  to nobody else before deleting it. Never committed. From format 2, the frames D3B sends the server are records of their
  own (D61). `CaptureReplay` plays one into pipes, D3B's frames into a pipe of their own when asked; tests build their
  own, and `scripts/capture.cs` describes them by structure. Decoded messages come from replaying them, for the
  protocol inspector and the replay tests (D63).
- The relay's timeouts (D151): `RelayTimeouts`, how long it tries each address of the server, keeps a side open once the
  other closed, holds a frame not yet whole, and keeps a server selection for its game connection, 10, 5, 5 and 60 s by
  default and raised only; read once, as the relay is built, from `Network:Timeouts:Connect`, `Close`, `Hold` and
  `Selection`, in seconds, into `RelaySettings`.
- The protocol inspector's frames (D115), in `D3B.Bot.Inspection`: `FrameRecorder`, a game observer, keeps each bot's
  last 3,000 frames, both sides, and D3B's own requests, which observers see apart once sent (`IGameObserver.OnSent`).
  `FrameFields` gives a readable message's fields, the ticket hidden, or the shape of one the readable protocol lacks;
  `CaptureFrames` reads a game connection's capture of the installed build through its translation.
- Bug reports (D409 to D411, D423), in `D3B.Bot.Reports`: a report is one `.d3breport` zip. `CaptureScrubber` copies a
  capture with what names the account overwritten, by value and at the same length (`CaptureWriter.Copy` rewrites a
  record at its own offset): the ticket and the client's other opaque strings by shape (a run of 32 characters or more of
  digits and `a` to `f` in the bytes the client or D3B sent) and the ticket by value, and the names of the characters of `CharacterListEvent` and
  `CharacterSelectionEvent`, read through the translation, wherever a string field of either side equals one (and raw
  bytes for a name of 6 bytes or more). A capture with no character list, or whose copy still holds a secret or a name of 6 bytes
  or more, is refused (`CaptureScrubException`).
  `CleanCapture` is the only form of capture `ReportContent` takes. `ReportTexts` writes the journal, the trace and the
  settings that differ as text, `ReportIdentity` turning the character's name into its number and the player's folder into
  `%USERPROFILE%`. `ReportWriter` writes the
  zip with `manifest.json` last (sizes, SHA-256, `hasMessage`); `ReportReader` reads one as untrusted input (64 entries,
  256 MiB an entry and 512 MiB in all by `ReportLimits`, expanded bytes counted as they come, only the names of
  `ReportFiles`, every file checked against the manifest). `ReportAssets` (`D3B.Studio`) gives the profile played and the
  assets it reaches, and `ReportKnowledge` (`D3B.Storage`) what the bots learned, by ids. `scripts/report.cs` unpacks
  a report under `artifacts/reports/<code>/`, prints the message first and replays its fights. The app's action (BR3, Help,
  Report a bug) is `ReportDialogViewModel` in `D3B.App.ViewModels.Reports`, three steps in one dialog: the form (area,
  character, the optional message of 1,500 characters that the field stops at, with the warning about personal data), the
  preview and the report written. `ReportSourcesFactory` reads from the host what a character's report is made of: its
  bot's journal of the last 24 hours from disk, at most 8 MB (memory's when the disk has none), the host's problems of the
  same day (`host.txt`, D504), its trace, the profile it plays through `AccountBook` and `ReportAssets`, what the bots learned, the
  settings the player changed, and its capture, found by the id of its bot's last game connection
  (`BotActor.ConnectionId`, `ReportCaptures.Find`: the relay ends a capture's name with it), read while the relay may still
  hold it open. `ReportDraft` cleans the capture, makes each part a `ReportPartChoice` the player reads and unchecks (the
  capture of a game's report is required and cannot be), and writes `<code>.d3breport` in `%LOCALAPPDATA%\D3B\reports`;
  in an app that cannot send, the code is copied and the folder opened. In an app that can, the preview's one button writes the file and sends it, and the code and the
  folder are offered only when the send does not go through. A character is offered with its portrait and its level said once
  (`ReportCharacterChoice`). Sending (BR4): `DiscordReportSink` posts the saved file to a private
  Discord webhook in one multipart post, an embed of the code, area, versions, character number and the message as its text, with
  no mention allowed, and every failure a `ReportSendResult` (too large, rate limited, channel gone, refused, unreachable) whose
  detail never holds the URL; a report over `DiscordReportSink.DefaultMaxFileBytes` (20 MiB, measured) is not posted, and the
  dialog says the file is saved and to hand it over with its code. `ReportChannel` finds the webhook: the asset `webhook.txt` of the
  release `report-channel`, read when a report is sent and kept in memory, or `D3B_REPORT_WEBHOOK`; `ReportWebhook` accepts only a
  Discord webhook URL and hides its token when printed. `scripts/release.cs --report-webhook <file>` publishes the asset, replacing it
  when the webhook is revoked. The URL is in no tracked file.

## Game data

Built at step 2 (D24 to D33):

- `scripts/inspect.cs` describes the installed client, and `scripts/extract.cs` writes the pack of its build. Both read
  the client with the Unity readers copied from Dofus Remastered into `scripts/unity/` (AssetsTools.NET), the
  extraction through their typed readers, which walk an object's bytes by its type tree. The extractor checks the
  client against what D3B relies on before it writes anything. [client.md](client.md) records what the client holds,
  measured.
- A client build is named by its version (`ClientBuild`). A pack is one file per build and format, kept in
  `%LOCALAPPDATA%\D3B\data\<version>\data-<format>.pack` (`PackLocations`).
- A pack holds named entries, each a MemoryPack payload compressed with zstd, and an index at the end (D25).
  `PackWriter` writes it, compressing several entries at once in a deterministic order (D28). `GamePack` opens it by
  reading the index, then reads each entry when asked, from any thread. `PackCache` keeps the entries last read within
  a budget. A test fails when the serialized layout changes without a new `GamePack.FormatVersion`.
- A pack of format 18 holds (D27, D29, D139, D182, D219, D237, D238, D257, D265, D343, D369, D385, D414, D466, D520, D554, D600, D606, D626):
  - every map as its own entry, its neighbours, cells and interactive elements with their graphics (`MapData`), read
    through a `PackCache` by `GameMaps`;
  - the client's world graph, a vertex per zone of a map and transitions between them (`WorldGraph`), and the atlas
    of map positions, sub-areas with their resources and the monsters the client lists in them, areas and zaaps
    (`WorldAtlas`, `MonstersOf`, D238), both read once by `GameWorld`;
  - the game tables a harvesting and banking bot uses: items and their types, and the life an item's use gives back
    when that is all it does (`ItemCatalog`, `Item.Heals`, D257), jobs and skills
    (`JobCatalog`), interactives (`InteractiveCatalog`), banks and bankers with the replies that open the bank
    (`BankCatalog`), each read once by `GameTables`; items and jobs name their icon;
  - the weapons, each with its fight fields and effects, and the zone of each type of weapon as the client writes it
    (`WeaponCatalog`, D219), read once by `GameTables`;
  - the icons of every item, 32 pixels square in raw RGBA, the client's halved (D265), of the professions, 64, of the
    breeds' spells and their variants, 48, and of the monsters a sub-area lists, 64, by their look, decoded from the
    client's BC7 textures by the extraction tool (`IconCatalog`, each `IconTable` its size, D135 to D137, D237, D238),
    read once by `GameTables`; and from format 9 the classes' heads, 64, for each breed and sex (`IconCatalog.HeadOf`),
    and the client's white glyphs D3B tints for the game's concepts, 64, from its DXT5 textures, keyed by `GameGlyph`
    (D343);
    the app draws no spell's icon since the strategies went (D244);
  - the world's maps, from format 10 (D308, D369): the 40 worlds the client draws and their zooms, 100 % to 20 %, each
    world's origin, size of a map and size of its image (`WorldMapCatalog`, `GameTables.WorldMaps`), and each of the
    1,250 tiles, a JPEG of at most 1,024 pixels square, an entry of its own that `WorldMapTiles` reads alone, so that a
    view loads only the tiles it shows; where a map stands on an image is `WorldMap.PixelOf` (client.md);
  - what fights need, each read once by `GameTables`: the spells, their levels with every field and their effects, each
    with its zone, target mask and triggers as the client writes them, a zone's count of listed cells on two bytes from
    format 17 (D606), the spells' variants of two spells, and the Rogue's bombs and walls (`SpellCatalog`, in
    `D3B.Data.Spells`); the states (`SpellStateCatalog`); the effects, by the id spells name and
    the server announces (`EffectCatalog`); the monsters, their grades, spells by grade, characteristic ratios and races
    (`MonsterCatalog`); the breeds, their spells, roles and costs, and the lineages of 3.8, the spells' levels each gives by
    its level (`BreedCatalog`, D608); the characteristics and the Lua
    formulas scaling a monster's, kept and not run (`CharacteristicCatalog`). Their flags have the bits the client's code
    gives them, in D3B's own enums (D183). A cast names its level by id, a monster fighter its monster and grade (D184);
  - the NPCs, with the text naming each, and the questions they ask and the replies they offer with the text each reads, from format 11
    (`NpcCatalog`, `GameTables.Npcs`, D385): the server sends ids alone (D383), which the studio shows as these texts (`NpcNames`);
  - the hints of the world map, from format 12 (D414): the client's 835 hints with their category, picture number, name, map, world and level, the
    6 categories, and the hints' pictures, 64 pixels in raw RGBA by picture number (`HintCatalog`, `GameTables.Hints`, an entry of its own);
  - the challenges, from format 13 (D466): the client's 842 with their name, description, category, icon, monster, the challenges
    each excludes, and their completion and activation criteria as the client writes them (`ChallengeCatalog`, `GameTables.Challenges`);
  - the dungeons, from format 14 (D520, D522): the client's 187 with their name, levels, entrance and exit maps, whether the
    keyring opens them, their rooms, the objects they require, their bosses and the sub-areas that name them, and the replies of
    their keepers and exits the extraction finds by their French words, a key's, the keyring's, a keeper's "Oui." and the exits'
    (`DungeonCatalog`, `GameTables.Dungeons`);
  - the monsters' drops, from format 18 (D626): each drop's monster, item, chance in percent at each grade the client lists
    (`DropCatalog.Chances`, from the drop's `FirstChance`) and the index of its condition's text, sorted by monster then item, and the texts (`DropCatalog`, `GameTables.Drops`, the entry
    `monsters/drops`), looked up by monster or by item; the global drops and the server types' coefficients are left out;
  - in French, English and Spanish, from format 15 (D554), the texts these name (`GameTexts`), the app's language taking
    its own and any other English (`TextLanguages.Of`).
- Which interactive an element of a map is, and which skills it offers, the client's data does not say: the server
  does, when a character enters the map. The data links a profession's skill to its resource, and the resource to the
  sub-areas listing it.
- Packs, schemas and mappings are assets of this repository's releases, one release per client build, tagged
  `client-<version>`, each asset with its SHA-256 beside it, never committed (D10, D11, D24, D39). `ClientRelease`
  names them; `scripts/release.cs` publishes a build's pack, schema and mapping together, once the mapping holds, never
  replacing an asset already published (D33, D50). The app's release workflow takes them from there with
  `scripts/embed.cs`, checked, to ship them beside the app (D172).
- The data module (`DataModule`, in `D3B.Bot`, D31) registers, as singletons every bot shares, the installed
  `ClientBuild`, the `PackSource` that finds its pack, the `GamePack`, opened once and closed with the host, and the
  stores reading it: `GameTexts`, `GameMaps`, `GameWorld` and `GameTables`. The configuration names the client
  (`Client:Directory`) and the packs' directory on this machine (`Data:Directory`). With no client named, `ClientLocator`
  (`D3B.Data`) takes where the launcher's `release.json` says it installed it, when a client is there, else
  `%LOCALAPPDATA%\Ankama\Dofus-dofus3`; the tools of `scripts/` find it the same way (D502).
- Before the host starts, it opens the pack of the installed build (D172): the one on this machine, where the tools write,
  else the one the published app ships in `data/<version>/` beside its executable (`DataSettings.Locate`). Nothing is
  downloaded. With no pack for the installed build, the host does not start: it says which build lacks one and how to
  extract it, names that build to the app (`BotHostStart.MissingBuild`), and exits with code 1. The pack of another build
  is never used.

## Desktop app

Built in session 5a (D91 to D94), in `D3B.App`, on Avalonia 12, ShadUI and CommunityToolkit.Mvvm; its pages in 5b,
5c, 5e and 5d (D96, D101, D111, D120); its settings page in 6c (D151); redesigned in 6d (D159 to D162); published and
updating itself in 6f (D171 to D173); the studio's frame in 7c2 (D333 to D340); the characters, the inspector and a
character's tab in 7c3 (D341 to D348); the assets, a profile's tab, the bottom panel and the settings in 7c4 (D349 to
D356), the pages of D101 and D162 gone; made simpler after `next`'s shell from D513: an activity bar, one side bar, the
bottom panel and the Details hidden until needed.

- **The bots run in the app's process** (D91): `HostRunner`, in `D3B.App.Hosting`, starts the host's composition with
  the app, off the UI's thread, the pack's download included, and stops it once the window is gone, which disconnects
  the clients and gives them their configuration back. The window shows the host getting ready, running for the
  installed client's build, or why it did not start.
- **The studio's frame** (D320 to D322, D339), the mockup `docs/mockups/studio-7c.html` its reference: ShadUI's window
  given D3B's own template (`Themes/Window.axaml`), one title row 35 pixels high as `next`'s (D531), the logo and the menus
  File, Edit, View and Help on the left (`Themes/Menus.axaml`), the command centre in the middle of the window, up to 600 pixels,
  while it does not touch a side (`TitleBarPanel`, D540), then `next`'s layout toggles, the side bar, the bottom panel and the Details, each pressed while it
  shows (`LayoutToggles`, drawn from `PanelLeftGeometry` and its kin), and the window's buttons; under it the parts, then the
  status bar. Dark only (D320, D530): `Themes/Colors.axaml` gives ShadUI's keys D3B's values, `next`'s Dark Modern as discreet
  islands (the frame `#111111`, the parts `#181818`, the editor `#1f1f1f`, their edge `#232323`), and holds the studio's
  surfaces, one blue accent kept rare, green, amber and red for states. The app's own icon is the owner's logo (D231):
  `Assets/d3b.ico` for the window, the taskbar, the executable and the installer, `Assets/d3b.png` in the title row and
  the home page.
  The logo opens the home page; the gear moved to the activity bar (D513).
- **Icons** (D305, D331, D337, D532): Lucide's, as the next line draws them (1.72.0, a stroke of 1.5 on its grid of 24, grey
  but for a warning, an error, an update offered, play and success), `Themes/Icons.axaml`, which `scripts/icons.cs` writes, its
  ISC license checked, under the app's own keys such as `General.Search`, which stayed the IntelliJ icons' so that no view
  changed; `Icon` draws one on its grid of 16, repaints its neutral greys with a `Tint`, and greys it while its control is
  disabled, and draws a geometry for a module page's own icon. The game's own concepts take the client's own
  glyphs from the pack, painted in the colour of the text around them by `GlyphIcon`, a neutral dot without the pack
  (D336, D343); a character's portrait is its class's head on its breed's colour, its initials without it (`Portrait`,
  `BreedColors`, D343).
- **The activity bar and the side bar** (D513, as `next`'s shell): on the left of the window, a column of buttons (`Button.Activity`):
  Characters, Library and World at the top, each a view of the side bar (`SideView`), the one shown a rounded pill, chosen again
  it hides the side bar; the settings' gear at its foot, as VS Code's Manage (D531: the journal is the bottom panel's, its
  toggle in the title bar; the statistics open from the View menu or the search, `MainViewModel.ShowStatistics`, D516). The
  side bar shows one view, its header naming it small and muted, as `next`'s (`TextBlock.PartTitle`), its tools and the button
  that hides it after: the Characters view is the Outliner's characters, the World view its routes and zones (`OutlinerViewModel.Scope`,
  `OutlinerScope`, which follows `StudioLayout.View`), its header making a route or a zone (D515), the Library view the assets'
  tree with its tools.
- **The parts** (D321, D397, D513, `StudioLayout` in `D3B.App.ViewModels.Studio`): the side bar, the editor's tabs in the centre,
  the Details panel on the right, the bottom panel under both to the window's right edge (D547), rounded panels with a hairline edge, 5 pixels apart, none outlined (D531).
  The studio opens on the side bar and the editor; the bottom panel and the Details start hidden. The
  Details show when something is selected (a character, a route, a step, a zone) and stay as the hand left them while it stays
  selected (`MainViewModel.OnSelectionChanged`); the bottom panel when its journal, trace or a route's Sequencer is
  asked. Every edge is dragged on its own (`DockSplitter`), within bounds; a part hides by its × and shows again from the View
  menu, which gives the default layout back; Ctrl B shows or hides the side bar, Ctrl J the bottom panel, Ctrl Alt B the Details,
  Ctrl Space shows the Library. A drag's end, a part shown or hidden, the side bar's view and the advanced tools are remembered
  in `app.json` (`StudioLayoutState.Shown`, `View`, `AdvancedTools`), the default never written, the Details never kept (a
  selection shows them, so the next start would open them on nothing); the editor's tabs, the one shown and the bottom panel's tab
  too (D542, `StudioTabsState`, `AppPreferences.Tabs`), back once the host runs and its pages are read (`MainViewModel.RestoreTabs`),
  a tab whose subject is gone left out quietly, nothing written before they came back; an older file's widths are
  kept, its side bar hidden only if it closed both the Outliner and the assets, its other parts on the new defaults.
- **Advanced tools** (D513, `StudioLayout.AdvancedTools`), off by default, checked in the View menu, the search and the settings'
  Interface section: the Protocol tab of the bottom panel only with them (`BottomPanelViewModel.HasProtocol`); turned off
  while it shows, the journal takes its place.
- **The editor's tabs** (`EditorTabs`, `EditorTab`), as `next`'s (D531): they lie on the window's frame (`Border.EditorStrip`), the one
  shown rising with rounded top corners into the editor's island (`Border.TabHost.EditorTabHost`); the studio opens on no tab, the
  island then showing the mark and the main keys (`Watermark`, while `EditorTabs.IsEmpty`); the home page opens from the View menu (D406, D412;
  `EditorTab.IsPinned` is for a tab that must not close: no ×, `CloseAll` keeps it), then those that something opens: the world (`ShowWorld`, opened once a route, a step or a zone is
  selected, from the Outliner, the assets, the search or the home page, closed like any tab), a profile, a list of steps, a
  character, the settings, a module's page; each tab opened once, its view kept while it is open, closed by its ×, its
  neighbour then shown. A tab that reads the host shows where the host stands until it runs (`HostStateView`). Route and zone
  have no tab: they are selected in the world's (D397).
- **The home page** (D406, D514, `HomeViewModel` and `HomeView`, in `D3B.App.ViewModels.Home`; the view's context is `MainViewModel`,
  which holds the host's state it shows): the logo, the version, a pill of where the host stands and the banners of a host
  starting, of a build the installed app does not ship and of a host that failed; the characters' cards (`HomeCharacterViewModel`,
  online first: the portrait with a dot of its state, what it does, a click opening its tab, a button playing or pausing it through
  the run block, `RunBlockViewModel.Read` saying what it allows), or three steps to start while none is known; "Make" (a profile,
  a route, a zone, disabled until the host runs); the six assets of the project changed last
  (`HomeRecentViewModel`, the file's time, read again when `AssetLibrary.Version` moves, a click opens the asset where it is
  edited); the shortcuts. The lists are read with the window's 250 ms refresh and replaced only when they differ. Selecting a
  character in the Outliner does not show the world; a route, a step or a zone does.
- **The world, the studio's centre** (D395 to D397, `D3B.App.ViewModels.World`, the mockup `docs/mockups/studio-7r.html`): the
  studio seen as a game engine. `WorldSelection` holds what is selected (nothing, a character, a route and one of its steps, a
  zone) and tells when it changed; the viewport, the Outliner and the Details panel agree through it and never ask one another.
  - `WorldViewportViewModel` and `WorldView` are the persistent view of the world, a tab opened by a selection: one `WorldMapView` (D372) that stays, the
    toolbar over it (the world's layer, the tools **Select**, **Route**, **Zone** and **Record**, disabled until 7d4b, the typed
    id of a step, the view's menu, zoom, fit), the HUD under the pointer and the legend of what is edited. The editors are kept as
    D371, D375 and D394 made them (`RouteEditorViewModel`, `ZoneEditorViewModel`, `UndoHistory`): selecting a route or a zone,
    from the map or the Outliner, opens its editor without a tab and gives it the map's gestures; the viewport forwards the
    gestures (`SelectStation`, `TraceSquare`, `PinPathPoint`, `OpenChoice`, `BeginGesture`, the keys) to it and follows its
    scene, layer and selected step. Select presses what is there (a character, a step, a zone: `WorldMapView.ObjectPressed`),
    moves a step and pans; Route traces the selected route, or makes one on the first press when none is selected (`Creating`);
    Zone paints the selected zone with Paint, Erase and Sub-area likewise; a tool needs what it works on, so a selection that
    moves to something else leaves it. Keys: V select, B route or paint, E erase, R sub-area, Escape leave, and those of D375.
    Edit's Undo and Redo follow the route or zone selected. A step chosen on the map, a station pressed or a map traced, never
    moves the map under the pointer; only a selection made from a list brings what it selects into view.
  - The scene (`WorldMapScene`) holds what is edited, its stations and legs or its squares, and a `WorldMapBackdrop`: the other
    routes as faint straight lines with a node a step (`WorldMapBackdropLayer`), the zones tinted, the characters as discs with
    their names and, under a step's node, small dots by what it does (`WorldMapActionKind`, `RouteActionKinds`: harvest, fight,
    door, NPC, else). The backdrop reads the project, the editors open (their changes not saved included) and the characters
    (`WorldCharacterSnapshot`, from the bots); an eye closed in the Outliner leaves its route, zone or character off the map.
    Its layer follows the selection: a route in another world shows that world.
  - **Hints** (D414) are a layer of their own, outside the scene, the selection and the Outliner: `WorldHintsViewModel` (a tick for each
    of the client's categories and a switch, the pack's `HintCatalog` for the world shown, the names in the app's language, `HintPriority`)
    gives `WorldMapView.Hints`, which `WorldMapHintLayer` draws between the other routes and the edited route: the client's pictures
    (`GameIcons.Hint`, made when first drawn), those that would overlap thinned out by priority over every hint of the world, so that
    panning never changes the choice, and the name of the hovered one written over it. The hit test finds a `WorldMapHitKind.Hint`, which
    the Trace, Erase and Region tools take as the square it stands on and the Select tool pans over; the HUD says its category, level and coordinates.
  - `OutlinerViewModel` and `OutlinerView`: the world as a list, characters (online first, offline dimmed, a dot of their state,
    the step of their run), routes (each unfolds into its steps, with the dots of what they do), zones, each with an eye; a
    search; a click selects here, a double click opens a character's tab, the right click on a character opens its menu
    (`CharacterMenu`, which the cards had). The rows keep their objects between readings so that a scroll stays.
  - **Play in Editor**: while the chosen character plays, the viewport has a green frame and a
    caption (`FrameText`, which says the step and lap of the route it follows), and the character's disc a green ring.
  - **Following a run** (D419): `BotViewModel.Route` and `RouteText` read `RouteRuns` for the character ("North · step 4/8 · lap 3", "to step"
    while walking there, "back"), which the card's `Step`, the Outliner's character row, the Home page and the run block's detail say. `FollowedRuns`
    (`FollowedRun`: the position, the name, the initials and the colour) is what the Outliner (a badge of initials on the route row and on
    the step rows, hollow while walking, filled once arrived), the viewport (`WorldMapBackdrop.Runs`, `WorldMapRun`: a ring on the step
    gone to and the dashed leg from the step before, `WorldMapBackdropLayer.DrawRuns`) and the Sequencer read, one marker a character.
- **The Sequencer** (D395, D396, D413, `SequencerViewModel` in `D3B.App.ViewModels.Routes`, `SequencerView`, the control
  `SequencerGrid` and its scene in `D3B.App.Controls.Sequencer`): a tab of the bottom panel (`BottomTab.Sequencer`,
  `BottomPanelViewModel.Follow`) that exists while a route is selected. Each `RouteEditorViewModel` owns one; it reads the editor's
  steps as clips (`RouteClips`) and follows it (`Rebuilt`), and holds the tracks the user added and the clip selected. The grid draws a
  ruler, a row of the steps' zones and a track a kind of action in the map's colours (`WorldMapBackdropLayer.ColorOf`), clips in
  lanes, the steps selected tinted; it knows nothing of routes and tells a press on a step, a clip (the part pressed) or an empty
  cell, the pointer's move over steps, and the release. The view model turns them into a gesture (`SequencerGesture`: draw, stretch,
  move, copy): the steps are recomputed at each move from what they were before it began and set through
  `RouteEditorViewModel.ReplaceAnchors`, one change to undo (`BeginGesture`). `PressKey` answers the keys (arrows, Home, End, Ctrl A,
  Up and Down between clips, Alt with the arrows to move or stretch, Ctrl D, Delete, Escape); `Status` says what is selected, for
  the eyes and as a live region. The route editor keeps the steps selected as a value (`RouteStepSelection`: Control toggles, Shift
  reaches out), `WorldSelection.Steps` holds them for the Outliner and the map, and a node pressed with Control or Shift joins them
  without being carried off. The Details show a clip's action card (its values set once for every step it covers) and, for several
  steps, the actions all of them hold (`RouteClips.CommonCalls`, set by `RevalueOn`); one step keeps its own cards. The palette ("Add
  a track") lists the kinds the host knows; the dialog and the "+" of a route are gone, the sequences' editor keeps the picker.
  **Following a run** (D419): `SequencerViewModel.Follow` reads `RoutesViewModel.Followed` for the route and gives the scene a playhead a
  character (`SequencerPlayhead`: a column outlined and dashed while the character walks to the step, filled with a bar and initials once
  there), `RunStatus` says it in the toolbar, "Follow the run" (`KeepsInSight`) has the view scroll the ruler to the playhead
  (`BringIntoView`); `Hover` and `StepLit` tell the viewport which column the pointer is on, which `WorldMapScene.LitStep` lights on the map.
- **The run block** (D322, D338, `RunBlockViewModel`), no more drawn in the title row since D531, the model behind F5, F6, a
  character's tab and its home card: the chosen character, what it does live (the route's step when it follows one, D419), and only
  what its state allows: none chosen, play disabled; stopped, play; playing, pause and stop; paused, play and stop. Play starts
  what its card would, its own profile first, or resumes it; pause is `BotActor.Pause`, which cuts the step as the player's
  hand does and says it in the journal (`BotEvent.PausedFromApp`); stop ends the activity. F5 plays or pauses, F6 pauses,
  Shift F5 stops. A click on a character's card chooses it too, the inspector then showing it; a character chosen
  offline shows disconnected.
- **The search and the command palette** (D328, D334, D540, `SearchViewModel`, `SearchView`), Ctrl K or the title bar's command
  centre (`next`'s: the search's glyph and "D3B", 24 pixels), Ctrl Shift P with `>` typed (`SearchViewModel.OpenCommands`), which a
  backspace takes away: `next`'s palette, 600 pixels 4 under the title bar, rows of 26 pixels, the one chosen `PaletteActiveColor`,
  no scrim; the recent items first, then the Library's assets, the characters, the maps, the commands with their shortcuts
  (the studio's views among them, the protocol only with the advanced tools, and each character's play, pause and stop as its state
  allows, or forget offline, with its portrait, driving the run block as its tab does) and the settings, grouped,
  the text found lit; scopes by a click or Tab, `>` for the commands, `@` for the characters, which the watermark says; the arrows, Enter and
  Escape. An asset opens its tab, a profile's, or shows in the inspector; a character opens its tab; a setting opens its
  section; a map, found by coordinates or name once a
  letter is typed, shows in preview in the tab of the character chosen, else of the first online or known (D341). Help's
  Shortcuts opens it on the commands.
- **The status bar**, 24 pixels as `next`'s (D531, D541, `StatusBarViewModel` and `StatusFacts` in `D3B.App.ViewModels.Studio`,
  read at the window's refresh), every item on the right since D546: the relay's dot, its colour where it stands, the characters it
  carries beside it, its words as `next` says them (« Relais prêt · N en jeu », starting, closed, stopped with the host's failure)
  and its advice in its tooltip; then, in icons and figures whose words are their tooltips (D544), the client build and, once the host opened it, the data pack's format, its extractor in the tooltip, the bots playing,
  the problems' errors and warnings (read at every refresh, `BottomPanelViewModel.Refresh`), whether everything is saved, and once an
  update is downloaded, « Redémarrer pour passer à … » (D173). Each item opens what it names: the settings' About, the journal, the
  settings' Files, the Characters view, the problems' tab; the saving item saves all, the update's restarts into it; last the
  version's blue dot, « D3B … · À propos » in its tooltip. A host that
  failed counts its failure among the problems, and its relay, red, opens them (D543).
- **Empty states that guide** (D543, `StackPanel.EmptyState` in `Themes/Styles.axaml`): an empty view says what fills it, with a
  title, steps and a button: the Characters view how to connect a character (keep D3B open until « Relais prêt », start Dofus, choose
  a character; `OutlinerViewModel.IsGuiding`, `EmptySteps`), the World's « Nouvelle route » and « Nouvelle zone » (`ShowsMakeButtons`),
  the Library's « Nouveau profil » (`AssetsViewModel.NewProfileCommand`), the statistics' « Voir toutes les sessions »
  (`StatisticsViewModel.ShowsAllRuns`), the journal what fills it; a search that finds nothing says so and guides nowhere.
- **Motions** (D320, D347, D545): short and easing out. The side bar, the bottom panel and the Details slide open or closed in
  200 ms on next's curve (`DockSlide`), their content held at its size against its edge and clipped while it slides (D546), a drag following the pointer; the window's corners are rounded on Windows 11 (`WindowCorners`). The studio's buttons fade their surface, edge and text, a tool gives
  under the press; menus and tooltips fade in; gauges (`ShareBar`) ease to their share; chevrons turn; what unfolds or is
  chosen fades in (`FadeIn`). A surface lit on hover rests on `ClearColor`, the hover's grey with no alpha, never on
  `Transparent`, white with no alpha, which a brush transition would flash through.
- **One scale** (D159, D163, D335), held by `Themes/Styles.axaml` and the views: spacings 4, 8, 12, 16, 24 and 32; the
  studio's text 12.5, its small text 11, the pages' fonts 12, 14, 16, 22 and 28 (`Caption`, text, `Title`, `PageTitle`,
  `Figure`); the studio's controls 24 to 30 high (`StudioButton` and its classes: `Tool`, `TabFace`, `TitleSearch`,
  `Status`), the pages' 32 and 36; radii 4 for rows and chips, 6 for fields, buttons and parts, 8 for menus and cards (D547), the
  islands 6 (D530); icons 12, 14, 16 and 20; colours by the palette's keys only, the glass over a map `GlassColor`, a field's hover opaque `FieldHoverColor` (D547, D548); a
  section's title `TextBlock.SectionTitle`, a group's `TextBlock.GroupTitle`, a link `Button.Link`, shared (D548); a value's field
  `TextBox.Field`, a search `TextBox.Search`, a kind's square `Border.Kind` (`Large` in a card), a badge `Border.Badge` (`Good`,
  `Bad`, `Warn`), a toolbar's button `Tool` or `Tool Small` with `On` for a toggle that is on (D549); over a map, the glass
  `Border.Glass` and its pills `Border.Pill`, `Button.Pill`, a tile of figures `Border.Tile`; the drawing code's colours in
  `StudioColors`, equal to the palette's keys (D560). Keycaps (`Border.Key`)
  say a shortcut, and a tooltip's shortcut is a `KeyTip`. A module's page is an `AppPage` (`D3B.App.Controls`): its title
  or a header of its own, its actions on the right, the same margins; docked, its title is the tab's and its margins
  narrower. A setting's help is a tooltip on a mark beside its name.
- **Dialogs and toasts** (D159, D162): `Dialogs` holds the dialog shown, a `QuestionViewModel` or a dialog's own view model
  (choosing resources, a new profile), which the window shows through ShadUI's dialog host, closed by its buttons and
  Escape. The window keeps one table of `DialogKind`s (the view, the view model and the width of each), which registers the views and shows
  each dialog; `Dialogs.Show` takes an `IDialogViewModel`, and a test fails for a dialog view model with no row, which v0.9.0's Report a bug
  lacked. `Toasts` says what was done and what a bot met, which the window shows through ShadUI's toasts. The view models
  only open, close and say, tested without a window.
- **The characters** (D323, D344, D397, `CharactersViewModel` in `D3B.App.ViewModels.Characters`): the model behind the
  Outliner's character rows, the run block and the menus: the bots (`BotViewModel`: the ring of its state `PlayState`, its
  level, where it is, what it does and its progress, life and pods) and the characters offline (`CharacterLineViewModel`), only
  those played through D3B once (`KnownCharacter.LastPlayed`, D544); the view's header plays, pauses and stops every one connected
  (`RunBlockViewModel.PlayAll`, `PauseAll`, `StopAll`, also commands of the palette). The
  cards of D323 are gone, the Outliner's rows say it shorter (D397). A click chooses the character for the run block and the
  Details, a double click or Enter opens its tab, the right click chooses it and opens its menu, made as it opens: open, play,
  pause, stop, a profile, the start on connection, forgetting its account after a question (`CharacterAccounts`). The profiles'
  menus list the project's, the given ones, then each activity with its defaults for the session alone (`ProfileChoices`). What a
  bot meets while the app looks is a toast with a way to its journal or tab (D162).
- **The Details panel** (D324, D345, D397, `PropertiesViewModel` in `D3B.App.ViewModels.Properties`, `PropertiesView`; it was
  the inspector): what is selected, under its search, which filters the rows; sections under a rule, faint labels whose column
  its edge resizes. A character (`CharacterPropertiesViewModel`): its head, name, breed and level, play, pause and stop as its
  state allows through the run block (D544), and a way to its tab; State,
  where it stands, its life and pods; Game, its profile as a field whose menu opens it or gives another (`Button.Pick`, shared with
  a character's tab), the start on connection with an arrow resetting it; Variables, once a behavior declared one, the character's own, each
  with a dot of its type and its editor (`VariableRowViewModel`), which sets what its behaviors read; Account, the account, its
  subscription and forgetting it. An asset (`AssetPropertiesViewModel`), selected in the world, the Library or the
  search: its name, kind, file and format, what it uses and what uses it, characters included; for a route its course, what it
  does with a map no path reaches, its steps with their count and gaps, and the actions of the step chosen, a clip's values
  and the actions several steps share (the Sequencer's, D413); for a zone its contents (`AssetPropertiesViewModel.Zone`: its size and sub-areas, each taken
  out by its ×).
- **A character's tab** (D325, D346, D514, D531, `CharacterTabViewModel`, `CharacterView`), `next`'s layout: a column on the left
  of 320 pixels, its top the character's portrait, name and level,
  its profile in a field whose menu opens it or gives another (`ProfileMenu`, shared with the Details; `CharacterTabViewModel.Character`
  is a `CharacterPropertiesViewModel` of its own), its start on connection, and play, pause and stop as its state allows, which drive
  the run block (`Run`), so that F5 follows; the map, on the right, live
  (`MapViewModel`, drawn for that character alone): its coordinates and place, the cell under the pointer and what stands
  there, its layers in a menu, its tour's mini-map, a map the search found in preview; and a column: what it does now,
  tinted by its state, with its progress, the time spent and when it should end, its failure and warnings; its behavior's
  profile and rail, the layer Always listing the thresholds the activity watches (`BotActivity.Watches`) with their
  gauges, then the behavior's states, the one playing lit (`BotActivity.Outline`); its session, a tile per resource with
  its rate an hour, the experience and kamas its fights gave and their rate an hour once it fought, the profession raised,
  its fights, won and lost, deaths and deposits (D505); its latest decisions, from its journal, and a way
  to its whole trace in the bottom panel (D353).
- **The assets' panel**, the Library (D326, D351, D358, D515, `AssetsViewModel` in `D3B.App.ViewModels.Assets`, `AssetsView`): by
  default the project by kind, a heading a kind in a player's order (Profiles, Routes, Zones, Behaviors…), then the files that do
  not read, then the given ones (`AssetTreeBuilder.AddKinds`, `AssetRowKind.Heading`, each heading's fold kept by its `Group`);
  a button of its header shows the folders instead, remembered in `app.json` (`AppPreferences.LibraryByFolder`), and making a
  folder shows them. In the folders' view, as an IDE's
  explorer, several rows chosen, the keyboard, drag and drop, cut and paste, IntelliJ's menus, the kinds shown, the open
  tab located, the folds kept in `app.json`; Add and a search over the project's tree, its folders first, then their assets and the files that do not read, then those given with
  D3B, read only; each kind its icon on its colour (`AssetKinds`), how many use it, a dot while its tab has
  changes not saved. A click chooses an asset for the inspector or folds a folder, a double click or Enter opens a
  profile in its tab; the right click opens, finds what uses it, renames in place (F2), duplicates (Ctrl D), moves,
  exports, shows its file and deletes, a given asset copied into the project instead. Add makes a profile, a folder named
  in place, or imports a file; the kinds of later sessions show disabled with their session.
  The view model keeps what is chosen, folded and cut; the rows are made by `AssetTreeBuilder` from that state
  (`AssetTreeState`) and the project, the writes and their toasts are `AssetWriter`'s, and `AssetPaths` holds the
  folders' arithmetic (D399).
- **A profile's tab** (D330, D352, `ProfileViewModel`, `ProfileView`): one tab per profile, several open, closed by its ×,
  which asks first when it holds changes, kept open once saved (`ProfilesViewModel.Open`, `EditorTab.Closing`). Its header:
  the name edited in place, the behavior it is a variant of, how many values it changes and "Tout remettre", the menu and
  save. Its form, the activity's settings (`SettingsEditor` in `D3B.App.ViewModels.Settings`), checked as they change, as an
  asset editor (D415, D418): four categories (What, Where, Bank, Care and fights: the modules' `Section` titles, one per
  category, `SettingSectionViewModel`), each with the settings in view and a fold, "Advanced", for those the module marked
  rare (`SettingBuilder.Advanced()`, `SettingDefinition.IsAdvanced`); the fold says "Advanced · N changed" with an amber dot
  when N rare settings that show differ from the behavior's, opens by itself while one has a problem, and stays as the hand
  left it when the editor is made again (`ProfileViewModel.Load`); a label and its control on a grid, labels above below 560
  pixels; a value that differs from the behavior's (`SettingsEditor.Defaults`) bold, a bar in the margin and an amber arrow giving it
  back. Beside it, a column of 40% of the tab, 300 to 460 pixels (a band above the form below 640 pixels: `ProfileView`), the world's
  map (`ProfileMapViewModel`, a `WorldMapView` over `RouteServices` given by `ProfilesViewModel.WorldServices`): the project's zones
  tinted as the world's backdrop, the place the settings name outlined as the scene's squares, in the world the place lies in. Its
  click (`WorldMapView.Clicked`, a press let go within four pixels) writes through the editor's own fields: the zone under the pointer
  for the place Zone (`ZoneFieldViewModel.Choose`), the sub-area of the map clicked for Sub-areas (`SubAreasFieldViewModel.ToggleSubArea`);
  "Edit in the world" selects the zone in the world's Zone tool (`MainViewModel.EditZoneInWorld`); nothing is painted there. Under it, the
  preview: the zone's mini-map (`ZoneMapCanvas`), its legend and figures, the activity's word when it
  draws no zone (`SettingsPreview.Message`), and who plays it with what the settings lead to for each
  (`PlayerNoteViewModel`, D165 to D167). A new profile is named in a dialog with its activity (`NewProfileViewModel`);
  a given one shows read only and is copied into the project. Resources are rows in their order with their icons, chosen
  several at once in a dialog (`GamePickerViewModel`, D236, D246); professions are tiles, sub-areas tokens with the
  suggested ones below (D245), shares sliders, short choices segments; items with an amount each, a fight for items' goals,
  rows of the item and its amount added from a search box, one no monster drops or drops only under a condition D3B cannot
  check marked (`ItemAmountsFieldViewModel`, D623, D625). The pack's icons are drawn as bitmaps once per
  pack (`GameIcons`).
- **The bottom panel** (D327, D353, `BottomPanelViewModel` in `D3B.App.ViewModels.Bottom`, `BottomPanelView`): its tabs,
  each with a toolbar; only the one shown reads the host, while the panel is open. The journal (`LogsViewModel`, D111 to
  D114): every source by time or one bot's, by level and text, followed, copied, and saved from the disk's journals (D504), each line with its source's head;
  `JournalLines` says each entry in the app's language. The trace (`TraceViewModel`, D350): the chosen character's runs,
  newest first, each decision with its state, its words and how it ended. The problems (`ProblemsViewModel`): the
  project's files that do not read, the characters without a profile, the host's failure and problems, each with its
  fix. The protocol (`InspectorViewModel`, D115): a bot's frames live or a capture replayed, by direction and name, those
  not read marked, frozen on demand, a frame unfolded in place. The statistics (`StatisticsViewModel`, D146) are a tab of the editor since D516, the toolbars' styles they share with the
  panel in `Themes/Panels.axaml`: what the
  kept runs brought, by character and period, the resources with their rates, the fights won and lost, the deaths and the
  experience and kamas they gave by hour of the runs that fought (D505), and the runs.
- **The settings** (D329, D354, `SettingsViewModel`, `D3B.App.ViewModels.AppSettings`, `SettingsView`): a tab of the
  editor, the activity bar's gear, Ctrl , or a setting found. Sections on the left under a search, in a player's order since D516 (General, Bots, Files, Advanced, About): Bots, the client's display
  time and every delay, the bots' at once (`Bots.Delays`), the relay's from the next start, the host's raised ones once
  it runs, the banking (D405) and the AI's conduct in fights, spectators and readiness, from each bot's next fight
  (`Bots.Conduct`, D596); Advanced (Network before D516), the captures from the next start and their folder, and the advanced tools (D513); General
  (Appearance before D516), the language and the layout given back; Files, the project, the database, the game's folder, chosen from the next start or the launcher's (D502), the client's data and `app.json`, copied or opened; About, the version, the
  client build, the update (D173) and the licences. A value changed shows a bar and an arrow giving its default back.
- **The modules' pages** (D333): in the editor's tabs, opened from the View menu or the search. A module's page
  (`ModulePageViewModel`) is made the first time its tab shows and kept, refreshed every 250 ms while it shows through its
  context (`AppPageContext`, in `D3B.App.Pages`); one that throws, or is no control, shows what it threw instead
  (`PageFailureViewModel`), logged, and the bots and the other pages go on. What a page's own code throws on the UI's
  thread, which nothing caught, is told by the page's assembly in its stack and fails that page alone; the app's own faults
  still end it. A page looks like the app's through the theme, Inter and ShadUI's styles it inherits, and the app's
  classes it may use: `PageHeader`, `PageTitle`, `Plate`, `PlateFooter`, `Card` and the typography's.
- **The map** (D120 to D122, D346, `D3B.App.ViewModels.Maps`), in a character's tab: `MapCanvas`, in `D3B.App.Controls`,
  draws a scene flat in the theme's palette (`MapPalette`), a map's fixed geometries built once, in layers toggled in a
  menu: the cells, the character and its path, the elements by what the server says of them, the NPCs, the exits from the
  world graph (`MapExits`), the other bots, the zones and stairs, and the fight; it says the cell under the pointer, which
  the tab describes in the app's language (`MapNames`). The haven bag's and a fight's maps are drawn as the others; in a
  fight, the Fight layer tints the teams' placement cells red and blue during the placement, the server's (D180), then
  draws the character on its fighter's cell and its allies and enemies as squares, each described under the pointer with
  its life, AP and MP, a monster by its name (D184); a resource by its icon, faded once harvested (D141). A running
  activity's report rings the elements it wants and the one it goes for and marks the exit it heads to, and its tour's
  mini-map, gone through, probable, to see, without a resource, growing back and isolated (D131, D138, D145, D149).
  The map zooms (D553): the wheel around the pointer, from its fit to four times it, a drag pans it once zoomed, never
  past its edges; `MapZoom` holds the arithmetic and the canvas binds its scale both ways to `MapViewModel.Zoom`, which the
  world viewport's bar at the map's bottom right says in % of the fit and steps (−, +, the fit). The zoomed shapes are built
  for the scale, so that the lines keep their width, and a pan draws them moved; the zoom stays from one map to the next.
- **Published** (D171): pushing a tag `v<version>` has `.github/workflows/release.yml` publish the app self-contained for
  win-x64, put the pack, schema and mapping of the build `ClientVersion` names in `data/<version>/` beside it with
  `scripts/embed.cs` (D172), and pack it with Velopack into the release `v<version>`: an installer, a portable zip, full and
  delta packages. Installed per user into `%LOCALAPPDATA%\D3B.App`, apart from `%LOCALAPPDATA%\D3B`, which uninstalling
  keeps. `LICENSE` and `THIRD-PARTY-NOTICES.md` ship beside it.
- **Updates** (D173, `D3B.App.Updates`): `Program` lets Velopack run first, as an install, an update or an uninstall asks;
  `AppUpdates` checks the repository's releases as the app starts (`VelopackUpdateClient`, or the folder `Updates:Source`
  names), downloads a newer version at once, and installs it when the user restarts from the window's banner, asked first
  while bots play, or once the window is gone and the host stopped. `UpdatesViewModel` says it in the banner and in the
  settings' About section, with the app's version and the client build it ships (`AppRelease`); when the host lacks the installed
  build's files (D172), the installed app says so instead of the host's message, with the update and a button installing
  it. Run from its code, the app does not check.
- **View models** (`D3B.App.ViewModels`) read the bots' snapshots every 250 ms, on the UI's thread (D9), the page shown
  alone: the bots' loops never wait for the app. Views are thin, and bind compiled.
- **Translation**: `Localizer`, in `D3B.App.Localization`, reads `Strings.resx` in English, `Strings.fr.resx` in French
  and `Strings.es.resx` in Spanish (D554); the language starts as the one the app was left in, else the system's when the
  app has it, else English, and changes live, the views binding through `{l:Tr Key}`.
- **Preferences** (`AppPreferences`): the language, the studio's layout (`StudioLayoutState`) and its tabs (`StudioTabsState`, D542), remembered in
  `%LOCALAPPDATA%\D3B\app.json`, read before the window shows (D101, D162); and the host's settings the settings' tab changed, by their configuration's keys and values,
  such as `Delays:Display` or `Network:Captures:Game`, one given back its default forgotten (D151). It also
  remembers that the notice of the recorded sessions was read (`CapturesNoticeSeen`, D409): the home page shows
  `CapturesNoticeViewModel` until then, and the Advanced settings say the same always (Network before D516). The app reads the
  file before the host, which starts with them (`HostRunner`, `BotHost.CreateBuilder(args, settings)`), its own
  configuration and command line winning over them.

## Storage

Built in session 5c (D99, D100), in `D3B.Storage`, which the app and `D3B.Host` add to the host's composition; the maps'
graphics in session 6b (D138); the resources' growing back and the runs in session 6c (D145, D146); the fights' placement
cells in session 9f3 (D275); the NPCs and their dialogs in session 7d3b (D383).

- **The database**: SQLite through EF Core, in `%LOCALAPPDATA%\D3B\d3b.db` or `Storage:Path`, its migrations applied
  before the host starts (`StoragePreparation`, an `IHostPreparation`); one that does not open stops the host, which says
  why. Migrations are written by `dotnet-ef`, a local tool, through a design-time context.
- **Accounts and characters** (`AccountBook`): recorded as the relay sees them (`AccountRecorder`, an observer of the game
  connections), the server's list and the character the client chooses, queued off the relay's loop; forgotten on
  demand, each with its breed and sex from the list, which the studio draws its class's head from (`ListedCharacter`,
  migration `CharacterLooks`, D342). Each character may play a profile asset, by its id (`KnownCharacter.Profile`), and
  start it on connection; a
  profile deleted leaves its characters without one (`LeaveProfileAsync`). Migration `Strategies` dropped D213's switch
  and gave each character a strategy (D235, D240); migration `NoStrategy` deleted the strategies' profiles and presets and
  dropped the column, in SQLite's own `ALTER TABLE`, inside its transaction (D244).
- **Profiles** left the database at 7b for the project's files (D296, D314): migration `Studio` dropped the profiles, the
  presets stored and the runs' history, kept the rest, and left no character starting on connection; the database is
  copied once before it, `d3b.before-studio.db` beside it (D312). `StartOnConnection` starts a character's profile asset
  through the behaviors' `ProfileStarter` when its bot is made, if it asks, and says in the journal why one did not.
- **The characters' variables** (`VariableRecorder`, D316): `CharacterVariables` by character and name, as JSON, read back
  before the host starts and written as the behaviors set them, queued, as the graphics are; no key to the characters, a
  rule may set one before the relay's record of its character is written; forgetting an account forgets them.
- **The maps' graphics** (`GraphicRecorder`, D138): what the bots learn of each graphic, its skills as JSON, read into
  `GraphicSkills` once the database opens and written as the bots learn, queued off the relays' loops, whatever the
  client's build.
- **The resources' growing back** (`RegrowthRecorder`, D145): `Regrowths` by skill, the longest seen whole, how many, the
  least bound from above and the bound from below (migration `RegrowthFloorAndSightings`, D583), read back before the host
  starts and written as the bots learn, as the graphics are.
- **What each map holds** (`SightingRecorder`, D584): `HarvestSightings` by map, its elements that gather a resource as JSON
  (element, skill, resource), none for a map that holds none, written when they change, not at each harvest, and read back
  before the host starts as offering their skills (table `Sightings`, migration `RegrowthFloorAndSightings`).
- **The banks last read** (`BankRecorder`, D623): `BankLedger` by account, how many of each item its bank held as JSON and when a
  bot read it, written at each read and read back before the host starts (table `Banks`, migration `Banks`), so that a fight for
  items counts its goals in the bank from its start.
- **The fights' placement cells** (`PlacementRecorder`, D275): `FightPlacements`, taught by `FightPlacementLearner` from
  every fight any bot begins, one row a map left, map fought on and set of cells: the map left, its area, sub-area and
  coordinates, the map fought on, the challengers' cells (red) and the defenders' (blue), how many fights began so and
  when the first and last did, read back before the host starts and written as the bots see fights begin, as the
  graphics are.
- **The NPCs and their dialogs** (`NpcRecorder`, D383): `MapNpcs` (by map and NPC: actor id, cell and direction of the last
  visit, how often seen, first and last time), `NpcQuestions` (by map, NPC, question and set of replies: how often asked and
  how often it opened a dialog) and `NpcOutcomes` (by map, NPC, question and reply: what followed, another question, the
  end, a new map or an exchange, counted), taught by `NpcLearner` from every game connection and read back into
  `KnownNpcs` before the host starts, written as the bots see them, as the graphics are. Ids only: the server sends no name
  nor text. Migration `Npcs`.
- **Runs** (`RunRecorder`, `RunBook`, D146): each activity's run, its character, profile, times and outcome, the items it
  brought, the experience its character gained in its professions, its banks and the fights that cut it, and the fights its
  character won and lost, its deaths and the experience and kamas they gave (D505, migration `FightFigures`); the recorder looks at the bots every 5 s and
  writes a run as it begins, banks, once a minute while its figures change, and once over. The book reads them back after
  each write, for the app's statistics.
- **In memory**: the books are read once the database opens, then again after each write; the app reads them every
  refresh, and their version tells it they changed.
- **No secret** is kept: no Data Protection yet (D100).

## Mods

Lua scripts went (D116, D119). Mods come in blueprint style at step 7 (D117), within a studio that the whole app becomes,
designed in session 7a with no code (D293 to D311); Q13 is settled. Built in session 7b (D312 to D318), in `D3B.Bot`, then
moved to `D3B.Studio` (D393), with no new interface:

- **The project** (`D3B.Studio.Assets`, D314): `AssetLibrary` reads the folder of `Studio:Path`, `%LOCALAPPDATA%\D3B\studio`
  by default, before the host starts (`AssetPreparation`), each file `<name>.<kind>.json` an asset (`AssetFiles`): its id,
  kind, format 1 and client build, its name the file's; behaviors and profiles hold what they are made of, the other kinds
  their files as they are (`PlannedAsset`). A file that does not read, or takes another's id, is left out and said
  (`Problems`). Writes go to the disk, then memory, one at a time, a version counted; "used by" is exact (`UsedBy`). Its
  folders, the empty ones included, are listed and made; an asset is saved in a folder, moved with its file, imported
  under a new id when its own is taken, and exported (D351). The
  given assets (`GivenAssets`), made from the modules: a behavior per activity, `d3b.<id>`, playing it whole, its settings
  its public settings; a profile per preset, holding what it changes; read only.
- **A behavior** (`BehaviorAsset`, `D3B.Studio.Behaviors`): public settings, variables, the layer Always, rules on events and the
  stack of states; a state's conditions are sentences joined by and, or and not, a leaf's actions an `ActionGraph` of
  nodes and wires of execution and typed data, its layout kept apart (D313).
- **Nodes** (D316): `AddNode<TNode, TValues>` registers a `ConditionNode`, `EventNode`, `ActionNode` or `InstantAction`, its
  values described as an activity's settings and its sentence checked; `NodeCatalog` holds D3B's own, the branch and the
  variables' set and read, the modules' (`CoreNodes`: conditions and events the state reads, wait, note, pause, stop),
  and a node per activity.
- **The run time** (D315): `ProfileStarter` compiles a profile's behavior with its values (`BehaviorCompiler`, problems said
  where they are) and starts `BehaviorActivity`, the one activity that runs any behavior: each step the leaf chosen, then
  its actions gone through from the first, goals passed, what the state says nothing of played once per visit
  (`StateVisit`), an activity's node delegating to today's activity, which plays nothing at the step it starts, so that the
  run looks at its pods first (D458), and which the behavior speaks for in every member of `BotActivity`, its restart
  included, a test checking each by reflection (D567); a leaf played to its end and chosen again is done
  unless it repeats (`BehaviorState.Repeat`: a number of times, for ever or until a condition, D421); no state holding, the run waits. On the bot's loop (`BotActivity.Watch`) rules play on events and an
  urgent state cuts the step. Variables of the run, the character's (`CharacterVariables`, kept by `D3B.Storage`) and the
  bots' (`SharedVariables`). The journal says each state entered and each note; the trace, each decision (D350).
- **The app** (D317, D352): a profile of a behavior playing one activity whole is edited as its settings (`ProfileForms`),
  in a tab of its own, saved as what differs from the behavior, each value that differs marked; a given profile read only,
  copied; the characters' cards and the inspector name profile assets.

The target:

- **The studio** (D295, D310), designed in session 7c (D319 to D332), its mockup `docs/mockups/studio-7c.html`: one window,
  Unreal's look made modern, dark only (D320), clean and never a catch-all. One title row: the menus, the search (Ctrl K,
  D328), the chosen character's run block with only the buttons its state allows, the settings (D322). All docked, every
  edge resized on its own (D321): on the left, the characters as cards (D323) over the project's assets (D326); in the
  centre, the editor's tabs, a character's map and what it does (D325), a profile's editor (D330), the settings (D329),
  over the bottom panel's journal, trace, problems, protocol and statistics (D327); on the right, the inspector of the
  character or asset chosen (D324). Coded in 7c2 to 7c4; the pages of D101 and D162 go, nothing they do lost.
- **The project** (D296): a folder, `%LOCALAPPDATA%\D3B\studio` by default, one JSON file per asset, referenced by a
  stable id: routes, zones, lists, behaviors, profiles, plannings and fight preferences; behaviors given with the app, read
  only. The database keeps what is learned, the accounts and the characters.
- **A behavior** (D297, D307): a stack of states by priority, each with its conditions of entry, under a layer Always that
  keeps the character safe; in the chosen state, short actions on a canvas, with branches, variables and waits. One
  activity runs any behavior: each step, the first state true is chosen from the state, and one step of its actions played;
  an action is a goal the state says reached or not, so nothing of a position is kept (D87). Harvesting and hunting are
  whole nodes over today's activities, opened to show them in small nodes.
- **Nodes** (D298) are declared in C# by the modules, as sentences of typed values; conditions read the state, events come
  from the game, variables live for a run, a character or the bots together.
- **Routes and zones** (D299, D308): built on the world's map drawn from the client's own images, clicked, painted,
  recorded while playing or typed; the maps clicked are anchors, those between found by the world's path.
  Made in 7d2 (D372 to D374), then 7d3 (D375 to D379) and the zones in 7d4 (D394), without the recording, which is 7d4b:
  - `RouteAsset` (`D3B.Studio.Assets`, file `<name>.route.json`): anchors, each a map's id and whether it was pinned, the course
    (`RouteMode`: loop, one way, there and back) and what to do with a map no path reaches (`RouteUnreachable`); what a file holds
    beyond is kept (`Details`). An anchor holds its actions (`RouteAnchor.Actions`, D378): nodes of the catalog, each with the
    values that differ from its defaults, in its file under `actions`; two anchors are equal by what they hold.
  - `RouteClips` and `RouteClip` (`D3B.Studio.Routes`, D413): a route's steps read as clips for the Sequencer, never stored. A clip is
    the longest run of consecutive steps that hold an equal action (`RouteAnchor.SameCall`), so that the file is as D378 made it; two
    equal actions on a step are two clips (a `Layer`), clips of one kind that overlap stand in `Lane`s. `Derive` reads, and `Draw`,
    `Reshape` (stretching and moving), `Remove`, `Revalue`, `RevalueOn` and `CommonCalls` edit by the least: an action added goes last,
    the order of the others, the pins, the maps and `Details` are kept, a step the edit does not reach is the same object.
  - `RouteActions` (`D3B.Studio.Routes`): the actions a route plays on a map, nodes `route.harvest`, `route.fight`, `route.door`,
    `route.exit`, `route.zaap`, `route.bag` and `route.npc`, and the behaviors' `wait`, with their values (`RouteExitValues`,
    `RouteDoorValues`, `RouteHarvestValues`, `RouteFightValues`, `RouteNpcValues`) and sentences; each plays (D384): `ForceExit`,
    `TakeDoor` and `EnterBag` through `ForcedMoves` (`D3B.Bot.Movement`, which sends what `MapChange` sends and shares its
    helpers), `HarvestHere` and `FightHere` through `MapHarvest` and `MapFight` (the activity's own choice of the next element is
    `MapHarvest.Candidates`), `TalkToNpc` through `NpcTalk` (`D3B.Bot.Npcs`), and the zaap in `GameRouteStage`, which is given the
    route's next step (`RouteRunner`, `RouteCursor.NextAnchor`). An action that cannot be played throws `RouteActionException`: the
    stage says why in the journal and the route fails. `RouteActionCalls` turns a call into the node's values and back.
    `SettingKind.Cell` is a cell of the map, picked on `CellPicker` in a dialog (D121, D378); `SettingKind.Npc` and
    `SettingKind.NpcReply` are an NPC and the replies given to it, picked among what `KnownNpcs` holds for the step's map in
    `NpcPickerViewModel` and `RepliesPickerViewModel`, never typed and shown by their texts (D298, D384, D385); the three fields are `IPickingField`s, whose token
    in a sentence opens its dialog.
  - **The run** (D379): `RouteCursor` (the course: loop, one way, there and back, and where the run is), `RouteRuns` (a cursor
    per character, route and run), `RouteRunner` (to each anchor by the character's own path, the actions played, a map out of
    reach passed or failing) over `IRouteStage`, which `GameRouteStage` makes real; the node `route.follow` (`FollowRoute`) plays
    it in a behavior's step. Tried on the test game, not yet on a client (D384). **Told to the app** (D419): `RouteCursor` says it has arrived
    (`Arrive`, `Depart` at each journey, `Advance` clears it) and hands its place in one reading under a lock (`RouteCursorSnapshot`);
    `FollowRoute` registers the run in `RouteRuns` (`Begin`, and `End` in a `finally`) while the route plays, and `RouteRuns.Position` and
    `Positions` give a `RouteRunPosition` per character (route, step, on its way or arrived, actions played, lap, going back) which the app
    reads every 250 ms; the runner tells its stage each step reached (`IRouteStage.Reached`, a journal line in the first lap only). A
    behavior that is a plain chain of two steps or more reports its step through `ActivityReport.Progress` (`StateVisit.Place`).
  - **A list of steps** (D386), in `D3B.Studio.Behaviors`: `BehaviorSequences` reads a behavior as a list when it is one state of actions
    chained by their way on, and writes a list into one (`BehaviorSequence`: the steps as `NodeCall`s and whether it repeats); the
    behavior's file is the same the canvas of 7e opens. `BehaviorSequences.Offered` are the nodes a step may be: `route.follow`,
    `route.harvest`, `route.fight`, `route.bag`, `wait`, `note`, `pause`, `stop`. `SettingKind.ItemType`, a type of items the pack names and that holds an item, picked as items are (D552, `GamesFieldViewModel`). `SettingKind.Zone`, a zone's id picked as a route's is (D415, `ZoneFieldViewModel`, which says in words what the zone does and how many maps it holds, and blocks the profile when the zone holds none or is gone). `SettingKind.Character`, a character of the accounts page picked in the same dialog among those `AccountBook` holds (D437, `CharacterFieldViewModel`, which blocks the profile when D3B no longer knows the character). `SettingKind.Route`, a route's id picked in
    `RoutePickerViewModel` through `RouteFieldViewModel` (an `IPickingField`), is the value of `route.follow`; `BehaviorAsset.Uses`
    lists the routes a behavior follows. `SequencesViewModel` holds the editors open, `SequenceEditorViewModel` and `SequenceView` are a
    list's tab, its steps `RouteActionViewModel`s drawn by `ActionCardView`; the new-profile dialog (`NewProfileViewModel`) and the
    profile's tab (`ProfileViewModel.IsBehaviorProfile`) play a list as they play an activity.
  - **Repeats and sequences as steps** (D421): `StepRepeat` (`RepeatKind`: once, a number of times from 2 to 999, for ever, until a
    condition; `NodeCall.Repeat` for a list's step, `GraphNode.Repeat` and `BehaviorState.Repeat` in the file, `"repeats": true` still
    for ever) is how a step or the list is played. The compiler makes an "until" a `CompiledCondition` of the step (`CompiledStep.Action.Until`)
    or the state; `StateVisit` counts the passes of each step and of the leaf and reads the condition before each pass (`CanPlayAgain`,
    the first pass too); a pass of a step that repeats ends the step. A step tells its node the pass (`ActionContext.Pass`): `FollowRoute`
    asks `RouteRuns.Of(..., pass)` for a cursor of one lap when the route is a loop, `RouteCursor` taking the lap it is. `sequence.play`
    (`PlaySequence`, `SettingKind.Sequence`, `SequenceFieldViewModel`) compiles a list of the project and walks it with a `StateVisit` kept
    in `SequenceRuns` (one for a character and a list, outliving a cut, forgotten once played to its end); `SequenceRuns.TryBegin` refuses a
    list that plays itself, `BehaviorSequences.Reaches` keeps the editor from offering one, and `BehaviorAsset.Uses` lists the lists played.
    `StepRepeatViewModel` and `StepRepeatView` are the token under each step and under the list; the condition of an "until" is a
    `RouteActionViewModel` drawn by `ActionSentenceView`, the sentence of `ActionCardView` taken out; `BehaviorSequences.OfferedConditions`
    are the conditions offered.
  - **Zones** (D394): `ZoneAsset` (`D3B.Studio.Assets`, file `<name>.zone.json`) holds sub-area ids, map ids and left-out map ids,
    ascending, and what else the file holds (`Details`); `ZoneMaps.Resolve` and `Holds` give the maps it holds (its sub-areas' and
    the maps named, less those left out); a harvest or a hunt reads them as its place (D415, `ProjectZones`). `ZonesViewModel` and `ZoneEditorViewModel` (`D3B.App.ViewModels.Zones`) hold the editors
    open, selected in the world's viewport (D397; tabs of their own until then) on the routes' `WorldMapView`, which draws a scene's `Squares` (`WorldMapZoneLayer`) and offers the tools
    `Trace` (paint), `Erase` and `Region` (a whole sub-area) beside `Select`; what the editors read from the host is the routes'
    `RouteServices`.
  - **Undo, dragging and the keys of the editors** (D394), in `D3B.App`: `UndoHistory<T>` (`ViewModels/Studio`) holds the states of
    the list of steps, the profile and the zone editors, `IUndoable` being what Edit's Undo and Redo follow; changes with the same
    run (a field typed in, `SettingsEditor.TypingRun`; a gesture on the map) are one. `ReorderDrag` (`Controls`), attached to an
    `ItemsControl` with `ReorderRequest` commands, drags rows, moves a focused row with Alt and the up and down arrows and removes it
    with Delete; the route's steps and actions and a list's steps use it.
  - `RoutePlanner` (`D3B.Studio.Routes`): the legs between anchors by the world's path (`WorldPathfinder`), as a subscribed
    character with every zaap of the game known and one taken where it saves 5 changes (D378), each leg kept by its two
    maps; `RouteLeg` lists the maps crossed and the zaaps taken, or says none leads.
  - `WorldMapIndex` (`D3B.Data.WorldMaps`, a singleton of `DataModule` beside `WorldMapTiles`): the maps on each coordinates
    of each world's layer, an inside on the layer of its sub-area's world.
  - `WorldMapView` (`D3B.App.Controls.WorldMaps`): the world's image from its tiles, zoom and pan eased, the route over it as the
    mockup's pills and line (`WorldMapRouteLayer`); `TileStore<T>` its bounded cache and loader, `WorldMapViewport` and
    `WorldMapTiling` its arithmetic.
  - `RouteEditorViewModel` (`D3B.App.ViewModels.Routes`): a route's editor, whose map is the world's viewport (D397; `RouteView`'s
    tab until then); `RoutesViewModel` holds the editors open and what they read (`RouteServices`), made when first asked for; the
    Details panel's section is `AssetPropertiesViewModel.Route`.
- **Profiles** (D300) are a behavior and the values they change; in the app a profile plays an activity's given behavior, its
  settings a form, or a behavior of the project, a list of steps made in the app (D386). **Debugging** (D302): live, step by step, the history of
  each run, a simulation on the pack. **Sharing** (D303): files, behaviors given, a gallery later.
- **The look** (D305, D311, D320): a dark creation tool, ShadUI themed again, IntelliJ's icons checked file by file
  (D331), Inter, a canvas of D3B's own, as beautiful and practical as Unreal's Blueprints.
- **The sessions** (D306, D319): 7b the model and run time, 7c the shell's design, 7c2 to 7c4 its code, 7d routes and
  zones, 7e and 7e2 the canvas, 7f the nodes and plannings, 7g debugging, 7h fight preferences, 7i sharing; profiles,
  presets and runs dropped at 7b (D304).
    Its texts (`RouteTexts`), the scene its map draws (`RouteSceneBuilder`), its step rows (`RouteStepRows`), the forms of a step's actions (`RouteActionForms`), its menu of worlds (`RouteWorldChoices`) and the maps its trace adds (`RouteTrace`) are made apart; the rows of the chosen step's actions with their removing, moving and editing are `RouteActionList`, the path search and its summary `RoutePlanning` and `RouteLegSummary`, what is typed to add an anchor `RouteTypedAnchor`, and the undo and redo `RouteHistory` of `RouteSnapshot`s, a gesture counted as one (D399). The editor keeps the anchors, `Changed()` and the selection, and tells the collaborators back through callbacks.

## Engine

Pure logic with no I/O, in `D3B.Engine`, which references `D3B.Data` for the cells and the world. Built in session 4a
(D68), 4b (D71, D73), 4c (D75, D76), 4d (D79), 4e (D83) and 4f (D86):

- `MapGeometry`, in `D3B.Engine.Maps`: 14 columns of 40 staggered rows, the eight directions between neighbours, the
  coordinates the server names a cell by (`MapPoint`), measured on the captures, the distance between two cells, the
  sum of their coordinates' differences, by which the server measures a skill's range, and whether a cell of an edge
  leaves the map in a direction, which the paths and the app's map share (D121).
- `ElementCells`: the cells a character uses an element from, as the client chooses them, the walkable neighbours of the
  element's cell in the character's zone; the zone's walkable cells nearest it only when the element has no walkable neighbour in any zone
  (water); none when its neighbours are all in another zone (D424), which `MapHarvest.Candidates` skips for the visit and `ElementUse`
  answers `NoPath`; `NeighbourZones` lists the zones of an element's walkable neighbours (D425). On a map with stairs only the
  neighbours within 40 of the element's floor count, when it has some: the server refuses a use from above a cliff (D495).
- `MapEntries`: the cells of a map's edges, side by side, from which a character walks to some cells, and the cell of the
  neighbouring map a scroll leaves from to come onto a cell of an edge, the one straight across (D495).
- `CellPathfinder`: A* over the cells a character may walk on, a step across passing beside at least one walkable cell,
  steps weighed by the time the character takes, to one cell or the nearest of several; on a map with stairs, cells of
  moveZone 1, a step changes floor by 10 at most but along a stair (D86). `CellPath` gives the turning points a request
  names. Nothing is kept between calls.
- `Criterion`, in `D3B.Engine.Criteria`: a criterion of the client's, read once into a tree and answered on three values
  from `CriterionFacts`, what the bot knows; a code it does not know is unknown.
- `WorldInsides`, in `D3B.Engine.World`: the maps a map's doors lead into at its coordinates on no world map, such as a
  bank's insides (D79).
- `WorldPathfinder`, in `D3B.Engine.World`: Dijkstra's over the world graph's vertices, a zone of a map each, through
  scrolls, scrolls with an action, map actions and every interactive transition, doors, stairs, portals and "go to"s,
  whose criteria are met (`WorldPathRules`, D248), each change costing the same, to the nearest of several maps or vertices, the graph having
  no edge between two zones of a map, so that another zone of the start's own map is a path out and back (D425); sub-areas
  closed to accounts without a subscription are entered by subscribed ones only. It goes through the ways through an NPC's
  dialog it is given (`NpcWay`), which the client's graph does not hold, Incarnam's portal among them: from any vertex of
  the NPC's map to the only vertex of the map it leads to, one change as a scroll is, a step naming it below a teleport's
  index (`WorldStep.IsNpcWay`), a way refused left out (`WorldPathRules.NoNpcWays`, D253). A subscribed character
  also teleports, from every map the server lets it teleport from and has not refused a teleport from, to the
  zaap of every map it knows one on whose cost it carries (`TeleportCost`), one change like the others (D83). It gives
  the cells each map is left from (`ExitCells`), a door's around its element. Built once per pack and shared; a search
  keeps its state in its own arrays, and takes under 0.7 ms (measured with BenchmarkDotNet, dropped in D400). A vertex of a
  sub-area or a map the rules avoid (`WorldPathRules.AvoidedSubAreas`, `AvoidedMaps`) costs 100,000 more to enter, over any path
  entering none: the search crosses the fewest of them first, then makes the fewest changes, and none becomes unreachable (D599).
- The rules of a fight, in `D3B.Engine.Fights` (9c, D185 to D190), pure, on the pack's catalogs (D182):
  - `Combatant`, a fighter as the rules see it: team, cell, AP, MP, range, lock, dodge, life, summons, breed or monster,
    its grade and properties, summoner, states, and the buffs it holds by the spell that gave each (`HeldBuff`, D227). `CellSet`, a set of a map's cells as 560 bits, which the rules pass around
    without allocating. `FightMap`, a map's cells walkable in a fight and letting sight through, built once per map.
  - `SpellRange`: the cells a level reaches from its caster's, a diamond, a line or diagonals, its most boosted by the
    caster's range. `LineOfSight`: the cells between two cells, a corner touching only, none blocking by its data or a
    fighter, the same both ways.
  - `SpellZones`: the cells each of the 26 shapes covers, centred on the cell cast on and directed from the caster, a fork
    a row past its size (D473); a relative zone, new in 3.8, its pairs of coordinates from the cell cast on, turned by
    quarters from its forced direction towards the cast's, as the client's code does (D608), never kept by `ZoneCells` and
    aimed by `FightTactics` at the cells a fighter's cell less each pair lands on. `TargetMask`: an effect's mask parsed once, answering on three values whether it selects a fighter; `C` names the
    caster wherever it stands, `c` in the zone only (D226); `R` asks a cast through a portal and `r` a cast through none,
    which every cast tells (D468); `K` names the fighter the caster carries, or throws as the throw's own effects land (D474); `CasterAllows` reads the conditions on the caster alone, which an effect on a free cell, such as a summon, asks (D489).
  - `CastRules`, built once per pack: whether a fighter may cast a level on a cell, the refusal named (`CastRefusal`)
    in the order the checks run, from its `CastHistory`, the level as the caster's spell modifiers change it
    (`SpellModifier`, `CastRules.Modified`); the cells it may cast on; the fighters each effect reaches. The level's
    criterion on states is a `Criterion` answering `HS` on `CriterionFacts.States`; a state preventing casts lets through
    the levels asking for it (D191), and one preventing fighting keeps a weapon's blow from striking (D511). `StatesAllow` says whether the states let a fighter cast a level at all, which the
    judge reads (D228). Given the fight's marks, a cast on an open portal is checked from the caster to the portal, then
    on the cell it lands on from its exit, and a level needing a cell with no portal is refused on one (`Passage`, D468).
    A level that throws, cast by a carrier, lands on a free cell, its range raised by the level's own modifiers of its
    spell unless the server gave one (`CastRules.Cast`, `Throws`, D474).
  - `FightMoves`, built once per pack: the four cells a fighter steps to, the share of its MP and AP a tackle leaves it,
    and the cells it walks to with what it keeps there.
  - Benchmarked on a captured fight's map: every cell a level may be cast on in 6.3 µs, a line of sight in 30 ns, an
    effect's reach in 1.5 µs, the cells a walk reaches in 1.2 µs.
- The effects' engine, in `D3B.Engine.Effects` (9d, D195), pure, on the pack's catalogs:
  - `EffectActions`, built once per pack: what each effect id does (`EffectKind`, `EffectAction`), its element and the
    characteristic it changes, from the pack and D3B's table of the client's actions, and who casts the spell an effect
    casts, where (`SpellCaster`, D227); `FightCharacteristic` names the characteristics the formulas read.
  - `EffectFormulas`: the roll, damage dealt and received, the zone's decrease, heals, erosion and a push's damage, each
    step rounded down, as measured; `LifeRange`, a value's least and most. A blow received takes off the fixed resistance
    and a buff's reduction of 105 (`Combatant.ReceivedDamageReduction`, its points raised by a twentieth of the level,
    `EffectFormulas.Reduction`), then the element's resistance in percent plus the resistance to every element
    (`FightCharacteristic.ResistPercent`, 101), then the multipliers and the shares of 1163 (D491).
  - `SpellEffects`, built once per pack: what each effect of a cast does to each fighter it reaches (`ForeseenEffect`),
    the critical effects on a critical hit, nothing drawn. A mask naming the caster reaches it outside the zone.
  - Benchmarked on a captured fight's map: a cast foreseen in 0.69 µs, 0.66 µs into a list it reuses, its zones kept per
    thread (`ZoneCells`), 3.7 µs cold; 40 µs before 9e (D200). An effect for the client only is never foreseen (D203).
- The fight's AI, in `D3B.Engine.Tactics` (9e, D201; 9e2, D205 to D212), pure:
  - `ImaginedFight`, the fighters as the AI imagines them and the buffs its casts gave (`ImaginedBuff`, their rounds),
    and `FightKnowledge`, what it knows of their spells and points.
  - `Imagination`: what a walk and a cast do to an imagined fight, each effect at the middle of its range, a critical
    hit weighed by its chance (`EffectFormulas.CriticalChance`, D207), each lasting buff kept with its rounds (D209); the
    spells its effects cast at once cast in turn on the fight as the effects before left it, states ended, a spell's
    buffs dispelled and a buff past its stacks replacing the oldest, as a Zobal's masks do (D227); a malus of AP or MP
    takes the points below 0, as the server keeps them, so that its end gives back only what it took (D470); a cast giving
    a buff on the damage received that waits for any damage (trigger `D`), a share of 1163 or a reduction of 105, changes
    every blow after it, held by its spell so that a dispel takes it back (D496), a share with no rounds of its own as Saoul's too (D503), and one moving its caster towards or away from the fighter it reaches (1042, 1041) slides the
    caster as that fighter would pull or push it, a caster stopped short taking the push damage of its own level (D491).
  - `FightJudge`: an imagined fight's worth for the side playing, in life: allies' life concave and a quarter as steep above
    60% of its most (`TacticWeights.Comfort`, D407), and what the side's own casts took from its other fighters again
    (`ImaginedFight.StruckBySide`, `TacticWeights.AlliesStruck`, D485), enemies' weighed by how hard they hit; the enemies' threat and the next turn's approach with the spells that land, from a cell walked to, in
    range and in sight (D208), bounded by a kill, each cell nearer an enemy no spell reaches yet counting a little, within
    the spells' range and MP too (D472); the fighters read as the search left them, states that prevent casting
    or damage and invulnerability included, a spell its states forbid dealing nothing (D228), a buff worth what it does
    over the rounds it lasts (D209), a state the fighter held as the search began, or as its turn began (D503), being no gain (D420), and a state set on an enemy adding to the side's blows on the next turn alone, the approach's, the effects that read it possibly taking it off (D494); once the enemies
    replied, the character's next turn searched (`Standing`, `NextTurnStart`, D210), a walk nearer the enemies weighed better
    before the reply winning a tie within a point with ending the turn now after it (`FightTactics`, D487). `Threat` and `NextTurnDamage` give
    the bench what it measures (D206). What it reckons once from where the fight starts and keeps is `JudgeTables` (each
    fighter's damaging spells, the damage of its best turn on every other for every number of AP, which spells land from where
    it walks), the odds are `JudgeOdds`, and the pure turn arithmetic is `JudgeTurns` (D399).
  - `Summons`, in `D3B.Engine.Fights`: the fighter a summon brings, from its monster's grade and its summoner's
    characteristics, as the server makes it (D269); `MonsterSpells`, the levels a monster casts at a grade. A summon the
    search brings is judged as one of the fighters the judge starts with: its life a tenth of an ally's, its being alive
    its turn's damage, and the blow it strikes next, before the enemies (`FightJudge`, D270); an enemy that would hit it
    hits it half the time. In the reply the character's summons that play strike first, the latest first; of summons drawn
    at random the likeliest alone comes.
  - `ForgelanceLance`: a rule the pack does not hold, measured on the captures, and the AI's only one naming a breed's
    states and monster: a throw takes the lance out of the Forgelance's hand (states 3360 and 3590 ended, 3361 given), so
    that no spell asking it follows that turn (D465); the lance stays on the map, out of its hand, until it dies or a cast
    kills it, `ForgelanceLance.Recovered` then giving it back after each cast, walk and mark struck, and the reach its spell
    24591 gave its thrower's spells with it (D489), a throw taking its thrower's older lance off (D498).
  - `Glyphs`, `CellMark` and `CellMarkKind`, in `D3B.Engine.Fights` (D280): the marks the pack's effects set on the cells of
    a zone, a glyph struck as a turn begins (401) or ends (402), a glyph-aura (1091), a trap (400), their spell, grade
    and end; the imagined fight's marks, the server's and those the casts set (`ImaginedFight.Marks`).
    `Imagination.TurnStarted` takes back an author's marks whose time is out and strikes a fighter with the glyphs and
    bombs' walls on its cell, its spell on that fighter alone and whole; `TurnEnded` with the glyphs of 402; a glyph-aura
    strikes who it covers as it comes and who a cast or a walk brings into it. The reply begins and ends each fighter's
    turn so, and the fighter playing's next turn begins so; the judge counts a side's marks on the other's fighters, sure
    on an enemy, feared on an ally, and the bombs' promise on an enemy with the approach, its kill once (D281). A summon
    casts its grade's starting spell, a spell modifier is imagined for the spell its effect's first die names (D489), and a fighter's death takes back the buffs it gave
    (`HeldBuff.CasterId`, D282). Pushes and pulls go along the farthest axis, the cast's way for a line across it, never
    moving a fighter `CastRules.CanBePushed` refuses nor one the mask only maybe selects (D283); a push moves as far as its
    cells, a step along a diagonal of the coordinates as far as two, and a step so only between two free cells (D289); a
    push a fighter stops strikes that fighter with half the target's push damage (D485). The
    judge weighs a mark of the side playing on an enemy over the rounds the fight is foreseen to last, a glyph until it
    goes, a wall while its bombs live, its blow rising with their combos, each blow as likely as the enemy stays, measured
    on the monsters' turns (D288); it reckons the walls once a judgement, and a turn's start only for a fighter on the
    other side's mark, its own side's left to the reply as the cost measured (D290).
    Since D493, as the pack of 3.7.14.18 and the references set and trigger them: a Huppermage's rune (2022,
    `CellMarkKind.Rune`, the server's mark of type 4) is set by the spell its elemental spell casts, a rune taking the place of one on its
    cell, and strikes only when its author triggers it (2023, `EffectKind.TriggerRunes`), the runes covering the cell cast on
    or whose middle a larger zone covers, its spell cast by its author on its middle, then gone; a Féca's 1026
    (`EffectKind.TriggerGlyphs`) casts the spell of its glyphs set by the spell it names, on the cell cast on, keeping them.
    A trigger is foreseen once, on its caster, as its mask's conditions on the caster allow (`SpellEffects.Foresee`). A trap
    stays until it is set off: a fighter a walk, a slide or a teleport brings onto its cells sets it off, its author casting
    its spell on its middle, its zone choosing whom it strikes, and it goes; a slide stops on a trap's first cell with no
    push damage, and `FightMoves.Reachable` and `Path` stop a walk on the first trap cell it steps on (`Glyphs.TrapCells`).
    `Imagination` carries the marks through a cast's effects (its private `Ground`), so that a spell an effect casts sets and
    triggers marks too.
  - `Carrying`, in `D3B.Engine.Fights` (D474): a carry (effect 50) takes the fighter reached off its cell, its carrier's
    (`Combatant.CarrierId`), the carrier in state 3 and the carried in 8 and 3579, as the server sets them; a throw (51) lands
    the carried on the free cell cast on, still carried for the throw's own effects there, then ends the carry
    (`Imagination.Cast`). A carried monster must be one the pack lets be, and no fighter is carried while a state of its holds the state effect 3,
    which keeps it from being moved, or 4, nor while it is Enraciné or under Pesanteur, the owner's word
    (`CastRules.StatesLetCarry`, D483). `FightTactics` never ends a turn carrying: a node
    that carries is ranked but is no end, and a turn that began carrying ends so only when no other end exists; a throw is
    tried on the free cells in its range, half the nearest to the enemies and half the farthest (`ThrowCells`).
  - `Portals` and `PortalPassage`, in `D3B.Engine.Fights` (D468): an Eliotrope's portals, marks of effect 1181 kept the
    whole fight, four a team, as the references model them and the captures of 3.7.14.18 measured (D492). A cast on an open
    portal, by any fighter, goes along its chain, each portal to the nearest of its team's left, two as near told apart by
    their angle as the server does, and lands as far from the last one as the caster stands from the first, its zone and
    pushes from that exit, its damage, steals and heals raised by 2% a cell between the portals, the effects of mask `R` or
    `r` chosen so (`Imagination.Cast`, `SpellEffects.Foresee`). A walk or a push that ends on an open portal sends its
    fighter onto the chain's last (`Portals.Moved`, in `Imagination.Walked`, `Imagination.Cast` and the search's walks
    before a cast and the reply's), and the two portals stay closed until a turn begins (`CellMark.IsUsed`,
    `Portals.Reopened` in `Imagination.TurnStarted`).
  - `FightTactics`, built once per pack: `Plan`, a beam search of walks and casts, each step keeping beside its best
    sequences the best of each set of states the character holds, so that a Zobal's mask lives to the spells it opens
    (`WithEachStates`, D255), and the best of other sets of the team's portals, those whose ways land on an enemy first,
    so that a portal set lives to the cast it opens (D468); every level is tried on the cells as near a fighter as its zones
    reach, a fork's a row past its size (D473), and on the portals' cells, and a level that
    sets a portal is tried on the cells that line a way up with an enemy; its best sequences weighed against the enemies' greedy reply, each enemy striking whom it
    lowers the side's worth most by, every character of a group as dear to it as the fighter playing (`AlliesWorth`, D467), then the character's next
    turn (`NextTurn`, D210), the plan with the fewest actions winning among those within a point of life that leave the same enemies
    alive (D407), the summoning spells left out of the first search but for the Osamodas', the Roublard's, the Steamer's and the
    Forgelance's, whose lances strike (D462), and searched again with them when it finds nothing to do (D408), a summon every
    character has, such as "Invocation de Chaferfu", a last resort whatever the breed (`IsLastResort`, D503); a spell every
    character has whose casts reach the summons' control, effect 2027, such as "Maîtrise des invocations", never searched,
    the control left as the player set it (`WithoutSummonControl`, D500); no cast that kills a fighter of
    `FightKnowledge.Spared` searched, such as a wild mount not yet tamed (D533), and `Taming` giving the walk and the cast that
    tame one this turn, pending while only the reach or the AP stand in the way (`TamingPlan`); given a `TurnChallenge` (D466), the plan searched again
    keeping it when the best breaks it, its casts, walks and ends those the challenge allows, chosen while its loss stays
    within `TurnChallenge.MostLoss` of the best's gain (`TurnPlan.KeepsChallenge`); each cast judged by `TurnChallenge.Cast`
    against the fight before and after it, which gives the challenge as it then stands (`ChallengeKills`, `ChallengeStrikes`,
    the element bound, the enemy struck, the next target), the best plan watched for it on the way (D497); its time read on
    `TurnSearchLimits.Clock` by a `SearchClock` its passes share, the casts within three quarters of the budget and the ends weighed
    against the reply within the whole, the first depth, ending the turn now and the best end that acts weighed whatever
    the time (`TurnPlan.Replied`, D509); `Place`; `Odds`; `OddsOverTheFight`, the enemies dying one after another (D249); `PathTo`.
    `TacticWeights`, measured on 69 fights (D212), next turn's weight refused at 1 or more, which would leave a kill now for later (D460), `TurnSearchLimits`, `TurnPlan`, `TacticAction`.
  - Measured on the 166 turns of the characters captured: a search in 9 ms halfway, 158 ms at most (9e); on 204 searches
    of 61 captures, 56 ms halfway, 422 ms at most, and 86 ms halfway on the AI's own fights (9e2); benchmarked, a turn
    against four enemies in 1.6 ms (9e), 3.1 ms and 6.5 MB (9e2, D216), 3.1 ms and 4.79 MB (9f, D229), 2.83 ms and
    4.81 MB (9g4, D255); on 452 searches of 94 captures, 90 ms halfway, 538 ms at most (9g4); on 1,619 searches of 83
    captures, 82 ms halfway, 711 ms at most, and on the 417 turns of an easy challenge, 90 ms and 786 ms given it (D466); on the 572 turns of the 23 challenges of the
    same captures, 160 ms and 792 ms given it, the machine shared (D497).
- The weapons' blows, in `D3B.Engine.Fights` (9e3, D220): `WeaponBlows`, each sword's blow a level of spell 0, the
  punch's with the sword's fields and its effects used in fights, after the pack's levels in one catalog the rules, the
  effects and the AI share (`SpellCatalog.WithLevels`); `EffectFormulas.DealtByWeapon` and the weapons' multipliers,
  the references' order. The other kinds of weapon wait for blows of theirs.
- Later: an element not depending on line of
  sight (D75).

## Fights

Step 9, in seven sessions, each layer measured before the next (D177). Built in session 9a: the fight's protocol, named
and pinned in `actors.proto`, `fights.proto` and `fight_actions.proto` (D178); the fight's state in the bot's (D179, in
[Bot run time](#bot-run-time)); the fight on the app's map (D180). Built in session 9b: the fight's data in the pack,
format 5 (D182, in [Game data](#game-data)), its flags read in the client's code (D183), the cast's level and the
monsters checked on the captures, and the monsters named on the map (D184). Built in session 9c: the rules of a cast and
of a walk in `D3B.Engine` (D185 to D189, in [Engine](#engine)), checked on every cast and walk captured, 49 fights of 11
breeds with those the owner played for it (D191), and the casts the server refuses left to captures to make (D190, Q16).
The owner's aims for the AI and the fighting activity are D192. The references' ideas for each session are D181. Built in
session 9d: what the server announces of a fight named and pinned, mapping format 10, and kept in the fight's state
(D193), the critical hit (D194), the effects' engine (D195, in [Engine](#engine)), and the bench comparing it with the
server's actions on every fight captured, `scripts/fights.cs` (D196). Built in session 9e: the owner's asks (D197) and
choices (D198), the character's spells and the fight's own, mapping format 11 (D199, D203), `Foresee` for the search
(D200), the AI (D201, in [Engine](#engine)), the bot fighting (D202, in [Bot run time](#bot-run-time)), measured on the
fights the owner started (D203). Built in session 9e2: the owner's asks and choices (D205), the turns and the fights
replayed (`scripts/fights.cs --turns` and `--live`, D206), a critical hit weighed (D207), line of sight in the threat
(D208), buffs and states over the rounds they last (D209), the next turn searched (D210), the reply and the weights
measured (D211, D212), the switch "The AI fights" kept for each character and the fight played end to end in the tests
(D213), the owner's fights for D196 and Q16 measured (D214); the weapon's blow left to a session of its own (D215);
measured on the fights the AI played, the options' numbers corrected so that it closes the fight before refusing
spectators (D216). Built in session 9e3: the owner's asks and choices, swords only (D217); the weapon's blow measured on
the captures (D218); the pack's format 6 and its weapons (D219, in [Game data](#game-data)); the blow as a level of spell 0
(D220, in [Engine](#engine)); the worn weapon, mapping format 12, and the bot striking its sword (D221); measured with
`scripts/fights.cs` (D222). Built in session 9f: the owner's asks, the Zobal's masks first, then every spell whose criterion
asks a state (D223); the masks measured (D224); a buff's end, mapping format 13 (D225); a caster outside the zone, `C`
alone (D226); the spells effects cast imagined, a spell's buffs taken back (D227); the judge reading the criteria on states
(D228); measured with `scripts/fights.cs` (D229); the fights' profiles before the next mechanism, the AI's fights a harvest
profile's option, the owner's choice (D230). Built in session 9g: the owner's asks (D232); a strategy each character plays
(D233), its options (D234), the fights out of an activity, the switch gone (D235), made (D240); the fighting activity's
options (D236), made (D241); the spells' and monsters' icons and where monsters live, pack format 7 (D237, D238); the
monster groups on a map, mapping format 14 (D239); measured with `scripts/fights.cs` (D242). Built in session 9g2: the
owner's asks (D243); the strategies removed, one AI for every character (D244); the fighting activity's sub-areas
suggested by its monsters, its isolated maps and its place among sub-areas of maps shown (D245). Built in session 9g4: a
change of the character's states kept in the turn's search, the Zobal's masks put on first to cast their spells (D255, in
[Engine](#engine)), and what the owner met in game, left to the next session (D256). Built in session 9g5: the food the
inventory holds, pack format 8 (D257), the regeneration back to the share (D258), a hunt's journey stopping on the first
map of its zone holding a group it attacks (D259), all in [Bot run time](#bot-run-time); the masks measured in game,
nothing to change (D261). Built in session 9g6: a group judged from the characteristics the server gives out of fights,
before the first fight too (D263), the harvest's automatic place leaving out the isolated maps (D264), every item's icon at
32 pixels (D265), the boat to Sarakech (D266), a group no less risky than one lost to turned away (D267), in [Bot run
time](#bot-run-time) and [Game data](#game-data). Built in session 9f2: the owner's asks (D268); summons measured,
their characteristics, turns and control (D269); brought, judged and replying in the AI (D270, in [Engine](#engine)); the
summons the client controls played (D271); the heals and critical damage out of fights measured, not taken (D272); a fight
begun between two steps the activity's (D273), in [Bot run time](#bot-run-time). Built in session 9f3: the owner's asks
and every breed's mechanisms to come (D274); every fight's placement cells kept with the map fought on and the one left (D275, in [Storage](#storage));
the Roublard's bombs measured (D276), then set off with their chain and combos, their walls striking through every move,
their slots and their worth in the AI (D277, in [Engine](#engine)). Built in session 9f4: the owner's asks, the Roublard
measured whole before another breed (D278); a summon's spells kept apart and the marks read, mapping format 15 (D279, in
[Bot run time](#bot-run-time)); glyphs, walls and the marks as a turn begins and ends (D280), the bombs' promise counted
once (D281), a bomb's starting spell and the buffs a fighter gave taken back as it dies (D282), pushes and pulls as the
server moves them (D283), all in [Engine](#engine); measured with `scripts/fights.cs` (D284); a wall striking a fighter
once as it comes from outside, a Botte harmless, measured on the owner's second Roublard capture (D285). Built in session
9f5: the owner's asks (D287); walls and glyphs weighed over the rounds they strike (D288), pushes along a diagonal of the
coordinates (D289) and a wall's spell on its own side, struck in the reply, not feared by the judge (D290), all in
[Engine](#engine); measured on the captures, and on their turns against enemies of five times the life, nothing in game
(D291); the breeds then set aside for the app's working rethought around one editor, step 7's blueprints in it, and the
interface's recast (D292).

- The protocol, measured: the server creates a fight's context, shows each fighter, gives both teams' placement cells and
  every fighter's disposition after each move, then starts the fight. Each turn it names the fighter playing, lets the
  character's client play, frames every action in nested sequences, and announces what each did by the effect's id: casts,
  AP and MP spent, life lost and healed, teleports, swaps, summons and deaths; it asks the client whether it is ready for
  the next turn. It ends with each fighter's outcome, experience and loot. The bot acts through the cast's, the walk's,
  the placement's, the readiness' and the turn's end's requests; the client sends the rest by itself.
- In `D3B.Engine`, from the pack's catalogs: the rules of a cast, line of sight, zones, masks and conditions, and walking
  with its tackle and the spells' modifiers (9c, built); the effects' engine, Bubble's formulas measured one by one
  against the server's answers: damage, steals, heals, critical hits and the zone's decrease; pushes, shields, AP and MP
  removed and erosion left to captures (9d, built, D195, D196).
- A fight is decided by simulating candidate actions and scoring them (D13): each turn the AI searches the best sequences
  of moves and casts and thinks again after each answer of the server (9e, built, D201, D202), its judgement measured on
  the captures turn by turn (9e2, D206 to D212), and breed by breed since D463, with the element of each blow against
  the caster's best and the states each breed holds as its turns begin since D486. The simulator applies spell
  effects read from the game data. It lives in `D3B.Engine`, with no I/O, so it is tested on its own.
- The hard cases through the effects, measured one at a time (9f): a fighter's states, as the server sets and ends them
  and as the effects set and end them through the spells they cast, the Zobal's masks first (built, D224 to D229);
  summons, those the AI brings and those the client controls (built, D269 to D271); the Roublard's bombs, their chains,
  combos and walls, every move that brings a fighter into a wall counted (built, D276, D277); the marks on the cells,
  glyphs and walls struck as a turn begins and ends, the Féca's to measure in game (built, D280), weighed over the rounds
  they strike (built, D288); an Eliotrope's portals, set and cast through by any fighter of the bot (built, D468), walked
  and pushed through, measured on the captures (built, D492), the closing effect and the enemies' casts through them left; then runes,
  telefrags, traps, carrying, each taken in through every move that brings fighters into it (D277): one AI for every breed, through the effects, never per class (D244); and the fighting activity, which attacks the groups its profile
  allows (9g, built, D236 to D241, D245).

## Tests

- The fight's state is tested on fights built as the captures measured them: placement, turns, every action taken, a
  summon, the end, and what the server says of a fighter it never showed (D179); buffs given, ended at their turn and
  removed, cooldowns, the casts chosen, slides, carries and throws, and the characteristics kept (D193); a mask's state
  ended by the server as another is put on (D225); the turn of a summon the client controls, the client's to play (D271).
- The AI is tested on fights the tests build with a catalog of their own: an enemy one blow kills is killed, one out of
  range walked towards then struck, a badly hurt character heals itself, nothing worth doing ends the turn, a refused
  cast is not weighed again, a placement reaches an enemy it beats, strong enemies make the fight risky, a walk's path
  (D201, D203); a critical hit's share and chance, an enemy a pillar hides threatening nothing, a lasting rage cast in a
  long fight and not in a short one, the next turn's start and search (D207 to D210). A sword's blow as a level of spell
  0, foreseen with the weapons' formulas, struck when it does more for its AP than the spell, and not otherwise (D220). A
  Zobal's masks as the pack makes them: one taking the other's state off, putting its own on and dispelling the other's
  boost, one cast again replacing its boost, the AI putting on the mask whose spells deal more, and a shield of `c` not
  cast on an enemy (D224 to D228). A summon's characteristics from its grade and its summoner, a summon brought with them,
  striking right after its summoner in the reply, and judged by the blow it strikes next (D269, D270). A Rogue's bombs: set
off with the bombs their chain reaches, their combos summed; a wall striking the enemy it comes onto, a push stopped on a
wall, a push to a cell through one; a bomb thrown on a fighter casting its instant spell; their slots; a bomb near an
enemy judged worth more (D276, D277); a wall striking an enemy whose turn begins on it, a bomb's starting spell raising its
kind's spell an AP while it lives, a push along a line across the cast going the cast's way, none moving a monster the pack
keeps from being pushed, and two bombs about an enemy promising its kill once (D280 to D283). Glyphs set by a cast, striking
the fighter whose turn begins or ends in them alone, an aura striking who a push brings into it, the reply and the judge
counting them (D280). A mark kept and taken back as the server says, and a summon's spells list left out of the
character's (D279). The character's spells by the
  list, its level, a pair and the fight's own; the fight's options and context; the player's requests in a fight; a
  harvest's fight answered once over, a lost fight, and losses in a row the harvest goes on through (D198, D202, D481).
  A fight is played end to end through
  `TestPlay`, whose pack carries a spell: the AI closes it, places the character, readies it, casts and ends its turn;
  without the switch it sends nothing; the player's hand pauses it (D213); a worn sword is struck as spell 0 beside the
  spell, its weapon's sequence shown (D221). The switch is kept and given back by the
  storage, and saved from the card.
- The effects' formulas are tested on fighters the tests build, with the numbers the bench measured; what a cast foresees
  on a catalog of the tests' own: a blow on each enemy, less a step away, its critical effects, resistances, and a boost
  of the caster its mask names (D195). The bench itself, `scripts/fights.cs`, runs on the captures of the owner's machine.
  Its replays of the turns (`--turns`) and of the fights (`--live`) print their main counts again by the character's breed,
  a section each, so that a change of the AI is read class by class and on what a farm needs: the plans, the damage, kills
  and heals planned against played, the reply's blows against the enemies' alone and in a group, the spells planned against
  played; the turns and rounds a fight won takes, the turns idle, the life lost and the deaths (D463); the life the
  character's own casts took from its team, by spell, and with `--turns` what the engine foresaw of it against what came
  (D485). `--turns` also
  replays every placement by the character's place in the turn order: its cell as placed, with every enemy's threat and
  by the turn order, each judged by the threat of the enemies playing before it and the damage it may strike (D478).
- Logic code in `D3B.Engine` and the state handlers is tested directly, with property tests on CsCheck for cell and
  world paths (D68, D71) and lines of sight, the same both ways and nearing their end at each cell. A fight's rules are
  tested on maps and fighters the tests build around a map's middle, with a catalog of six spells, each refusal named.
- Recorded sessions replay through an in-memory `Pipe` (`CaptureReplay`, D37); tests build the sessions they replay.
  Decoded frames are compared with the messages a test built (D49); bot states with snapshots the test holds, serialized
  as indented JSON (D70).
- Bots are tested through game connections driven as the relay shows them, on a pack of five maps, the world between
  them, a door leading into two insides, a tree and a bank, with the bots' loop waited for and the clock moved (D67);
  activities through one whose steps wait for the server, interrupted by the player, a closed connection and a fight
  (D87), and a fight begun between two steps (D273).
- Replays with injection (D63): a game session a test built is replayed through the relay, read by a game session whose
  observer sends a request; the test checks what each side got, what the observers saw, and the relay's capture.
- The app's view models are tested against bots played as the bots' tests play them, and its window drawn without a
  screen by Avalonia.Headless with Skia, its texts read in both languages (D94), its pieces drawn apart beside the
  mockup's when `D3B_DRAWINGS` names a folder (`Drawings.DrawPart`); the characters, the assets and a profile's tab against
  a database of the test's own and the game's values of a small world, named by a pack's texts in both languages (D101).
- Activities' settings are tested in `D3B.Bot.Tests`; the assets, behaviors, nodes and routes in `D3B.Studio.Tests`, which compile
  the helpers of `D3B.Bot.Tests` they need as linked files, as the app's and the storage's tests do (D393); the storage in `D3B.Storage.Tests`, on a database of the test's own,
  its recording and starting on connection through game connections played as the bots' tests play them (D99, D100).
- The app's module pages are drawn with a page of the tests' own (D109). A profile naming a Lua script, in a host with no
  activity, is shown gone in its tab and a character's card, and one that does not start on connection is said in
  the bot's journal (D119).
- A bot's journal is read after the behaviors the bots' tests play, each entry and its depth (D112); the frame recorder
  through game sessions, D3B's requests included, and the inspector's fields and replays on captures the tests write
  (D115); the journal, the trace, the problems, the protocol and the statistics against bots played the same way, in
  both languages (D111, D353); the trace's lines after the behaviors the bots' tests play (D350).
- A view model of the studio belongs to the UI thread: what it resumes after an await (the route editor's planning, a save, a creation) comes back to it. A test has no such thread and would resume those on the pool, beside its own steps (a `Dictionary` of the world's zones was written from two threads, a route editor's list modified while another thread read it): every test class of `tests/D3B.App.Tests/ViewModels` carries `[UiThread]`, which runs each of its tests with a `UiThreadContext`, a thread of its own that runs what is posted to it one step at a time. A new test class of a view model that plans, saves or creates takes the attribute too.
- The app's dialogs and toasts are read from its view models (`Dialogs`, `Toasts`): a profile made, copied, closed with
  changes and deleted, an account forgotten from the characters' menu, a character's profile, start and variables from the
  inspector, resources chosen several at once, what a bot met said once; every icon is
  parsed within its grid (D161); every page and the profile editor's dialogs are drawn without a screen in both languages
  and themes, and looked at (D159, D162).
- A character's map against bots played the same way, a map found by the search in preview included: its scene, exits, elements, NPCs, other bots, a fight's placement and
  fighters, a fight's and a missing map, and what a cell holds, in both languages; its drawing without a screen, a pixel of each mark checked in each
  theme's palette and the cell under the pointer described; its layout's cells found back from their centres (D120 to
  D122).
- Time is controlled through `FakeTimeProvider`. A delay starts on the bot's thread a moment after what a test sees (a
  wait's timer once the step before it is journaled, the pause between two steps once their count went up), so a test
  that moves the clock past one moves it a step at a time until what follows the delay is seen
  (`TestPlay.AdvanceUntilAsync`), each step shorter than any delay that must not pass. What runs off a test's thread is
  waited for with one deadline, `Polling.Deadline`, 30 s, which only bounds a condition that never holds: linked from
  `tests/D3B.Data.Tests` into the projects that wait. The relay's tests hold a frame five seconds unless they test the
  hold's end, and the one that times two frames' holds moves a clock of its own (`TestRelay.StartAsync`'s `time`).
- The Claude Code hooks (D398) are tested where they ship from: `tests/D3B.Hooks.Tests` compiles the files of
  `.claude/hooks/shared/`, which hold every decision, and checks them on commands and paths as Claude Code sends them: which
  pushes are refused or asked, which writes are refused, which changes need a build, a build that fails only on files the
  running app holds. The entry files in `.claude/hooks/` only read the input and report; CI builds each.
