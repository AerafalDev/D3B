# The game

D3B keeps what it reads of each character played through the relay: who it is, where it stands, its life, pods and
kamas, and what is around it on its map. The `game` domain builds that state from the protocol's decoded messages, and
the app shows it live, one entry per game connection, beside a protocol inspector. Nothing is sent to the game.

```mermaid
flowchart LR
    tap["relay: the game connection's tap"] -->|"each whole frame, bounded"| task["protocol::session, per connection"]
    task --> dec["decoder: envelope, pins, secrets"]
    dec -->|"a decoded message, its time; a tick"| obs["game::Live: a game::Character, the session's observer"]
    task -->|"every frame, a secret as its name and size"| ring[("ipc::inspector, protocol::Frames: 3,000 frames, 16 MiB")]
    obs -->|"when it changed, at most 5/s"| ev1["ipc: CharacterChanged"]
    ring -->|"the one watched, at most 5 batches/s"| ev2["ipc: InspectorFrames"]
    maps["data: a map's cells, read on demand"] --> cmd["ipc: map_cells"]
    ev1 --> view["src/characters: the store, the Characters view, a character's tab and its map"]
    cmd --> view
    ev2 --> insp["src/inspector: the frames, a frame's detail"]
```

The facts below come from the study `artifacts/studies/live-view.md` (the owner's 56 game connections of 3.7.13.17,
the build's schema, the client's tables, and the C# version's docs), each `inferred` unless said `verified`.

## The state table

What `game::Character` holds and will hold (ADR 0021: one owner of the state, every family the C# version reads), by
family: each field, the messages it comes from, and whether it is verified on the owner's captures, inferred, or not
decoded yet, with the PR of step 4's stack that reads it ([play.md](play.md#the-stack)). 3.7.14.18's schema and pins are
3.7.13.17's ([protocol.md](protocol.md#on-the-wire)), so the table holds for both builds; its counts are 3.7.13.17's.
Which messages each build pins and decodes is in [protocol-coverage.md](protocol-coverage.md), generated.

| Family | Field | From | Status |
| --- | --- | --- | --- |
| Characters | id, name, breed, sex | `CharacterSelectionEvent` | verified |
| Characteristics | level | `CharacterSelectionEvent`, `CharacterLevelUpEvent` | verified |
| Characteristics | life, max life, regenerating | `CharacterStatsEvent`, `LifeRegenStartEvent`, `LifeRegenEndEvent` | verified |
| Characteristics | action and movement points, energy | `CharacterStatsEvent` | inferred |
| Characteristics | experience: the level's floor, now, the next floor | `CharacterStatsEvent` | inferred (order verified) |
| Characteristics | kamas | `CharacterStatsEvent`, `KamasUpdateEvent` | verified |
| Inventory | pods, max pods | `InventoryWeightEvent` | verified |
| Inventory | the stacks by uid: item, quantity, position (worn or not) | `InventoryContentEvent`, `ObjectAddedEvent`, `ObjectsAddedEvent`, `ObjectQuantityEvent`, `ObjectDeletedEvent`, `ObjectsDeletedEvent`, `ObjectMovementEvent` | verified (F4) |
| Jobs | each profession's level, experience, floors and skills | `JobDescriptionEvent`, `JobExperiencesEvent`, `JobLevelUpEvent` | verified (F4) |
| Context | roleplay or fight | `ContextCreationEvent`, `ContextDestroyEvent` | verified |
| Context | in a dialog, at a bank | `NpcDialogCreationEvent`, `DialogLeaveEvent`, `ExchangeStarted*Event`, `ExchangeLeaveEvent` | verified (F5) |
| Maps | the map | `MapCurrentEvent`, `MapInformationEvent` | verified |
| Maps | the character's cell | `MapInformationEvent`, `MapMovementEvent` | verified |
| Maps | actors: players, NPCs, monster groups | `MapInformationEvent`, `MapActorShownEvent`, `MapActorRemovedEvent`, `MapMovementEvent` | verified |
| Movement | the last walk shown: its first and last cell, steps, map | `MapMovementEvent` naming the character | verified |
| Movement | a walk refused, the cell it names | `MapMovementRefusedEvent` | verified (776 of 776) |
| Movement | a walk over; the client's confirmation; the client's own walk, cancel or map change | `MapMovementConfirmResponse`; `MapMovementConfirmRequest`; `MapMovementRequest`, `MapMovementCancelRequest`, `MapChangeRequest` | verified |
| Maps | an arrival: the map named, the client's information request, the character placed | `MapCurrentEvent`, `MapInformationRequest`, `MapInformationEvent` | verified |
| Interactives | interactive and stated elements | `MapInformationEvent`, `InteractiveElementUpdatedEvent`, `StatedElementUpdatedEvent` | verified |
| Interactives | the character's use started, refused, ended; the client's own use | `InteractiveUsedEvent`, `InteractiveUseErrorEvent`, `InteractiveUseEndedEvent`, `InteractiveUseRequest` | verified (F5) |
| NPCs | a dialog's question and replies, an action refused; the client's talk, reply and leave | `NpcDialogQuestionEvent`, `NpcActionErrorEvent`, `NpcActionRequest`, `NpcDialogReplyRequest`, `DialogLeaveRequest` | verified (F5) |
| Exchanges | the open storage's stacks and kamas; the client's own moves in it | `StorageContentEvent`, `Storage*Event`, `ExchangeTransfer*Request`, `ExchangeObjectMoveRequest`, `ExchangeKamasRequest` | verified (F5) |
| Texts | the server's last text; the alterations (states) | `TextInformationEvent`, `AlterationsSnapshotEvent` | verified (F5) |
| Fights | fights won and lost | `FightEndEvent` | verified |
| Fights | the fight: placement, fighters, turns, challenges | `Fight*Event`, `Challenge*Event`, `EntitiesDispositionEvent` | not decoded yet (F6) |
| Fight actions | what each action did: life, points, buffs | `GameActionFightEvent`, `FightEffectsEvent`, `FightBuffEndEvent` | not decoded yet (F6) |
| Spells | the spells and their cooldowns | `SpellsEvent`, `FightSpellsContextEvent`, `RefreshCooldownEvent` | not decoded yet (F6) |
| Party | the party's members, in a fight, following | `Party*Event` | not decoded yet (F7) |
| Teleportation | the zaaps known, a zaap's destinations | `ZaapKnownListEvent`, `TeleportDestinationsEvent` | not decoded yet (F7) |
| Haven bags | inside one | (no event: its capture is missing) | not decoded yet |

## The state of a character

`game::Character` is fed each decoded message with the time it was read (time injected, so tests drive it). The
protocol knows nothing of it: `protocol::session` hands its messages, a tick every 200 ms and its end to an observer
the relay's owner gives it when the connection opens, as it already hands its report, so `game` depends on `protocol`
and never the reverse (ADR 0002). That observer is `game::Live`: it keeps the connection's `Character` and, at each
tick, sends its view when it changed.

- **Who** (verified): `CharacterSelectionEvent` gives its id, name, level and breed, and its sex, which picks its
  breed's head: field 4 of its look's appearance (`CharacterLook` field 1), absent for a male and 1 for a female
  (`artifacts/studies/breeds.md`: the look's skins, the client's heads table and the heads drawn agree; present in all
  137 looks of the owner's captures). A look without an appearance, or with a sex the enum lacks, leaves it unknown. Characteristics read since the
  last selection are kept, since the first `CharacterStatsEvent` comes before it; everything else is reset to the new
  character (a second selection on one connection was never seen: each of the 51 connections chose once).
- **Level** (verified, 36 of 36): `CharacterLevelUpEvent` (`kqp`) field 1 is the new level.
- **Where** (verified): `MapCurrentEvent` sets the map; `MapInformationEvent` carries its own map id, which wins when
  they differ (a dropped `MapCurrentEvent`). The character's cell is its own actor in the map's information (its id is
  the selection's in all 66,171), then the last cell of each `MapMovementEvent` naming it; cells are plain numbers
  from 0 to 559. A walk cut short keeps the last cell until the next walk or map information (the 0.8% of the
  character's walks that did not start where the last one ended; the walk's cancel request is not read). The map's
  coordinates, sub-area and area come from the game data, only when its build is the connection's.
- **Life** (verified on all 634 `LifeRegenEndEvent`): from `CharacterStatsEvent`, a characteristic's value being the
  sum of its numbers, max life is characteristic 0 plus 11 (vitality), and life is max life plus 97 (life lost, never
  above 0). `LifeRegenStartEvent` starts a regeneration of one point per `interval` tenths of a second (always 5),
  life then being min(max, life at the start + elapsed / interval, rounded down), marked estimated until it reaches
  the max (the server ends the regeneration only later, a fight or a sit: a full bar no longer says it regenerates,
  the owner, 2026-11-13); characteristics
  read meanwhile replace the life at the start but keep its time; `LifeRegenEndEvent` sets life and max and ends it;
  an interval of 0 regenerates nothing. The estimate is computed in Rust at each tick: while it grows, the view
  changes, and is sent, at most twice a second.
- **Inventory** (`game::inventory`, verified on the owner's captures of 3.7.14.18): `InventoryContentEvent` lists every
  stack on entering the game, always after the selection (363 of 363), its field 2 (field 1, of the same shape, is
  always empty), and the kamas (inferred: the next characteristics' equal them 150 times of 162, kamas gained between
  the others); each stack an item, a quantity, a uid the requests name, and a position, 63 when not worn (39,740 of
  44,595 stacks), the worn ones elsewhere. Then a stack added, several added (a list taken out of the bank), a new
  quantity, a stack or several deleted, a stack moved (worn or taken off): of 124,538 such changes in 367 inventories
  (2026-12-01), every one named a stack held, an added one a new stack. A change before the list changes nothing; the list alone refreshes the part
  marked stale. `ObjectObtainedEvent`, what a harvest gave, is decoded and holds no state.
- **Jobs** (`game::jobs`, verified on the owner's captures of 3.7.14.18): `JobDescriptionEvent` gives each
  profession's skills and `JobExperiencesEvent` its level, experience and the floors of its level and the next, both
  for every profession on entering the game, after the selection (134 of 134); then `JobExperiencesEvent` again for
  one profession at a time as it gains experience (95,539, each of a profession listed), and `JobLevelUpEvent`
  (`ipa`, ours: the C# version did not read it) a new level and the profession's skills (844; the last level plus one
  823 times, more at once the others; the next gain names that level, 844 of 844). The level of each profession thus
  follows every gain (lesson B4), and a new selection forgets them. The description comes first (134 of 134) and alone
  starts the professions and refreshes their stale mark; a gain or a level-up before it changes nothing. After a
  level-up, the experience and floors stay the last level's until the gain that follows it.
- **Storages** (`game::inventory::Storage`, verified on the owner's captures of 3.7.14.18): the storage open, the
  bank's or the guild chest's, from its `StorageContentEvent` (its stacks, as the inventory's, its kamas, 0 for the
  chest, and the kind of the exchange it opened with: 15 the bank's, 21 the chest's; a second content, the chest's
  next tab, replaces it whole), then each change: stacks updated, one updated, one removed, several removed, its kamas; the exchange's
  end, a fight or a new map closes it. Of 1,579 storages opened, every one of 1,836 stacks removed was held, and no
  stack changed with none open; the storage's kamas also come with no exchange open (129), which changes nothing. The
  client's own moves in it (stacks in and out, a quantity, kamas) are the player's hand.
- **Texts and alterations** (`game::latch::texts`, verified on the owner's captures of 3.7.14.18): the view latches
  the server's last text (`TextInformationEvent`: its id, its kind, 0 an information and 1 an error (inferred,
  the C# version), and its parameters; a fight's are the fight's), with the walks' ranks, so that an act reads the server's word on its own request: a teleport refused,
  a zaap's cost (`main` D84); fights read their own (`game/fight/`). The alterations, each one's id and what is left of
  it, come whole in `AlterationsSnapshotEvent`, always after the selection (2,668 of 2,668); the C# version's
  `AlterationAddedEvent` and the two other messages holding an alteration are in no capture of the owner's, so they
  are not pinned yet.
- **Pods** (verified): `InventoryWeightEvent`, sent on entering the game and after every inventory change.
- **Kamas** (verified, 480 of 480): `CharacterStatsEvent` field 6, then `KamasUpdateEvent` (`ith`) field 2.
- **Also shown**, the owner's choice (2026-11-12): action points (characteristic 1), movement points (23), energy (29
  of 47), and experience, fields 8, 11 and 2 of the characteristics read as the level's floor, the experience and the
  next floor (the order is measured, its meaning inferred until the owner checks it in game).
- **Fights ended** (verified, 634 of 634, `artifacts/studies/death.md`): `FightEndEvent` (`jwp`) field 4 lists the
  results, the character's being the one whose fighter (field 2) has its id in field 5; its outcome (field 1) is 2 when
  won and 0 when lost, a death or an abandon. The view counts the fights won and lost since the selection, so a death
  read between two views is never missed: on the captures, 613 won and 21 lost in 6 connections. An outcome never seen
  (1, 3, 4), another fighter's result or a fight's end before a selection counts nothing. A death in a group fight
  whose side wins is not captured yet (the study's item 1). After a death, life comes back at half and energy drops by
  ten times the level (verified on the 21 lost fights).
- **Fights**: a fight's `ContextCreationEvent` sets the context to fight and ends any regeneration; its
  `MapCurrentEvent` names the fight's map (634 of 634) and no map information follows. What is around is cleared.
  Life changes in a fight are not read (they need messages not pinned yet: step 6): it shows the last
  characteristics', those of the fight's start, then those sent at its end; a roleplay context and its map
  information bring the rest back. Meanwhile, actors shown, others' walks and element updates are not followed.
- **Walks and arrivals** (`game::latch::moves`, the lessons' "A walk's outcome is the server's last word"): the view
  latches the last of each message the walk and map change acts read, each with its rank on the connection and its
  frame's time, so that an act reads the outcome of its own request on any later view and a batch read in one
  millisecond keeps its order. A walk the server showed for the character (its first and last cells, its steps, its
  map); a refusal and the cell its coordinates name, x − y being the row and y plus half the row rounded down the
  column, which also places the character there (verified: the next walk on the map starts there, 776 of 776 on the
  owner's 142 connections of 3.7.14.18); the server's answer to the confirmation; and the client's own requests: its
  confirmation and its map information request are its echoes, its walk, cancel and map change the player's, since
  the game layer never sees the bot's frames. An arrival: the map named, the client's request, the information
  placing the character. A refusal after a walk shown means the walk is refused, confirmed or not (`main` D517). The
  cell is always the server's last word: a walk's last cell, a refusal's, a map's information. The last walk's end
  lives as long as the selection, whatever the map (`main` D260); the latches' rank goes on across a selection. A
  fight's walks and refusals are not the map's and are not latched.
- **Uses** (`game::latch::uses`, verified on the owner's captures of 3.7.14.18): the view latches the character's last use
  the server started (`InteractiveUsedEvent` naming it: its element, skill and duration, in tenths of a second), a use
  refused it (`InteractiveUseErrorEvent`, sent to it alone), and the end of the use it started
  (`InteractiveUseEndedEvent` naming that element after it), with the walks' ranks; the client's own
  `InteractiveUseRequest` is the player's hand, latched with its walks. Only the first end after the use counts, out
  of fights: the end names no actor, so two actors on one element at once would close the character's use early
  (inferred). Of 95,505 uses of the character that last, 95,501 ended, 27 more than half a second sooner or a second
  later than the server said (an end comes up to half a
  second before: durations rounded); a use of no duration, a door's, has no end (15,264). A fight's uses are not
  latched.
- **Dialogs and exchanges** (`game::latch::dialogs`, verified on the owner's captures of 3.7.14.18): the view latches, with
  the walks' ranks, a dialog with an NPC opened (its actor), the NPC's last question (its id and the replies offered,
  none at times), an action on an NPC refused, a dialog over (its kind: 1 an NPC's, 10 a zaap's, 11 the bank's), an
  exchange opened (the bank's storage, 15, as the banker's dialog ends; the guild's chest's, 21; another
  character's, 1) and one over. The client's own talk and reply are the player's hand; its request to leave is the
  player's while a dialog or an exchange is open, the client's own once the server ended it (`main` D81). Of 4,714
  questions and replies, every one came in an open dialog; of the client's requests to leave, 195 came in an open
  dialog or exchange and 2,558 after one ended, 181 of them, all of type 0, more than a second after: a window D3B does
  not see open yet, such as a zaap's list (inferred), so a player's leave there is not seen. A fight starting or a new
  map named ends what was open (inferred: a dialog or an exchange does not outlive them).
- **The client's reflexes and the calm gate** (`game::act::reflexes`, the lessons' "The client's reflexes"): the
  client answers what the server says within a window, each a line of data citing its measure: a walk shown is
  confirmed within the walk's predicted duration, one and a half times it and a second (`game::path::timing`, below),
  unless refused or a map named first; a map named is asked about
  within 1.3 s (D73), unless placed first; a map placed needs half a second to be drawn (D77). `calm(view, now)` names
  the first reflex still pending; in a fight the map's reflexes no longer hold. `act::Running` neither starts nor polls
  an act while the client is busy, so the act never moves on nor gives a request the view has made stale, and reads the
  view as it is once calm, a fight included; the player's own move since the act's last request ends the wait at once,
  interrupted. Once the act started, the wait counts against its deadline from its last request; before, 30 s at
  most, a reflex's window outlasting an act's deadline (the longest walk, about 56 steps of at most 204 ms run, confirmed within 18.2 s); so a client kept
  busy without end ends it with no answer naming the reflex; while it waits, the act says it awaits that reflex.
  Replayed on the owner's captures of 3.7.14.18: 19 of 274,154 confirmations (2026-12-01) and 525 of 185,731 map
  information requests (2026-11-30) came past their window.
- **How long a walk takes** (`game::path::timing`, the owner, 2026-12-01): the official 3.7 client's step durations,
  its `EntitySpeed` presets as a Dofus 3 project of the owner's quotes them (inferred: walking 480 ms along a diagonal,
  510 east or west, 425 north or south; running 136, 204, 120; running within 3 % of `main`'s 3.7.13.17 measure),
  walked under three steps and run from three (D69). Checked on the owner's captures (verified): of 274,154 walks of
  the character, the delay from the walk shown to the client's confirmation was at most 1.18 times the prediction at
  the 99th centile; walked walks took it (a median of 1.01 to 1.02), runs mostly less (0.87 to 0.89, mounted
  likely). A wait on a walk's arrival allows one and a half times the prediction and a second: the walk's deadline and
  the confirmation's reflex, a walk stuck found sooner than by `main`'s 1 s and 0.5 s a step.
- **The walk** (`game::act::walk`, the first real act): to the nearest of some cells of its map, going round the
  map's action cells unless one is asked (`main` D488), in two walks when it would end where the last walk shown ended
  (D260), a step aside and back when the server holds a walk (D89): the last walk the client never confirmed, or a
  refusal, which out of fights says the server may hold one (D464: a follower asked one change 213 times in 30 minutes,
  never stepping aside), until a walk shown and answered or the character placed lets it go; the step aside not onto
  the cell the last walk ended on, unless no other neighbour is left. Never a walk of no step. A confirmation is not
  told from the previous walk's by its delay (D464 rejected it: measured twice, a wrong guess would make every walk
  wait): the refusal that follows says it, and the step aside mends it. Each leg's request lists its turning points. It reads only what was heard since its request: a fight or
  the player's own move interrupts it; a map named refuses it as changed maps; a refusal refuses it, shown first or
  not, confirmed or not (D517); once the server answered the client's confirmation of the walk shown, it is on the
  leg's end and goes on, or ends elsewhere, a walk the server cut. Its deadline, from its family's table: each leg's
  predicted duration, one and a half times it and a second (`game::path::timing`); a walk never confirmed ends with no answer, the character on
  its last cell and the walk held.
- **The map change** (`game::act::change_map`): by a scroll, the walk to the nearest of the map's exit cells
  (`game::path::exits`, `main` D73: the walkable cells of the character's zone on the edge that the client marks as
  leaving it that way, or along a diagonal next to it on a corner only, and the transition's own cell; on the owner's
  142 connections of 3.7.14.18, 3,768 of the client's 4,109 scrolls left from such a cell, the transition's own cell
  not counted), then `MapChangeRequest` naming the transition's map; by a map action, the walk onto its cell, stepping
  off and back when standing on it. A map named on the way arrives as well (a map action's cell next to the edge). It
  is done once the character is placed on the map expected, and refused as elsewhere on another, which a journey reads
  to leave that way out (D74); a map action walked onto with no map named stayed. The server answers no change it
  refuses: no new map within 3 s of the request, or no placing within 10 s of the map named, ends it with no answer
  (D73); the map it leaves named again is no arrival, and a map no request can carry (beyond 32 bits) is refused
  before anything is sent.
- **Stale**: each part (map and around, life, pods, kamas) keeps the protocol's dropped count of its last refresh and
  is shown as stale while the connection has dropped more since. A protocol lost freezes the whole view, marked lost.

## What is around

- **Actors** (verified): `Actor.information` (field 3) holds a roleplay kind, a oneof: a player (its name), an NPC (its
  id), a monster group (its main monster and the others, each with its id, grade and level; their levels all match the
  client's monster grades). Any other member, set or not declared (two rare ones, likely tax collectors and prisms;
  never seen: a treasure hunt's NPC, a portal, a fighter), is shown as "other". No field holds another player's
  level. `MapActorShownEvent` adds or updates actors, `MapActorRemovedEvent` removes one (an unknown id changes
  nothing), `MapMovementEvent` moves one to its last cell (an unknown actor is ignored; another player's first cell
  is where it stood in 75% of walks, so others' cells are approximate until the next map information).
- **Elements** (verified): interactive elements (their interactive and skills, enabled or disabled) and stated
  elements (state 0 available, 2 being harvested, 1 harvested, the meanings inferred). Only those on the current map
  are kept (`on_current_map` false are the eight neighbouring maps'). An element's cell is in the map's data, by its
  id (all 411,781 found). `InteractiveElementUpdatedEvent` and `StatedElementUpdatedEvent` replace the known one of
  its id, and add one only when it says it is on the current map: updates do not say so reliably (verified: all
  71,882 stated updates, and 3,655 of 71,888 interactive ones, say they are not).
- **Every map information replaces what is around whole**, with or without a `MapCurrentEvent` before it: a
  profession's level-up sends the same map's information again (964 of 964).
- **Names**, the owner's choice (2026-11-12): players by their name, as the game shows them; monsters, NPCs and
  resources by their ids and levels. Their names come in a later feature that adds the client's monsters, NPCs and
  interactives tables to the game data (a later format; the skills came with format 3). Drawing the actors from
  their looks (`Actor.information` field 2, not read) was studied, then dropped by the owner on 2026-11-13: the
  client's sprites (about 6.4 GB of skeletons and skins) would take too much room.

## The paths

`game::path` finds the walks the acts send, pure functions of a map's data and of where the character stands, with no
I/O ([play.md](play.md)). Each fact is `inferred` from the C# version's measures on `main` unless said `verified`.

- **Measured against the client** (verified, `game::replay`, `D3B_CAPTURES` and `D3B_DATA`; the owner's ask of
  2026-12-01, paths better than `main`'s and never blocked): of the 16,088 walks the client asked on the owner's
  captures of 3.7.14.18, the cell path from the same start to the same end is quicker by the weights on 1,848 and as
  quick on 14,181, never slower; CI's replay holds it at none slower. The ground refuses 59 (0.37 %), onto cells the
  client's data marks neither walkable nor in a zone (flags 32 and 34) on a dozen maps, which the server walked: the
  cause is not found yet, held at 1 in 200 at most. Blockages `main` met and what closes each:
  the game workstream's study (`path-blockages`, notes of 2026-12-01).
- **The grid** (verified, study `map-walk`): 14 columns of 40 staggered rows, directions 0 (east) clockwise to 7; from
  an even row the diagonals are +14, +13, −15, −14, from an odd one +15, +14, −14, −13, east and west ±1, south and
  north ±28.
- **A step** reaches a cell walkable out of fights (`mov` set, `nonWalkableDuringRP` not), never passes between two
  obstacles (D68), and, on a map holding both moveZones, changes floor by at most 10 unless it goes along a stair, both
  cells of moveZone 1 (D86). The start may be an obstacle.
- **The quickest walk**, Dijkstra over the 560 cells to the nearest of several goals, steps weighed 3 east or west, 2
  north, south or diagonal (D68's 170, 110 and 113 ms; 3.7.13.17's 209, 126 and 141 keep the order). Never a walk of no
  step (D89: `AlreadyThere`); a goal that cannot be walked on is none (`NoWay`); a cell off the map is `NoSuchCell`.
- **Map action cells** move the character on a walk that only crosses them: a walk goes round them unless one is its
  goal, and crosses one only when no other way exists (D488).
- **Where the last walk ended**: the client did not follow most walks ending there (D260; 11 of 16 on 3.7.13.17). Another
  goal is taken when a walk round the action cells reaches one; else the walk goes in two, to its cell before the last
  then the last step, or a step aside first for a walk of one step, never onto an action cell.
- **The turns** a walk request carries: its start, each change of direction, its end with the direction it arrives in,
  each `direction << 12 | cell` (verified on 97,976 requests).
- **The world path**, over the world graph read once (`WorldPaths`): from the character's map and zone to any zone of
  the nearest of some maps, the fewest map changes, each costing the same (the C# version's `WorldPathfinder`), by
  Dijkstra. A hop is a scroll, a scroll with an action (it lands where the graph's edge leads, not on the map it asks
  for: verified, 924 of 924, study `map-change`), a map action or a door. Each way is taken by its first transition
  whose criterion is met (`game::path::criterion`, the owner's choice of 2026-12-01, `main` D71, strict): the client's
  syntax read once (codes, operators, `&` and `|` groups never mixed, a `#` group of cells, a context in brackets),
  answered met, unmet or unknown on what D3B knows of the character (`Facts::of(view)`: its level, the items its
  inventory holds, its professions' levels) and on the map the transition leaves; the codes answered are the level
  (`PL`), an object held (`PO`), a profession (`PJ`, `Pj`), the map, sub-area and area (`Pm`, `PB`, `Po`; the last two
  unknown to the graph's search, which knows maps only) and the cell (`PC`, met while a path is planned); every other
  code, operator or value unknown, and a text whose brackets do not balance unreadable, which closes the transition as
  unmet does. Of the graph of 3.7.14.18's 1,000
  transitions with a criterion, a character of level 200 holding nothing meets 38, which were all closed before,
  fails 178 and leaves 784 unknown (quests and achievements mostly). A map asked already reached is no hop; a place
  the graph lacks is `Unknown`; no way to the maps `OutOfReach`, which counts the ways the search met that criteria
  closed, so that the "no path" says why.

## In the app

Rebuilt in the new shell ([shell.md](shell.md)), the owner's choices of 2026-11-12 from mock-ups:

- **The Characters view** of the primary side bar (`src/characters/`): one row per game connection from its open
  to its close, its avatar (its breed's head for its sex, 28 px in a rounded square, else its initials), name, level,
  place or state, and a dot:
  green exploring, amber fighting, grey waiting or unread, red lost. Before a selection a row shows its connection's
  number. A row is marked while its character's tab is active. Under a line, the characters played whose client is
  closed (`docs/bot.md`, "Storage"), greyed, the most recently seen first, saying how long ago ("Seen 2 hr. ago",
  read again each minute); a right-click offers Open and Forget, Forget also in the command palette, a failure said
  in a notification (the owner's choices of 2026-11-14 from mock-up 8). Empty of both, the view says to start Dofus
  from Ankama's launcher.
- **An offline character's tab** (mock-up 8, variant D): its header, "Offline", and when and where it was last seen
  ("today at 11:40, in Astrub (5, -18)"), without a map or gauges; once the character plays again it becomes its live
  tab.
- **A character's tab**, layout "A": opened from its row, named after the character once known. On the left its
  state: who (its breed's head for its sex, 40 px in a rounded square, else its initials; its level, its breed's name
  in the interface's language, exploring or fighting; the owner's choice from mock-ups, 2026-11-13), where (area, sub-area, coordinates, cell), life (marked while it
  regenerates, until it is full), pods, experience, energy, action and movement points, kamas, what is around (players, monster
  groups, NPCs, and resources: every interactive element whose state is known, harvested or not), and a line when
  frames were dropped; on the right the character's map. A connection whose protocol is off says why; a lost one
  keeps its view, marked lost.
- **The protocol** of the character whose tab is active, in the panel's Protocol view under it
  ([protocol.md](protocol.md#the-inspector)), the owner's choice of 2026-11-13 over a tab inside the character's tab.
- **The character's map**, the owner's style "B" (2026-11-12): its 560 cells (14 columns over 40 staggered rows)
  from the game data's cells, read by `map_cells` when the map changes; only the walkable ground and the exits are
  drawn, as discreet diamonds. What stands on it is a dot: the character blue and ringed, players purple, monster
  groups amber, NPCs teal, resources green (darker once harvested), others grey, under a legend. It fills its column
  at the largest scale that fits and follows its size. In a fight it says positions are not read yet; without a map
  the data places, or a map the data lacks, it says so. The dots stay: drawing the actors' sprites was dropped
  (the owner, 2026-11-13).

The step-2 interface removed on 2026-11-12, for reference, was:

- **The characters** on the left, one entry per game connection, from its open to its close: before a selection it
  shows the connection's number and its protocol's state; a connection whose protocol is off (a build without pins,
  no build) stays listed with the reason, its view and its frames empty; one whose protocol is lost keeps its view
  as it was, marked lost. Then name, level, map, roleplay or
  fight, a life bar. The one chosen fills the workspace with two tabs, **View** and **Protocol**.
- **The view**: who and where (coordinates, sub-area, area, cell, roleplay or fight), life (estimated while it
  regenerates), pods, experience, kamas, energy, action and movement points, staleness; what is around grouped by
  kind; and the map.
- **The map**: its 560 cells drawn as diamonds, 14 columns over 40 staggered rows, from the game data: walkable,
  obstacle, blocking line of sight, map exits; resources, actors by kind (a letter and a colour) and the character.
- **The protocol**: see [protocol.md](protocol.md#the-inspector).

`CharacterChanged` carries a connection's whole view when it changed, at most five times a second, and `null` once it
closes; `map_cells` reads a map's cells from the game data. Both name the map only when the data's build is the
connection's, and so the event names the breed (`breedName`, in the five languages of the data) and gives its head's
file for the character's sex (`head`, a path in the data's folder, which the webview loads through the asset protocol,
its scope `$RESOURCE/data/**`).

## Tests

Unit tests per message on synthetic decoded messages, with an injected clock: the regeneration rounded down and capped,
no longer marked once full, ended by `LifeRegenEndEvent` and by a fight, characteristics during it, an interval of 0; a map information that
replaces whole, the same map again, against a differing `MapCurrentEvent`; an unknown actor removed or moved; an unknown
actor kind as "other"; a second selection, with characteristics before it; staleness. The game's capture replay
(`D3B_CAPTURES`) checks, by counts only: the life counted as each fight starts within one point of the fight's
`LifeRegenEndEvent`, the character's cell known after every map information, each of the character's walks starting on
its known cell in at least 99% of them, and at least 90% of the stated elements' updates out of fights naming an element
on the list; every refusal followed by a walk on the same map seeing it start on the cell the refusal names, and at
least 99% of the client's walk confirmations following a walk shown since the last: on 2026-11-30, over the owner's
142 connections of 3.7.14.18, 776 of 776 refusals and 270,932 of 270,933 confirmations. The walks and
arrivals: each latch, a batch's order (a walk shown, refused and confirmed at one instant stands on the refusal's
cell), every cell back from its coordinates, a fight's walks left out, the rank kept across a selection. The reflexes:
each window, its echo, its end, a reflex cancelled; the gate: a request held while the client confirms a walk, its
deadline from the send, an act started once calm and refused then, a fight and the player's move during the wait, a
client kept busy without end; the walk, on the fake game of messages: arrived, already there, held and stepped aside, held after a refusal and let go, the step
aside off the last walk's end,
in two legs where the last ended, shown, refused and confirmed in one batch, refused before shown, never confirmed,
a silent server, cut, a map named, the player, a fight, the refusals before sending, its deadline; the inventory: the list and its kamas, each change through the character, a change before the
list, a new selection, a stack without its item, a stack not held, a uid added again; the stale mark; the jobs: the lists, a gain of one, a level-up and its skills, one naming no
profession, a new selection, a gain or a level-up before the list, the stale mark; the replay's professions after the selection, each gain's, each level-up's; the uses: started, ended, another's,
another element's, an end before its use or after its first, refused, the client's own, a fight's, an end in a fight;
the dialogs: opened, asked, over, a question without replies, an action refused, the client's talk and reply, a leave
in a dialog, in the bank and after them, a new dialog, a new selection, the guild's chest and a trade; the replay's
dialog steps and leaves; the storages: the content, each change, one before the content, closed by the exchange's
end, a fight or a new map, the client's moves; the replay's stacks removed held; the texts: the last latched, an error, its rank after a request; the
alterations whole at each snapshot; a new selection; the replay's snapshots after the selection; the replay's uses ended within their time; the replay's changes of the stacks held, all of them; the map change:
by a scroll from afar and from the edge, by a map action and on its cell, a map named on the way, elsewhere, ignored,
never placed, stayed, the refusals before sending, a fight, a map action at the end of a long walk placed more than
10 s after its request, a walk refused on the way, a change answered by a walk's refusal, the player, the map it
leaves named again; the exit cells, each rule; the replay of the client's
scrolls from the exit cells (`D3B_DATA` too), at least 90%; the replay's windows, at least 99% of the echoes
within each. On 2026-11-12, over the owner's 54 connections: all 634 lives within a point, the character on all 66,166
maps, 90,632 of 91,224 walks from its cell, and 67,713 of 71,882 updates on a known element. Vitest: the store per
connection; a connection's state (lost, off, waiting, fighting, exploring); a place's name and the avatar's initials;
a row's head in place of its initials;
the Characters view (its empty line, a row by name, level and place or by connection, an unread protocol, the row
chosen, its tab opened); a character's tab (who and where, its breed named in the interface's language or its level alone, its breed's head or
its initials without one or when it fails to load, its gauges, what is around, its title, waiting, a protocol off, a
closed connection); the map's geometry (cells 0, 13, 14 and 559), the ground drawn, what stands on it in
drawing order, and its notices (a fight, no map, a map the data lacks). The paths: named tests of each rule above, and
property tests on maps generated from a seeded source, each walk checked step by step against the rules written again
from the map's data and its cost against a slow search (Bellman-Ford), the cells avoided, the turns giving the walk back,
and the walks split where the last ended. The world path: hand-written graphs (a scroll, a map action, a door, a scroll
with an action, the nearest of two maps, a criterion skipped, a criterion met followed and the ways closed counted, a
zone with no way out, an edge to no vertex, a place unknown) and the extractor's fixture graph. The criteria: each code
and operator, `&` and `|` groups and nested ones, a cell's group planned and on a cell, what D3B cannot read and does
not know, a context inside a group or before one, a bracket never closed, a negative value, spaces, a joint with nothing after
it, the facts from the view; the graph's criteria answered for a character of level 200
(`D3B_DATA`).
