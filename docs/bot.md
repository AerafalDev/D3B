# The bot

What the player tells the bot and how they see what it does (roadmap step 3), designed with the owner on 2026-11-12
and 2026-11-13 from mock-ups, then a clickable prototype in the real shell (local branch `prototype/step3-model`,
never merged). Its model is Unreal's: a **blueprint** is a class, a **character** an instance that runs one, and a
variable marked "set per character" is a setting each character sets for itself (ADR 0014). Nothing acts in the game
before step 4: step 3 delivers the model, its editor, its storage, and its runtime tested on captures; Play, what it
does now, its History and the debugger come with step 4's first actions.

```mermaid
flowchart LR
    given["D3B's blueprints (locked, in the app)"] -->|Duplicate| mine["my blueprints (Documents/D3B)"]
    given --> char["a character: its blueprint, its own values"]
    mine --> char
    zones["zones and routes, the game's sub-areas"] --> char
    char --> run["bot: the runtime, one flow per character"]
    live["game::Live: the observed state"] --> run
    run -->|"actions, from step 4"| act["travel, harvest, bank, fight"]
    run --> hist["History, 7 days"]
```

## The concepts

The six scenarios the owner chose (first launch; two characters, two zones; a goal; my own behaviour; understanding
what it does; a D3B update) need these and nothing else: no profile, activity, place or goal field.

- **Blueprint**: an event graph, functions and variables. D3B's own ship with the app, **locked**: automatic harvest,
  profession harvest (one blueprint, its profession set per character: the owner, 2026-11-14) and hunt, until v2's
  eight replace them ("The language, v2", D3B's blueprints); **Duplicate** makes one of mine, fully editable, noting "based on
  X vN": named "<name> (copie)" in the player's language, its texts taken from the interface since a given
  blueprint's are translations, its id made from its name (accents dropped, a number when taken by a blueprint or by
  any file of the folder, in any case); a copy of mine keeps what mine was based on (the owner, 2026-11-14). A given blueprint's new version reaches the characters that run it, their values kept; my copy stays as it is
  and says its original has a newer version (step 3's PR 23, the owner's choices of 2026-11-16): at start, each
  character running a given blueprint of a newer version than its file notes has its settings carried as when another
  blueprint is chosen, a value kept when the new version's setting of the same id accepts it (the old version's types
  are not shipped), and the values lost are said in a notice above its settings, live and offline, until the player
  closes it; a copy whose original is newer says "its original has a newer version, vN" in its tab's line and its
  Library hover, a blue arrow on its row, and offers nothing more yet (a compare may come later).
- **Character**: runs one blueprint, chosen in its tab, none until the player chooses one; another blueprint keeps
  the values of its settings of the same id and type and drops the others (the owner, 2026-11-16), and those out of
  their new bounds or equal to their new default. Its **settings** are the blueprint's variables marked "set per
  character" (Unreal's Instance Editable): the blueprint holds the default, the character its own value, marked when
  it differs and reset in one click. Two characters, two zones, one blueprint.
- **Variable**: a type (zone, route, percentage, number, items, bank, profession, yes or no…), a default, bounds, a help line, set
  per character or not, and a duration: one run, or **memory**, kept per character across sessions. A goal is a
  variable tested in the graph ("stop at 5,000 harvests").
- **Zone**: maps the bot goes through its own way. The game's **sub-areas are ready-made zones** (`sub-areas.json`
  lists their resources and monsters); a zone of mine is painted map by map or a whole sub-area at a time.
- **Route**: an order of passage only: anchor maps joined by the shortest way on the world graph (its scrolls, doors
  and map actions; zaaps join it with step 4's travel), as a loop, one way or a round trip. What is done on the way comes from the blueprint.
- **History**: what each character did, as episodes ("Bank · 3 min") with their reason.

## How a blueprint runs

As decided on 2026-11-12, on Unreal's event graph (ADR 0014):

- **One flow per character, one action at a time.** "On start" is the main flow. Another event (a fight starts, life
  below, pods above, every N minutes, the map changed, reconnected) interrupts it by **priority** (1 before 2) and by
  its **mode**: interrupt then resume (the default), wait for the current action (the whole action), interrupt and
  restart from the start, or in parallel for a graph that never acts; an event cuts a long action at its next inner
  step, not between nodes only (the owner, 2026-11-23, ADR 0020, below "The runtime"). A threshold fires once and re-arms past its reset value. "You took
  control" (step 4) is above everything, outside the graph.
- **Actions are goal-shaped**: an intent and a check on the observed state that says it is done ("on map X", "pods ≥
  80 %"), so an interrupted action resumes by running again. Each ends **Done** or **Failed** with its reason; a Failed
  left unlinked blocks the character with that reason.
- Unlike Unreal's, a **function** may hold actions that last (2026-11-12): moving to a bank is one.
- **Queries** are read when the node that uses them runs; the value used is kept for the debugger.
- **Events the game forces**, when the blueprint does not handle them, have a default: a fight is fought by the
  default AI from step 6 (before it, the run sends nothing, notifies and lets the player fight by hand), then the flow
  resumes; a death, a fight lost back at the save point, blocks the run unless the blueprint holds "a fight ended" or
  "died" (D3B's will, through "after a lost fight", once (26) runs them: the owner, 2026-11-23); an invitation is refused and a dialog
  the server opens is closed, each noted in the History (the owner, 2026-11-23).
- A setting changed while running applies at the next safe point, between nodes or a long action's inner steps, a
  long action reading its inputs again at each inner step (settled alone), and says so. The states: without
  blueprint, ready, running, paused, finished, blocked (with its reason), disconnected (listed greyed, its blueprint
  and values kept). A blueprint with a problem cannot run.

### The runtime

`bot::run` (step 3's (25), designed with the owner on 2026-11-16, ADR 0017) runs a blueprint for one character, a
node at a time, against the observed state, on a clock it is given. It knows no kind of node: each brings its own
behaviour, so v2's plug in without touching it. Nothing acts in the game before step 4, whose Play drives it.

```mermaid
flowchart LR
    file["a blueprint without problems"] -->|compiled| program["program: each output to its node, each input to its source"]
    program --> run["Run.advance(view, now)"]
    view["game::View, a snapshot"] --> run
    kinds["one Behaviour per kind"] --- run
    run --> out["state, trace of values, memory changed"]
```

- **Compiled**: a blueprint is compiled into a program, each flow output to the node it leads to and each value input
  to its wire, its typed value or its pin's default, so the file's schema stays out of the engine (v2.1's schema 2
  changes the compilation only). One with a problem is refused.
- **Advanced**: `Run::advance(view, now)` runs nodes until the flow waits on the clock or the observed state, ends or
  blocks; the clock is injected, so tests drive it. Step 4 drives it from one actor per character fed the view's
  snapshots (the owner, 2026-11-16: the engine alone in (25), the C# version's actor per character kept).
- **One behaviour per kind**, behind one trait in a registry by kind id: when the flow reaches its node it goes out of
  a pin, runs a chain and comes back (Sequence's outputs, a loop's body), waits, returns an exit, leaves the loop,
  finishes, pauses or blocks; a value node gives its output when read. Get, Set and Call are the engine's own.
- **An explicit stack**, no async: a frame per call (its locals, its nodes' counters, its outputs) and per chain, which
  comes back to the node that ran it when its flow ends; Leave the loop unwinds to the nearest loop. A waiting run is
  its stack, so an interrupted flow keeps its place, its loops' counters and its calls.
- **Values are pulled** when the node that uses them runs, through their wires, each computed once for that node
  however many inputs read it; each value used goes to a bounded trace (its node, pin, value and time, the last
  1,000) for the debugger.
- **Variables**: a run's from their defaults, a setting from the character's own value; memory is given at the start
  and its changes handed back, to be saved in the character's file under `memory` at safe points (the owner,
  2026-11-16; from step 4's wiring, the file's schema 3), kept on another blueprint for the same id and type, as a
  setting.
- **An action before its step** waits for its check on the observed state (the owner, 2026-11-16): the player doing it
  by hand completes it, and step 4 only adds the doing; a check on what D3B does not observe yet fails "D3B does not
  see this before step N", its reason the id `unseen_before_step_<N>` the interface words (settled alone). Go to a zone
  is done on a map of the zone; Harvest until and Hunt until once the pods reach their share, their harvests' count
  not given before step 4's harvest (R6 of `docs/play.md`, its first slice; a node reading it blocks); Go to the bank on the bank's
  map, the nearest one failing until step 4's bank (R9, with R7's NPC tables); Deposit all but failing until then.
  **What a deposit sends** is one inventory policy (`bot/run/kinds/actions/inventory.rs`, B11, the owner, 2026-11-30),
  shared later by the chests, the exchanges and the transfers: what is worn and every piece of equipment stay, whatever
  the blueprint keeps (no setting guards safety; the C# version's D592); quest items, items bound to the character and
  items the data does not know are never sent (its D568); the items kept stay; the rest goes. A deposit is judged by
  the pods after it, not by the bank's answers, its silence, refusal and a full bank three outcomes; a character that
  would still be over its threshold after depositing all it may blocks before it walks to the bank, saying so,
  once the data gives the items' weights (format 7); until then the walk goes ahead.
  **Progress toward a goal** (B7, the owner, 2026-11-30): an action with a goal that has not come closer to it for
  15 minutes fails "no progress for 15 min" (`no_progress_for_15_min`), which blocks the run unless its Failed is
  wired; ADR 0022's watchdog sees a run that sends nothing, this one a run that sends without getting anywhere (the C#
  version toured a mine 58 times without a harvest, its D488). Harvest until and Hunt until come closer as the pods
  carried rise above the best seen; a map change alone is never progress. The flow coming in again (after a pause or an
  interruption) and a fight count again from 0, a fight's time never counting. Only the actions' goals are judged,
  never a blueprint turning round on purpose. Wait counts its duration from when the flow came in, Wait for
  life waits for the life's share, read each second since it rises with no message; Notify's texts wait in the run, the last 100, for step 4's History. The queries
  read the view when used, one not seen yet (no life read since the connection opened) blocking with what is missing.
- **What it knows beyond the view** (whether a map is in a zone, a profession's resources) it asks of a `Knows` that
  step 4's actor answers from the game data and `storage`'s zones; unknown, an action waits and a query blocks.
- **It blocks**, with the reason and the node, on an unlinked Failed outside any Retry's try (from (v2.3), one inside
  starts the next try), a death (the character's fights lost rising:
  the forced default; "died" or "a fight ended" held by the blueprint is (26)'s), 10,000 nodes in a row without waiting ("runs
  without pause"), more than 64 calls at work one inside the other, a value that cannot be computed (on the node
  that computes it), or a Set out of its variable's bounds, which memory would lose at the next run (settled alone). Its states are ready, running, paused,
  finished and blocked; without blueprint and disconnected are the character's: no view holds the run, and the node
  at work runs again once the character is back, as actions are goal-shaped. A Wait counts the clock's time (settled
  alone).
- **(26)'s seam**: a stack of flows, one today; an event pushes its own, and when it ends the flow under it enters its
  node at work again; Restart empties the main flow; a safe point is the moment between two nodes, or between two
  inner steps of a long action (ADR 0020, below). The other events
  compile as starts nothing runs before (26), so D3B's blueprints run now; a death is a fight lost since the run first
  saw the character, those lost before it not counting, and counted again from 0 after a new connection or
  selection. Away, a run waits on nothing; finished, paused or blocked, it asks to be woken by nothing.
- **An event cuts a long action at its next inner step** (the owner, 2026-11-23, ADR 0020), so that nothing is left
  half done in the game and no event waits out a tour. An **inner step** is one gesture the game holds until it says
  it ended: a walk on the map (its arrival), a map change (the new map), a use of an element (its end, about 3 s for a
  harvest), a teleport (the arrival), a dialog or an exchange the action opened (closed by it). Each long action's:
  - **Harvest until** and **Harvest this map**: the use or the walk to the next element at work, or the tour's map
    change; the regrowth learned, the tour's place and the count are kept;
  - **Hunt until** and **Attack a group**: the walk to a group or the map change; a fight is never cut, the events
    waiting for its end;
  - **the travels** (Go to a zone, a map, the bank; Follow a route; a zaap, the haven bag, a door, an NPC's way): the
    current map change or teleport, a dialog given its replies to its end and left (settled alone);
  - **the bank** (Deposit all but, Withdraw, the chests): once the window is open, the exchange to its end and the
    window closed;
  - **Wait**, **Wait until** and **Wait for life** are cut at once, acting on nothing, and counted again as before
    (settled alone).
- **The four modes** then: **interrupt then resume** runs the event's flow after the inner step, then the action runs
  again from where it was, its progress kept in its node's slot (as it is goal-shaped, it checks what is already done);
  **wait for the current action** waits for the whole action, Done or Failed, then runs the event's flow before the
  next node; **interrupt and restart** cuts at the inner step, runs the event's flow, then starts the main flow from
  its On start (a node's memory kept, (v2.3)); **parallel** runs at once beside the flow at work, cutting nothing, and
  an action or a wait in its flow is a problem, a new one (settled alone: it never acts).
- **Several events** (the owner's choices of 2026-11-23): a priority from 1 to 8; events of one priority firing
  together run in the order of the event graph's nodes, top to bottom (the declaration order; settled alone); only a
  strictly higher priority cuts a flow at work, an event's flow too, so the stack holds at most nine flows; another
  event of the same or a lower priority is kept pending, once, and runs when the flows above it end, those of one
  priority in that order; the same event firing again while its own flow runs is ignored (a threshold re-arms anyway).
- **A fight and a death cut everything**, at once, since the game forces them: "A fight starts" runs its flow as the
  fight begins, its mode fixed, its nodes only those that do not act on the map (Notify, Set, Fight with's choice of a
  fight blueprint; settled alone); "Died" runs once the character is back at its save point. **In a fight** the
  character's other events wait for its end, each pending once: before step 6 the run sends nothing there, notifies
  and lets the player fight by hand, the action resuming after; from step 6 the fight's own events (placement, On my
  turn, a turn began, a fighter died, a challenge proposed) run inside it, in the fight's blueprint (step 6's design).
- **A timer missed** while paused, away or fighting fires once on return, if it returns within its period: an At
  less than an hour after its time, an Every less than its duration after it was due; later, it is skipped and the next
  fires on time (the owner, 2026-11-23: a pause from 22:00 to 10:00 never logs off at 10:00). Events triggering each
  other with no wait are caught by the 10,000-node guard, counted across flows: Trigger at once does not wait.
- **Every wait on the game has a deadline** (the owner, 2026-11-23, ADR 0022): a walk's arrival, a map change, a use's
  end, a dialog or the bank opening, the server's answer each end in ADR 0021's outcomes, done, refused (the server's
  reason), no answer (what was awaited, how long) or interrupted (a fight, the player moving, the connection closed),
  its deadline from ADR 0021's one table; the action makes them Done or Failed with their reason. **One watchdog per run**: running, if D3B sends nothing to
  the game for **10 minutes**, the run turns blocked, "nothing sent for 10 min", with its node, inner step and what it
  waited for, so that no run reaches the server's idle kick at about 30 minutes (the C# version's D464, D481, D484,
  D488, D490). The graph's own waits count too, on purpose: a Wait of 10 minutes or more, and a Wait until whose
  longest wait is 10 minutes or more or none, and Wait for life, say so beside their node in the editor, a hint, not
  the rule (a long regrowth waited inside Harvest until may block too); a night pause logs off. Paused, finished,
  blocked or away, a run has no watchdog; before step 6, a run entering a fight sends nothing, notifies, the player
  fights by hand and the action resumes after, the watchdog's clock starting again at the fight's end.
- **One actor per character** (step 4's R1, `bot/run/actor/`): a Tokio task holding the character's one run, fed the
  player's Play, Pause and Stop and the game's views, ticking at the run's wake or the watchdog's, and telling each
  change of its status (stopped, running, waiting away or in a fight, paused, finished, blocked with its reason).
  Play resumes a paused run, or starts a fresh one when none is under way; a run under way or paused keeps its copy
  of the blueprint and the settings until Stop (the owner, 2026-11-30), and Play needs a blueprint chosen for the
  character. Away (no view) the watchdog stops and counts again from the return.
- **The tab talks to the actors** (R1b, `ipc/bot/run.rs`): `play_character`, `pause_character`, `stop_character` and
  `character_runs` by the character's file name, and `RunChanged` at each change. An actor lives as long as the app,
  made at its character's first view or Play: a reconnection on any connection takes its run back, and another
  character chosen on a connection leaves the first one away, unless another connection holds it. Play reads the
  blueprint only to start a run, never to resume one under way or paused; it then refuses a character with no
  blueprint, or one whose blueprint has problems, each typed. Pause and Stop on a character never played do nothing. Until R3 a run knows nothing of the game data and the zones (the owner,
  2026-11-30): an action asking waits, a query blocks.
- **A run's memory is kept** (the owner, 2026-12-01): the memory variables of each blueprint a character ran live in
  `runs/<server>-<id>.json`, the bot's own file beside the character's, by blueprint, so that going back to a
  blueprint finds its values again. Play starts a run with them; each change is written within 5 seconds, the last
  value of a burst only, by a writer of its own; a few seconds of it may be lost when the app quits. A runs' file that
  does not read keeps Play from starting, with why, and is never written over.
- **The tab's controls** (R2, `src/run/`; the owner's mock-up of 2026-12-01, variant A): Play, Pause and Stop at the
  right of a character's tab, live or offline, as VS Code's run actions; Play with no blueprint chosen says "Choose a
  blueprint to play" and does nothing. Under the character's name, one line says what the run does: stopped with its
  blueprint, running, waiting (disconnected, or a fight played by hand), paused, finished and still connected, or
  blocked with its reason; green running, amber waiting, red blocked. The Characters view marks each running,
  waiting or blocked character with a dot of the same colour. A refused command is said in a notification.
- **The status line is a contract** (B9, the owner's mock-up of 2026-12-01, `docs/lessons.md`): while a run is at
  work, a second line under the first says the node at work by its sentence, as its blueprint's graph says it, since
  when, and until when at the latest it waits; the first names the blueprint the run keeps its copy of. The actor
  tells the node with each status, its time starting again when the flow reaches another node, at Play after a pause,
  and after an absence or a fight. B9 goes on with the History, a view of the panel kept 7 days on disk (B9b), and a
  bug report saved to a file with its last 24 hours (B9c).
- **The History** (B9b; the owner, 2026-12-01, as `main`'s D504): every change of a character's run (its state, the
  node where it stops, the blueprint it keeps its copy of) and every text its Notify nodes tell is an entry, told to
  the webview (`HistoryAdded`, the entries of one moment in one event) and appended by a writer of its own to
  `journal/<server>-<id>/<YYYY-MM-DD>.jsonl`, one JSON line each; the journals keep 7 days and 250 MB in all, pruned at
  start and each hour on a deadline of their own, the oldest days first.
  `character_history` reads the last 24 hours back; a line cut by a crash, or of a kind this version does not know, is
  left out. The acts' outcomes join them from R3.
- **The History view** (B9b; the owner, 2026-12-01), a view of the panel offered without Advanced tools
  (`src/run/history/`): the History of the active tab's character, or of the one picked in its header while that tab
  stays active, as a log, the oldest first, following its end until the player scrolls up; each entry its time, then
  the run's line in its colour and the node it went to, or a Notify's text. Read from the journal the first time a
  character is shown, then what the back end tells is added (what both hold once), the last 2,000 kept; a journal not
  read says why, with Try again. A click on a run's status line shows its character's History; a palette command waits
  for areas to contribute commands (ADR 0029 has the shell name none). The status line names the blueprint the run keeps its copy of from `RunChanged`, while
  paused or waiting too, and the character's choice only after Stop.
- **A bug report** (B9c; the owner, 2026-12-01, after `main`'s D410 and D504): the History's header saves the shown
  character's report where the player chooses in the system's save dialog (`ipc/bot/report.rs`), and says where in a
  notification; the player hands it to the maintainers on Discord. It is one `.d3breport` file, a versioned JSON
  (`format` 1): when, the app's version, the system and its architecture, the game data's build, the character by its
  number and never its name, its History of the last 24 hours, and the blueprint it plays with its settings and its
  memory. That blueprint is the copy the run keeps until Stop, under way, paused, finished or blocked, kept by Play
  for the report, which the player may have edited since (`keptByRun`); else the one it runs as its files hold it;
  none when none is chosen or it is gone, the History being what a report cannot go without. A name typed without
  `.d3breport` that names a file already there is refused, the dialog having asked nothing. A zip comes with the cleaned capture, which the game
  workstream brings (`main`'s D410, D423); the player's own message comes with a direct send (D411).
- **A finished or blocked run notifies** (R2b; B6): the front end, hearing a run turn finished or blocked from
  another state, shows a system notification naming the character, its body the run's line, whether D3B is in front
  or not; never for a pause, nor for a state read at start. View's "Notify when a run finishes or blocks", saved in
  `settings.json` and on by default, turns it off.
- **A finished or blocked run keeps the connection** (ADR 0032; B6, the owner, 2026-11-30): it sends nothing more, its
  status line gives the state and the reason, and the app sends a **system notification**, for blocked and finished
  alike, never for a pause (the player's own or "you took over"); an app setting turns it off. A blocked run stays
  blocked when the character comes back after the server's idle kick, waiting for Play with its reason; a bounded
  restart (the C# version's D519) is decided apart.
- **Calm, at Play as at Stop** (B8, the owner, 2026-11-30): one routine brings the character back to calm, the list of
  busy states complete, each with its way out and its test. At **Stop**, D3B closes what it opened (the bank, an NPC's
  dialog, an exchange) and lets the walk at work end, then stops, so no window is left for the next Play (the C#
  version lost 61 to 65 s on one, its D573). At **Play** on a character the player keeps busy (a bank, a dialog or an
  exchange of their own), Play means "D3B's turn": it closes it, the status line saying so, and the run's first request
  leaves within 5 s. At Play **in a fight**, before step 6, the run is running but sends nothing, its line saying the
  fight is the player's, and starts at the fight's end, as a fight met on the way (ADR 0020).
- **On the owner's captures** (2026-11-16, the 54 game connections of 3.7.13.17): a blueprint waiting for full life,
  then a minute, then reading its life and looping ran on each of the 49 characters chosen, 6,900 turns, blocked
  only by the 6 deaths, each at its fight's end, and never "runs without pause".

## The language, v2

After measuring the editable graph, the owner asked on 2026-11-16 for blueprints "much more complete", able to do
much more, and "as practical as a Lua script and as complete" (the reference bots' Lua API and 58 profession scripts,
read for ideas only: `lua-reference-analysis.md` in the sessions' notes). v2, designed that day from a mock-up of the
catalogue and of the Summary (ADR 0016), keeps the model above and gives the player a real language: loops, many-way
branches, conditions and arithmetic, typed expressions, level ranges, lists, timers, events of their own and of any
condition, more of the game read, the actions of steps 4 to 7, and richer functions and routes. It goes from 25 kinds
to about 130; the whole catalogue, each node with the slice that codes it, is below ("The catalogue, complete").

```mermaid
flowchart LR
    ev["events: game, timers, 'when … becomes true', mine"] --> flow["flow: if, switch, sequence, loops, waits"]
    flow --> act["actions, Done or Failed (steps 4 to 7)"]
    val["values: compare, logic, math, random, text, lists, expressions, ranges"] --> flow
    q["queries over game::Live"] --> val
    var["variables: run, memory, setting, local"] <--> flow
    fn["functions: exits, pure, locals"] --- flow
```

- **Values are compact nodes**, as Unreal's: `=`, `≠`, `<`, `≤`,
  `>`, `≥`, between; AND, OR, NOT, Choose (a value if true, another if not); `+`, `−`, `×`, `÷` (whole), remainder,
  min, max, clamp, "… % of …"; a random number between two bounds, "true N % of the time" and a random element of a
  list (the owner, 2026-11-16: randomness is the player's to use); Text, a template whose `{holes}` are inputs of any
  type, and Join; N minutes and N seconds; a list made of its inputs, its length, contains, element n° (from 1),
  first, position of. They have no flow and are read when the node that uses them runs, the value kept for the
  debugger; v1's "at least" becomes `≥`.
- **Expression**, beside them (the owner, 2026-11-16, for Lua's one line): a value node holding a typed formula,
  `pods_percent >= 80 and job_level(bûcheron) < 100`, over the queries, the variables and the values' operators,
  parsed and checked by Rust (its type, each name, each argument), with completion as it is typed; it reads and never
  acts, and the Summary shows it as written. A name it does not know is a problem, as a wire would be.
- **Ranges** (the scripts' tables by level): a type "from level N: a value" of any type (a zone, a route, a number…),
  edited as a sorted table, gaps and overlaps marked, pasted from text; "According to the range of …" gives the value
  of the row a number reaches, or follows that row's output. "Equip the best I carry for my level" (below) needs no
  table.
- **Types**: v1's (yes or no, number, percentage, text, zone, route, bank, items, profession) and a **map** (a map's
  id, picked on the World), one **item**, a **duration** (whole seconds, typed "1 min 30") and a **time** of day
  ("23:00"), an **NPC**. Any type has its **list** (a list of zones, of maps, of numbers…), its pin a square. A generic pin, a
  **wildcard**, takes the type of its first wire or value, and every wildcard of a node the same one: one `=`, one
  Switch, one For each for every type. The node notes that type (the owner, 2026-11-17, as Unreal keeps its pins'
  types), since a value alone does not say it (`5` is a number, a duration, a map…): one truth for the editor, the
  Summary and the runtime. A percentage feeds a number, any value a Text's hole; numbers, percentages,
  durations and times are compared. v1's Items stays the selection actions take ("all", "none", these items); a list of
  items feeds it, and For each takes lists only.
- **Flow**: v1's If, Wait (now a duration), Wait for life and Finish; Sequence (its outputs one after another, "+" adds
  one); Switch on a value (an output per case, typed in the node, and Otherwise); Repeat N times (its index), While,
  For each element of a list (the element, its index), each with its body and Completed, and Leave the loop; Do once
  and Do N times (each re-armed by its Reset input); Alternate (A, then B, then A); Wait until a condition, with an
  optional longest wait (Then, or Too long); Retry an action up to N times, then Failed; Pick from a list, in turn,
  the least recently picked or at random (its memory per node, for the run; (v2.3) below merges Do once into Do N
  times and keeps one mode of Pick); Trigger an event of mine, now or after a duration, and Cancel its timer (with (26));
  Block with a reason; Pause and notify (the player resumes it, from step 4). Gate, MultiGate and Unreal's rarer
  nodes stay out: a bot hardly uses them (the owner, 2026-11-16).
- **Variables**: a duration of one run, or **memory** per character; set per character or not; and **local** to a
  function, gone at its return. Beside Get and Set: Add N to, Reset to its default, and a list's Add, Remove and Empty.
- **Events**: v1's six; **When … becomes true**, on any condition built of values and queries, with a priority and a
  mode, firing as it turns true and re-armed when it turns false or, through its optional "Re-arm when" input, when
  that turns true (hysteresis, as Life below); **Every** a duration; **At** a time of day; the map changed (its map and
  sub-area); a fight ended (won or not, from the fight end's results, the pin
  that the death needs too, `artifacts/studies/death.md`); a level gained; reconnected (step 4); an item obtained and a profession's
  level reached (after the inventory's and the professions' studies, step 5). **Events of mine**, declared in My Blueprint with their inputs, each a node of the event graph with
  its priority and mode, are fired by Trigger, at once or by a timer; a timer lasts for the run. Life below and Pods
  above stay, ready-made.
- **Queries over `game::Live`**: v1's life %, pods %, level and a profession's resources; life, its maximum, pods and
  their maximum, kamas, energy, the level's experience %, the current map, its sub-area, whether in a zone, its X and
  Y, whether in a fight, the monster groups on the map (up to a level), the resources harvestable here, the time and
  how long the run has lasted; the run's own counts (harvests, fights won and lost, kamas earned), which the runtime
  keeps. What D3B does not observe yet is listed and marked, studied and pinned at the step that reads it (the
  owner, 2026-11-16): whether in the haven bag and the zaaps known at step 4; an item's quantity in the inventory, what
  is equipped and a profession's level and experience at step 5 (with the bank's content); the quests at step 7.
- **Actions**, each Done or Failed with its reason, marked with their step, each studied before it is done: go to a
  zone, to a map, follow a route N laps; go to the haven bag, take a zaap to a map, save a zaap, go through a door or
  use an interactive element (its skill), talk to an NPC and give its replies in order, leave the dialog (step 4, an
  **NPC** a type); harvest until, go to the nearest bank and deposit all but (step 4's first slice, `docs/play.md`);
  harvest this map, a bank on a map, withdraw, deposit to the haven bag's chest, use an item, open the resource bags, equip the best I carry for my level, equip an item or a preset,
  set the game's own "experience received" (step 5); hunt until, attack a group (its levels), fight (the class's profile or a
  fight blueprint; won is Done), leave the fight (step 6); craft N of an item, sell items at the auction house (step 7); notify,
  and note in the History (step 4); destroy items (step 5); switch to another blueprint (step 4, the owner,
  2026-11-16): the character's file then names it, its settings carried as when the tab chooses one, and it starts
  from its On start. Choosing a fight's challenges' bonus comes with step 6 (the catalogue, below).
- **The fight AI's direction** (the owner, 2026-11-16, from the reference scripts' fight rules), designed at step 6
  with the fight's state, the spells and the effects: a **fight profile** is a value edited as an ordered list of
  rules (a spell, a target, a cell, typed conditions, how often it repeats, whether to move to cast), the first
  that holds is played and the list read again until none does; D3B ships one per class, shareable, and **the
  default AI is the character's class profile**; for advanced players, an event "On my turn" overrides it, in a
  fight blueprint (the owner, 2026-11-23, the catalogue's fight family below). The fight profile (a type) and "On my turn" (an event) are marked step 6 until then.
- **Routes** ((21), the owner, 2026-11-16): an anchor may hold an action (harvest, fight, nothing, or call a function
  of mine) and a forced exit (a door, a cell) where the world graph is not enough; Follow the route resumes from the
  map the character is on, as the scripts' "on map X, do Y"; a route is recorded while playing (the relay observes the
  maps crossed and makes them its anchors), and pasted or copied as text (`5,-18 left; 4,-18 …`, or maps' ids).
  An anchor holds its map's id, shown by its coordinates, since a building's inside and its street share them (pasted
  coordinates that two maps share take the one the world map draws, and say so); a
  forced exit's cell is picked on the map.
- No library of functions shared between blueprints: functions and per-character settings already cover the
  scripts' copies.
- **Functions** gain **named exits** beside Done and Failed ("Full", "Empty"), each a flow output of their call;
  **locals**; and the **pure** function, which computes values without flow, actions or waits, its call a value node.
  No macros: a function already holds actions that last.
- **Practical, intuitive, complete** (the owner, 2026-11-16), the bar of every kind: few kinds, each well named and
  running as it is dropped, from its defaults (an input no default can fill, a zone, a map, an NPC, an item, stays
  required, its problem saying what to choose); a node shows its main inputs in its sentence and folds the others
  under "Advanced" (a longest wait, a re-arm, a group's levels), unfolded as soon as one is wired or changed, as
  Unreal's advanced pins; data editors (routes, ranges, item lists) rather than long chains of nodes. The **picker
  groups by intent** (the owner, 2026-11-16): Move, Harvest, Bank and items, Fight, Wait and repeat, Conditions and
  calculations, Lists, then My variables, My functions, My events; "Often here" first by context, extended to v2's
  kinds; its search finds synonyms too ("boucle" finds While and For each). A node keeps its family's colour.
- **D3B's blueprints** (the owner, 2026-11-16), all configurable, all running as given with no setting changed:
  **Récolte** (every profession's resources the character can take, the Base ones such as wells left out as in the
  C# version), **Combat** (monsters for experience and loot), one per profession, **Mineur**, **Paysan**,
  **Alchimiste**, **Pêcheur**, **Bûcheron**, and **Chasseur**, the profession (job 41: fights with a hunting weapon
  for meat, after its study). This reverses 2026-11-14's one profession blueprint, its profession a setting. Where
  they go is, by default, **ranges computed from the data** as the app runs, never written in the blueprints'
  committed files: a resource's worth halved every 20 levels below its profession's, a monster's below the
  character's, nothing above, Combat's sub-areas holding at least 10 maps of the world map (no dungeon), the row of
  the level read again each tour (how, below: "The ranges computed from the data"); the monsters' levels and drops
  come from the extractor's **format 5** (the owner, 2026-11-16). A setting replaces them
  by ranges, a zone or a route of mine. Five or six settings show, those changed often: where, the pods' threshold,
  the bank (the nearest, a map, or the haven bag's chest) and the items kept, fighting on the way, the goal (a
  profession's or the character's level, a number of harvests or fights); the others fold under "Advanced",
  unfolded when one differs from its default (the owner, 2026-11-16; the C# version reached 24 and hid half): the
  order a map's resources are taken in, the rotation, the zaaps, food, the life to wait for, what follows a lost
  fight, the monsters chosen or left out, equipping the best carried for the level (on) or a named preset, an
  optional night pause (logging off, the owner, 2026-11-23), restocking (N of an item kept on the character, taken
  back from the bank after a deposit, step 5), the guild's chest as a bank (opted in), the resource bags opened (on),
  what follows a won fight or an aggression (resume), from step 6 the challenges' bonus and the easy challenges (the
  owner's choices of 2026-11-23, from the C# version's settings), items to destroy now and then to free pods (step 5, none by default; destroying cannot be undone, which
  the setting says, and the History notes each), and from step 6 the fight profile, the class's by default. Every
  resource of the profession is taken where the character is (only the place follows its level). Récolte and the five
  harvest professions also take their resources on every map crossed on the way to their place, back from the bank or
  from one range to the next, once per map and tour, never on the way to the bank (the owner, 2026-11-18, after a
  player's report on the C# version: its D439). Combat attacks every group its size and the monsters left out allow, no bound of level by
  default, one optional under "Advanced" (the C# version's D387: the zone chosen for the level bounds the risk).
- **The ranges computed from the data** (`bot::places`, (v2.10)'s second PR, done in code; the owner's choices of
  2026-11-17): a table by level, from 1 to 200, rows "from level N to M: these sub-areas", consecutive levels of the
  same sub-areas in one row, as a player's ranges of a list of zones are written, so that the player can read them
  and start from them. Each row holds the sub-areas worth most, the richest first, then (settled alone) the one whose
  level is nearest the row's, then by id: at most 10, each worth at least a quarter of the richest (the C# version's
  rotation, D391). A
  profession's table follows its level: each resource of that profession a sub-area lists counts once, worth 1 at the
  profession's level, halved every 20 levels below, smoothly, nothing above (the data says which resources a sub-area
  holds, not on how many maps: the maps come with the graphics learned, step 5). Combat's follows the character's:
  each monster a sub-area lists counts once, whole when one of its grades reaches the level, nothing when even its
  lowest is above, else halved every 20 levels below from its highest grade (the C# version's D166 and D245), in the
  sub-areas not above the level drawing at least 10 maps on a world map, else, at a level where none holds a monster
  worth fighting, those drawing at least one. A sub-area of no map that the world graph reaches on a world map is
  never taken: on 3.7.13.17 they are dungeons, a mine of one resource ("Mine", 778), the tutorial and a convention's
  test zone listing 85 resources, which topped every profession from level 100. As the bot plays, a sub-area above
  the character's level, or closed to a basic account when its account is not subscribed, is left out (`fits`), and when none of its row is left, the rows below are read until one holds a sub-area it
  may enter (`reachable`; the owner, 2026-11-17: a level-20 lumberjack of 100 harvests rather than nothing).
  Measured on 3.7.13.17's data: every level from 1 to 200 has a row, Combat in 126 rows, from the Route des âmes of
  Incarnam at levels 1 to 4 (no sub-area of 10 maps shown holds a monster there) to Osavane at 200; the five
  professions in 34 to 53 rows, a lumberjack of 100 first to the Bois de Litneg as the C# version measured at 80, a
  miner of 1 to 5 to the Souterrains, whose maps the C# version found isolated (D264): the tours of step 5 leave
  those out. All six tables in under 20 ms.
- **What the C# version measured**, carried into the actions of steps 5 and 6, its values starting points to measure
  again (the owner, 2026-11-16): the **rotation** over the N richest sub-areas of the level, the one left longest ago
  first (D391, D392); **regrowth learned** by skill while playing, a tour waiting on the longest seen and stopping on
  the way at a resource offered (D145); **losses and banks made safe**: after a loss, wait for the life to resume
  at, three losses in a row stop, a bank tried three times and still full stops with the reason (D198, D405);
  **interiors**: a house entered only when known to hold what the level can take, mines kept reachable, Combat out
  of interiors but dungeons (D388, D416, D417). Its notes: `csharp-settings-for-v2.md` in the sessions' notes.
- **Kept out**: anything about other players (counting them, fleeing them, answering them; a whisper received is only
  a notification, 2026-11-23), aggressing them, and what `CLAUDE.md`'s "Never" lists.

At run time ((25) and (26)): a loop's body ends where its flow does (an output wired to nothing) and the loop goes on;
Leave the loop goes to its Completed; Sequence runs its next output when the previous one ends. **10,000 nodes in a
row without the flow waiting** on the clock or on the observed state block the character, "runs without pause", on the
node (the owner, 2026-11-16): an action already done, a Notify or a Wait of 0 s does not count as waiting. A When's condition and a Wait until's are read again at each change of the observed state and each
second; Every and At follow the clock, At once a day. An interrupted flow keeps its place, its loops' counters and its
calls, so "interrupt then resume" runs the action cut again inside its loop. A random value is drawn when its node is
read and shown by the debugger; reversed bounds are swapped. A value that cannot be computed (÷ or remainder by 0,
an element out of its list, the first of an empty list) blocks the character with the reason and the node, as an
unlinked Failed does. Times are the computer's local time; "between 23:00 and 08:00" goes past midnight. Memory variables, lists too, are saved in the character's file at safe points.

The **Summary** reads a loop's or a Sequence's body as sub-steps ("1.1", "1.1.1") with Completed after them, a Switch
as one line per case ("Bûcheron → 2.1", "Sinon → 2.4"), Trigger as "Déclencher « Zone vide »" or "Dans 10 min, …"; a
section per event of mine by priority beside the game's; values are read in place in the sentence that uses them
("Tant que récoltes < objectif"), never as steps.

In the file (`bot::json`, **schema 2**, its shape settled alone in (v2.1), done in code): a map, an item
and an NPC are the game's ids (`191104002`, `289`, `774`), a duration its whole seconds (`90`), a time `"HH:MM"` from
`"00:00"` to `"23:59"`; a variable, a parameter or a local holds `"list": true` for a list, an array of its values,
and `"ranges": true` for ranges, rows `{"from": 1, "to": 49, "value": …}` with both ends included, in any order, each
row's value one or, with `"list"`, a list; two rows a level reaches at once are a problem, a gap none (the runtime says
what a level in no row does). A wildcard's type is the node's `options.type` (`{"type": "zone"}`), set by the editor's
first wire to one of its wildcards, of the wildcard's shape (a list into a list's), and dropped with its last wire or
value, a variable's change or deletion included; a first value on a wildcard of a node with no type is typed as a
type the editor gives with it (from (v2.2)), which the node notes; two wildcards are never wired to each other, and a
list of items feeds the items actions take, a list never one value. Bounds hold for a single number or percentage
only. A node's own pins (Sequence's outputs, Switch's cases, Text's
holes, a list's inputs) and the event, variable or exit it names are its `options`, every one defined in schema 2 even
where its kind comes later, so that a kind added never changes the file's shape (step 2 of (v2.1), done in code):
`type`, `count` (1 to 255, the kind's least when none is given), `cases`, `text` (a hole is a well-formed id between
braces, `{count}`, each once; other braces are text; a wire of any value feeds a hole, and a value typed there is
text), `expression` (the formula the Expression parses), `variable` (a kind
that changes it, Add to or a list's Add, types its wildcards by it rather than by `type`), `event` and `exit` (with
their nodes, step 3 of (v2.1)); each kind says which it takes; the blueprint's own `events`
beside its `graphs`, each with its id, name and inputs, its node `my_event` naming it in `options.event`, held once
per event, its inputs that node's outputs; a function's signature gains `exits` (an id and a name each), `locals`
(variables, each from its default at a call, one without a default having none until a Set gives it one, a Get
before blocking the character as a value that cannot be had; a Get or Set in its function reading it, and the
picker offering it there) and `pure`, its returns by
an exit `return_exit` naming it in `options.exit` and a pure function's `result` (step 3 of (v2.1), done in code: a
return by an exit and the locals run; an event of mine starts nothing before (26), and a blueprint calling a pure
function is refused, "result" not running, until the engine reads pure calls; the picker offers neither an event of
mine nor a return by an exit, which (15) and (16) add from My Blueprint). A
schema 1 file reads migrated in memory by `bot::schema` ("at least" to `≥` of numbers, a Wait's minutes typed to
its seconds, ×60, and a Wait whose minutes a wire fed to a node "N minutes" fed by that wire, left of the Wait where
it is placed; a value no whole minutes held stays and says its problem), and is written as 2 at its next change, so
a file only read stays as it is (step 4 of (v2.1), done in code: `≥` and N minutes come before v2.4's other values,
`≥` comparing numbers, percentages and durations by their value and times "HH:MM" by their order, another type
noted on it a problem, and reading numbers while its node notes no type (the owner, 2026-11-17: as "at least" did,
so the editor keeps working until (v2.2) types it), a kind's types with the first by default; Wait's input is
`duration`, 60 s by default, typed in Details as "1 min 30", "5 min" or "90 s", a bare number refused (the owner,
2026-11-17: v2.2's duration editor brought forward, so a Wait's time stays typed));
D3B's blueprints ship as 2. A node still does one thing (`kind`, `get`, `set` or `call`), with `options` beside;
the pins its options make are numbered from 1: Sequence's `then_1` to `then_n`, Switch's `case_1` to `case_n` (the
cases' values in `options.cases`) and `otherwise`, a list's inputs `in_1` to `in_n`; Text's inputs are its holes'
names (`{count}` is the pin `count`), each of any value, a hole renamed or removed dropping its wire. A call has a flow
output per exit of its function, the exit's id its pin's, beside `done`, `failed` and `reason`; a function's locals
live in its call's frame. A pure function's call has no flow pin and is read on demand, as a query is, its value kept
for the debugger. New problems: an exit named as a built-in pin (`run`, `done`, `failed`, `reason`) or as an output, an event's
input as its node's `then`,
an exit, a local or an event's input given twice, a local named as a variable, two events of mine of one id (step 3);
a wildcard wired or given a value
before its node has a type, and a type on a node without wildcards (`options` it does not take); a list or ranges
into a pin of another shape (step 1 of (v2.1), done in code; a wire of another type into a typed wildcard is v1's);
an option the node's kind does not take, and one it needs and lacks (the variable it changes, an Expression's
formula); a Switch's case not of its type or given twice, its cases using its wildcard as a wire does (step 2); an
option naming a variable the blueprint lacks (step 2), an event or an exit (step 3); a flow pin in a pure function,
an action, a wait, a Set or a return, and its result elsewhere, the picker offering a pure function none of them nor a
call of a function not pure (step 3); Leave the loop outside a loop's body; a time not "HH:MM"; an Expression that does not
parse, names what the blueprint lacks or is not of its pin's type; ranges whose rows overlap.

### The editor reads it (v2.2)

Designed with the owner on 2026-11-17: the editor checks a wire as Rust does and draws v2's types; a variable of mine
takes them, so each editor has a use measured now.

```mermaid
flowchart LR
    rust["bot: pins, the wiring's check, Edit"] --> ipc["ipc: NodeView.options and types, PinView.wildcard"]
    ipc --> check["link-check and the picker: shapes, wildcards, Any"]
    ipc --> details["Details: a wildcard's type chooser, editors by type"]
    data["data: items, maps' places"] --> lookup["ipc::studio::lookup: find_items, map places"] --> details
    details -->|"edit_blueprint: Value with of, Variable"| rust
```

- **Wires** (the drag's check and the picker's "what fits", from the same rules as `Carries::feeds` and `types`):
  a value feeds a wildcard of its shape and types its node, an untyped wildcard never another, a list only a list,
  ranges only ranges, a list of items the items, a percentage a number, any value a Text's hole; a type a kind's
  wildcards do not take (`Kind.types`) is refused when wired. An untyped `≥` stays open to its types (its numbers
  are only what it reads while none is noted), so it compares durations and times once wired or typed: a wire that
  feeds as it reads wins, so a percentage or a number notes no type, in either order; another taken type types it
  while no other wire or value uses its wildcards as numbers, the input an edit replaces not counting; a value given
  with no type is read as a number, one with a type its kind takes types it, one it does not take is refused, and on a
  node already typed the type given is not looked at (step 1 of (v2.2), done in code).
- **The drag's check** and the picker's filter follow the same rules in the editor (step 2 of (v2.2), done in code); it
  does not know when an untyped `≥` is read as numbers by another wire or value, so the drag lets a duration in and
  Rust refuses it when saved.
- **Pins** (the owner, 2026-11-17, from a mock-up): a value a filled circle, a list a filled square, ranges a hollow
  square of the type's colour, an untyped wildcard a hollow grey circle (a hollow grey square for a list one), a typed
  wildcard drawn as its type, a variable's pill as a box's pin (step 2 of (v2.2), done in code). **Colours by family**: a map teal beside the zone and the route (`#5fb3a1`), an item
  orange beside Items (`#e0a46b`), a duration and a time violets beside the numbers they compare with (`#b5a7ff`,
  `#d6a8ff`), an NPC pale yellow (`#dcdcaa`).
- **Details**: a value typed on an untyped wildcard comes with a type chosen beside it, among the kind's (`of`), every
  type but the NPC for a kind that lists none; the first is chosen first and, for a kind reading it meanwhile (`≥`),
  sent as none; the choice is offered only while the wildcard is open, its node changing no variable and no other
  wildcard of it wired or holding a value; editors by type: a duration ("1 min 30"), a time ("23:00", one not of that
  form refused), a map, an item, a list (a row per value, + and ×) and ranges; a map, an item and an NPC show their
  id until their data comes (step 3 of (v2.2), done in code for the chooser, the time and the values' words).
- **A map** (the owner, 2026-11-17): the field's target opens the World tab's choosing mode, a hover outlining one map
  and a click taking the one the world map draws there, Escape cancelling; "5,-18" may be typed; "Where is
  <character>" takes the map a character online stands on, an inside too, which shares its street's coordinates;
  the map is shown by its coordinates and sub-area, typed coordinates are on the world the World tab shows (the
  Twelve's before it shows one), a click takes the map with the priority there else the first by id, a map at 0, 0
  without the priority none's, and Rust's `map_at` and `find_maps` look them up (step 6 of (v2.2), done in code).
- **An item** (the owner, 2026-11-17): every item but the invisible (type 203), searched by name in Rust (accents
  ignored, 50 at most), each with its icon, level and type (`find_items`; those starting with the text first, then by
  level); a click, or Enter for the first, chooses it, the one chosen shown by its icon, name and level, by its id
  without the game data (step 5 of (v2.2), done in code).
- **Ranges** (the owner, 2026-11-17): a table "From level", "To level" and the value in its type's editor, sorted
  when a field is left, overlaps marked on their rows, a gap a faint row "levels 50 to 59: nothing", + and ×, levels 1
  to 200; a text pasted, lines `1-49: value` or columns separated by tabs (a spreadsheet's), each value as it is
  typed (a name, "5,-18", "1 min 30", an id), replaces the table, undone by Ctrl+Z, a line not read said by its
  number with nothing changed; "Copy as text" gives it back (step 7 of (v2.2), done in code: a value's words are its
  editor's, a sub-area's, zone's, profession's or item's name or an id, a map's coordinates on the world the World tab shows, a list's
  separated by ";", an item by its whole name only; a map is copied by its coordinates when they read it back on
  the world the World tab shows, else by its id, an inside or another world's; a gap shows in its place, a row is
  added from the level after the highest and none once a row reaches 200, and a blank paste changes nothing).
- **My variables** (the owner, 2026-11-17: before (14), so the editors are used): the variable editor offers a map,
  an item, a duration and a time (the NPC at step 4), and two switches, "List" and "By level" (ranges), its default
  and a character's setting typed with the editors above, a list a row per value in its type's editor, × to remove one
  and a last row adding the value typed there (step 4 of (v2.2), done in code; ranges said by their rows until their
  table, step 7, done in code; a type its editor waits for, a route or a bank, shows its rows and takes no new one yet; a type read
  "Durée · liste" or "Zone · par niveau"). (14) keeps the locals and the variables' nodes.
- **A node's options** ("+" a case or an output, the owner, 2026-11-17) come with v2.3's Sequence and Switch, their
  first kinds: "+ Add an output" on the node for Sequence's outputs and a list's inputs, Switch's cases typed in
  Details a row each with + and ×, and a pin's right-click "Remove" dropping its wire (step 2 of (v2.3), done in
  code, below).

### The flow's kinds (v2.3)

Designed with the owner on 2026-11-17: the flow's kinds run, each with its problems, its words in French and English
and its reading in the Summary, and a node's options are edited, closing (v2.2). It starts before (v2.2) is measured,
both steps of blueprints v2, (v2.2)'s measures taken alongside (the owner, 2026-11-17).

```mermaid
flowchart LR
    ui["the node's '+', a pin's 'Remove', Switch's cases in Details"] -->|"GraphEdit::Options, RemovePin"| edit["bot::edit: count, cases, wires renumbered, one undo"]
    edit --> file["the file, schema 2 unchanged"] --> view["ipc NodeView: options, adds"] --> sum["Summary: each pin's role"]
    file --> prog["run: flow, loops, waits"] -->|"chains Plain, Loop, Try; a pause past its node"| eng["the engine's stack"]
```

- **The kinds**, and their pins (the owner, 2026-11-17, on a mock-up of the Summary: Séquence, Selon, Répéter N fois,
  Tant que, Pour chaque, Sortir de la boucle, Au plus N fois, Alterner, Attendre que, Essayer jusqu'à N fois, Prendre
  le suivant de, Bloquer, Mettre en pause et prévenir):
  - v1's If, Wait (a duration), Wait for life and Finish, as they are;
  - **Sequence** (`then_1` to `then_n`, at least 2), as Unreal's: no Completed, its last output the rest of the flow,
    the Summary reading its outputs but the last as sub-steps under it (`1.1`, `1.2`) and its last at the level of
    the steps around it (`2`), as the owner's mock-up shows;
  - **Switch** on a value (a wildcard of any type but lists and ranges, an output `case_n` per case and `otherwise`);
  - **Repeat** N times (`times`, 3 by default, `body`, `index`, `completed`), **While** (`condition`, `body`,
    `completed`), **For each** (a list, `body`, `element`, `index`, `completed`), the list read once as the flow
    enters, indexes from 1, and **Leave the loop**;
  - **Do N times** (`times`, `then`, and a second flow input `reset` re-arming it), Do once being N = 1, read "Une
    seule fois" (the owner, 2026-11-17: one kind rather than two);
  - **Alternate** (`first`, then `second`, then `first`);
  - **Wait until** a condition (`longest`, a duration, 0 none; `then`, or `too_long`), counted again after an
    interruption as Wait is;
  - **Retry**, a node whose body `try` is tried up to N times, the first included (the owner, 2026-11-17: it wraps any
    chain of actions, rather than a setting on each action or a function's call): an unlinked Failed inside it starts
    the next try, after the last one `failed` with its `reason`; a Failed wired inside it is not retried;
  - **Pick** the next of a list (`then`, `element`), the least recently picked, which is in turn while the list does
    not change; at random is (v2.4)'s random element of a list (the owner, 2026-11-17: one mode);
  - **Block** with a reason; **Pause and notify** (`text`, `then`), which pauses the run past itself, so that resuming
    (step 4) goes on after it.
- **Memory** of Do N times, Alternate and Pick is the node's for the whole run, in a function called many times too,
  and kept through "restart from the start" (the owner, 2026-11-17).
- **Out**: Trigger and Cancel its timer come with (26), when an event of mine starts something (the owner,
  2026-11-17); a value read in a sentence ("Tant que récoltes < objectif") with (v2.4)'s values; "Advanced" with step 4 (the catalogue, below).
- **A node's options**: "+ Add an output" on Sequence (a list's inputs reuse it in (v2.4)), absent on D3B's
  blueprints; Switch's cases in Details, a row each in the type's editor with + and ×, a case given twice marked; a
  pin's right-click "Remove" drops its wire and renumbers the later pins and their wires, as Unreal does, refused
  below the kind's least. Each is one change, undone in one step (`GraphEdit::Options`, `GraphEdit::RemovePin`;
  `NodeView.adds` says where "+" goes). Step 1 of (v2.3), done in code: Sequence and Switch run, their outputs and
  cases are edited in Rust (`bot::edit::options`; a count back at the kind's least is written as none, the cases of
  a Switch with no type typed by `of`), and Otherwise is drawn after the cases.
- **The engine** (ADR 0017, matching no kind): a chain is plain, a loop's (what Leave the loop ends) or a try's (where
  an unlinked Failed ends the try rather than blocking); a node's memory lasts the run; a pause stops the run on its
  node, which goes on once resumed. New problem: Leave the loop outside a loop's body (through a Sequence or a Retry inside a loop it is in
  one).
- **The Summary** reads each pin by its role, from one table: `then`, `completed` go on; `true`, `false`,
  `failed`, `case_n`, `otherwise`, `too_long`, `first`, `second` branch; `body`, `try` hold sub-steps (`1.1`) with
  Completed after them; `reset` re-arms and is no step. A Switch reads its cases on one line under it, "Bûcheron →
  2.1 · Mineur → 2.2 · Sinon → 2.3", an unwired case leading nowhere; Wait until "(au plus 5 min)" with its Too long.
  Each body says when it runs, "À chaque tour", "Pour chaque élément", "Tant que c'est vrai", "Essai", "Si tous les
  essais échouent", "Trop long", and a loop's Completed reads as what follows, "Puis (terminé) : aller à 3" (the owner,
  2026-11-17, on the mock-up).
- **Six PRs**: Sequence and Switch in Rust with the options' edits; a node's options in the editor (closing (v2.2)),
  with the numbered pins' labels ("Alors 2", a case by its value; done in code: a node's numbered outputs and cases
  are its rows, none on its head, the "+" absent on D3B's blueprints, the cases' type chosen in Details while the
  Switch notes none and given with the first case, a profession's or a zone's case named, and a pin's row offering
  "Retirer" in place of "Supprimer", greyed at the kind's least; a Sequence's outputs listed in Details, a × each,
  the keyboard's way to remove one (the owner, 2026-11-17), the cases listed there on D3B's blueprints);
  the Summary by pin roles, after its mock-up (done in code: `summary-pins.ts`, a Switch's outputs said on one line,
  an unwired one "→ rien", a function's named exit a branch "Si Plein :" by its name, which the IPC now gives a call
  (`NodeView.exits`) and its node draws too; an output of a kind the table does not know yet titled by its label);
  the loops (done in code: `bot/run/kinds/loops.rs`, a loop's chain the one Leave the loop ends, its pass counted in
  its slot, so an interrupted body keeps its index; Repeat's count read once as the flow enters, as For each's list
  (settled alone); the problem found by following the flow from where it starts, every output but a loop's `body`, a
  function's on its own; a body's title by its kind, "À chaque tour :", and a
  jump out of a loop's Completed "Puis (terminé) : aller à 1."); the kinds that remember (done in code: `bot/run/kinds/memory.rs`, the
  run's `kept` by graph and node, so a function called again keeps it; Do N times of 1 read "Une seule fois", a wire
  into its Reset said "Réarmer 1." (one this flow numbers nowhere by its sentence, "Réarmer « Une seule fois »")
  and drawn as a row, a wire into it ending its flow for the problem of Leave the loop too; its count read as the flow
  comes in, so a Reset is what re-arms it; Alternate's outputs on one line; Pick by each element's JSON and which of
  its copies it is, so one listed twice takes two turns, the memory forgetting what left the list, an empty list
  blocking the character; kept through "restart from the start" once (26) brings restarts, the memory being the
  run's); the waits and stops, in two PRs (settled alone, for their size): Wait until, Block, and Pause and notify
  (done in code: Wait until read again each second and woken at its longest, "(au plus 5 min)" in its sentence when it
  has one, its Too long titled "Trop long :", a value not seen yet waited for as Wait for life does (the owner,
  2026-11-17); Pause and notify telling its text and pausing the run on itself, resumed out of its Then, so a loop's
  body it ends goes on to its next pass and one ending the flow finishes only once resumed), then Retry with its try
  chain and a run on the captures (done in code: a chain is plain, a loop's or a try's; an unlinked Failed ends the
  nearest try, through the calls of functions too (the owner, 2026-11-17: a function in a try behaves as its actions
  would there); Retry reads its tries once, its first try made as the flow enters so 0 tries once (settled alone), its
  index from 1; its try titled "Essai :", its Failed "Si tous les essais
  échouent :"; the run on the captures, v2's flow of a Retry around a Repeat of Wait until and a Switch, waits for the
  owner's captures, and never makes its Retry fail). (v2.3) is done in code, its checklist under "Not measured" in
  `docs/now.md`. Each kind replaces the catalogue's test kinds (`test_sequence`, `test_switch`, `test_for_each`); the
  engine's own test kinds stay, proving its stack apart from any kind.
- **Measured** (nothing acts in the game before step 4): the picker's "boucle" finding the loops; "+" and "Remove"
  with their wires and Ctrl+Z; Switch's cases typed by its type, a case twice a problem; Leave the loop's problem; the
  Summary's lines; a run on the captures that never blocks "runs without pause".

### The values (v2.4)

Designed with the owner on 2026-11-17: the values are pure nodes, read when the node that uses them runs, drawn
compact as Unreal's, read in place in the sentences; started before (v2.2) and (v2.3) are measured, their measures
alongside (the owner, 2026-11-17).

```mermaid
flowchart LR
    file["the file: kind, options type, count, text"] --> pull["run: values pulled when read, each once per node at work"]
    seed["a fresh seed per run"] --> random["run/random.rs"] --> kinds["kinds/values/: compare, logic, arithmetic, random, lists, text"]
    pull --> kinds -->|"value, traced; a draw at any depth"| trace["the trace"]
    kinds -->|"÷ 0, out of the list, empty"| block["blocked, on the value's node"]
    file --> view["ipc: family Value, options text"] --> node["React Flow 'value': ValueNode"] --> sentence["sentences in place, the Summary"]
```

- **The kinds** (a family **Value** of its own, the picker's "Conditions et calculs", `≥`, N minutes and `+` moving
  into it), the owner's choices of 2026-11-17:
  - `=` and `≠` of any one type, two lists by their order; `<`, `≤`, `>` and between (both ends, reversed numbers
    swapped, times from 23:00 to 08:00 past midnight) of numbers, percentages, durations and times;
  - AND and OR of N inputs, at least 2, "+" adding one, read in order and stopping at the first that decides; NOT;
    Choose of any one type, reading only the side it takes, so a ÷ 0 or a draw on the other side neither blocks nor
    draws;
  - `+`, `−`, `×`, `÷`, remainder, min, max, clamp and "N % of X" of whole numbers only, two inputs each; ÷ and % of
    round down and a remainder is never negative (settled alone); a duration by N seconds and N minutes;
  - a random number between two bounds (both included, reversed swapped), "true N % of the time" and a random
    element of a list; numbers only, no random duration node, which would look like the humanlike timings
    `CLAUDE.md` refuses (a draw may still feed N seconds); a fresh seed per run, kept with it so a run replays;
  - Text, its template's `{holes}` inputs of any value, typed in one field in Details, a hole becoming a pin once the
    field is left, a game thing read by its name in the app's language; Join, its separator an input, ", " by
    default;
  - a list of its N inputs (at least 1, "+"), its length, contains, element n° (from 1), first, and position of
    (0 when absent).
- **Faults** blocking on the value's node: ÷ or remainder by 0, an element out of the list, the first or a random
  element of an empty list; a 0 typed on a divisor and an index typed below 1 are problems in the editor.
- **Drawn compact** (the owner, 2026-11-17, from a mock-up, as Unreal's pure nodes): no head, the operator in the
  middle (`<`, `+`, `ET`, a die), the inputs on the left without labels unless their roles differ (between, clamp,
  Choose, % of), a value typed shown as a chip beside its pin, one output; the whole sentence as its name and hover
  text; the family's colour that of the queries (settled alone). A second React Flow node type, its handles the same
  ids, so the checks, edits and undo do not change.
- **Sentences** read nested values in place, "Tant que Pods % < 80", "(Récoltes + 5) × 2", a node of N inputs
  joined by its word, a Text by its template filled; the Summary reads them so.
- **Translations** (the owner, 2026-11-17): the nodes' sentences, descriptions and pin labels move to their own
  i18next namespace `nodes`, read dynamically already, so the typed keys stop growing with the kinds (done in code:
  `locales/nodes.<language>.json`, read by `nodeWord`, the French and English parity and the catalogue's locale test
  reading them).
- **Out**: the Expression (v2.8); the queries and the run's counts (v2.5), so between times compares typed times
  until then; Add to, Reset and a list's Add, Remove and Empty (v2.7, (14)); pure functions' calls (15); the
  debugger's display (step 4); "Advanced" and the picker by intent (v2.9); decimal numbers; sort, sum, last, filter.
- **Eight PRs**: the namespace `nodes`; comparisons, logic and Choose (done in code: `bot/run/kinds/values/`, each
  input read only when needed; AND's and OR's inputs numbered as Sequence's outputs, "+" and × in Details; drawn as
  boxes until the compact look; `=` of two lists comes with the lists, its wildcard of one value today); arithmetic
  and N seconds (done in code: `values/arithmetic.rs`, a 0 typed as a divisor the problem "divides by 0", one that
  comes by a wire blocking on the ÷; ÷ by 1 and the remainder by 2 by default, "N % of" 50 %, N seconds 30, the other
  inputs to fill, a value read only from what is wired or typed; "N % of" a whole number of percent, 150 % too, its
  product computed wide (settled alone));
  randomness (done in code: `bot/run/random.rs`, SplitMix64, each run's seed from the standard library's
  `RandomState`, its keys drawn from the system, and kept with the run, `Run::seeded` replaying one; the value a random
  node gives traced whatever the depth it is read at, once per node at work; a number from 1 to 6 and a chance of
  50 % by default); lists (done in code: `values/lists.rs`, a List's inputs numbered as AND's, typed by the node, "+"
  and × as theirs; `=` of two lists its own kind beside `=`, "Listes … = …", a pin's shape being fixed (settled alone); a List
  typed by its first input's value or wire, as any wildcard; an index typed
  below 1 a problem, one by a wire out of the list blocking on the node, the first of an empty list too);
  Text and Join (done in code: `values/text.rs`, a template filled in one pass, so words a value brings are never read
  as holes; each hole by its value's type, as its wire brings it: digits, "90 %", "1 min 30", "23:00", a text itself,
  a game thing, a route, a bank, items or yes or no by `Knows::words` in the player's language, else its id, a list
  by its elements separated by ", "; the template its own edit, `GraphEdit::Text`, a hole gone taking its wire and
  value and the type it alone used; the template shown on D3B's blueprints; Join's separator ", " by default); drawn
  compact (done in code: `src/blueprint/node/value-node.tsx`, the React Flow node type `value` for the family Value,
  the operators `<`, `≤`, `>`, `≥`, `=`, `≠`, `+`, `−`, `×`, `÷`, min and max in the middle with no labels, AND, OR
  and List by their word, the others by their icon with their inputs labelled; a chip for a value typed or a default
  where no wire feeds; "+" among the inputs; the node components moved to `src/blueprint/node/`); sentences in place,
  the Summary, a run on the captures and the checklist (done in code: `node-sentence.ts`, a value of two values or more
  read in parentheses inside another value, none in a flow node's, settled alone; AND's, OR's and a List's inputs
  joined by their kind's `between`, the compact node's word its `word`; a Text's template filled as the run fills it, a
  brace naming no input kept; `replay.rs`'s values blueprint; [the checklist](checklists/studio-values.md)). Each kind
  replaces the catalogue's test kinds (`test_equal`, `test_list`, `test_text`) as it comes.
- **Measured** (nothing acts in the game before step 4): the picker's group; a compact `<` with a chip; "Tant que Pods
  % < 80" and parentheses read; a ÷ 0 problem; a list's "+" and Remove; a Text's holes; Choose typed by a wire;
  D3B's blueprints read-only; English; a run on the captures blocking only on a death.

### The catalogue, complete (2026-11-23)

Everything blueprints support, written now and coded in slices (the owner, 2026-11-23, ADR 0019): asked for
blueprints "complete" (actions on events, the character's states…), the owner chose the whole catalogue written
before step 4 and each node coded with the first action or blueprint that uses it, not before. The C# version built a
blueprint studio (its D293 to D318) that nothing used and fell back to forms; here no kind lands without its user. It
comes from an audit of 2026-11-23 comparing `next` with `main`'s C# bot, the protocol and the reference Lua API
(`blueprints-support-audit.md` in the sessions' notes), and the owner's answers to its questions that day.

- **The language is frozen at (v2.4)**: v1's kinds, (v2.1)'s model, (v2.3)'s flow and (v2.4)'s values are the last
  nodes coded for the language alone. The rule holds for the nodes over the game, its queries, events, actions and
  the types they give: each comes with its first action or D3B blueprint. The language's own nodes that step 3's
  editor and runtime PRs edit and run come with them: Add to, Reset and a list's (14), pure calls (15), When, Every,
  At, the events of mine and Trigger (26). (v2.5) to (v2.9) are not PRs any more: their nodes are re-cut into the
  slices below, each node marked with its own, and the earlier sections' "(v2.5)" to "(v2.9)" name the slice each
  node now joins; (v2.10)'s blueprints move to 5·Récolte (Récolte and the five professions) and 6·Combat (Combat and
  Chasseur), the ranges computed from the data being done.
- **The slices**, each the PRs that bring an action with the nodes it needs (their words, problems, Summary and
  tests), measured in game with it, in this order (step 4's first slice moved a first harvest and bank into step 4,
  the owner, 2026-11-23: `docs/play.md`):
  - **4·Play**: step 4's first slice, R1 to R9 of `docs/play.md`, D3B's given Récolte automatique playing in game:
    the actor per character, Play, Pause, Stop, the watchdog, the player taking control (R1, R2, R4); Go to a zone
    (R3); Use an element and doors in travel (R5); Harvest until's tour (R6); the NPC dialog and the storage acts
    (R8); Go to the nearest bank and Deposit all but what is worn (R9); and the queries and events over what is
    already pinned, which a run in game reads first;
  - **4·Travel**: step 4's next slices: zaaps, NPC ways, a map, a cell, routes done, and what they read; the History,
    the debugger, the picker by intent and "Advanced", as the kinds outgrow a flat list;
  - **5·Récolte**: the items used (food, potions, resource bags), withdrawing and the haven bag (each after its
    capture), the chests, equipment, the bank's and harvest's other options, Récolte and the five profession
    blueprints of (v2.10) with their settings;
  - **(26)**: then the events at run time (priorities, modes, thresholds, an event cutting a long action, settings at
    safe points) with Life below, When, Every, At, the events of mine and Trigger, the language's own; regrowth learnt
    after them, as `docs/play.md` orders;
  - **6·Combat**: step 6's fight state, the AI, Combat and Chasseur;
  - **7**: step 7's families, each in its own design;
  - **on demand**: listed and designed, coded once a D3B blueprint, an action or a player's request needs it, with
    the owner's go;
  - **never**: what `CLAUDE.md`'s "Never" lists, or what harms other players; no kind, no setting, no doc showing how.
- **Data**: **pinned**, `next` decodes it today (`game::Live`); **studied**, a study of `next` exists, not pinned yet;
  **C#**, `main` measured and mapped it, so the way is known but `next` studies and pins it again; **data**, the game's
  data; **runtime**, the run keeps it; **study**, measured by neither version, a study and captures owed before its
  slice. A node reading what D3B does not observe yet stays "D3B does not see this before step N" until its slice.

**The owner's choices of 2026-11-23** that shape it:

- **Records**: a monster group, a resource here, a sub-area and, from step 6, a fighter are values with fields
  (level, size, monsters, state…), which a generic **Break** node (Unreal's) splits into its outputs, by the record's
  type noted on it; the queries that give them keep the common filters as inputs (a group's levels and size, the
  monsters left out; the professions taken), so the usual case stays one node and For each over a list of records
  covers the rest. Records come from queries only: wires, locals and a run's variables hold them, never a setting or
  memory, since they describe a moment of the game.
- **A choice** is a type whose named options live on its variable ("after a lost fight": resume once healed, pause,
  stop), listed in the variable's editor; a setting of it is a list of its options, a Switch on it takes them as
  cases, and `=` compares two. D3B's fixed choices (the resources' order, the challenges' bonus) are the same type.
- **Blocks of settings** (ADR 0060): a block's settings are declared once, in `bot::blocks` (the bank's `pods`,
  `bank`, `keep` first), and D3B's blueprints are held to it by a test; their words are written once too, under
  `blocks.settings.<id>` (`locales/<language>/blocks.json`), rather than in each blueprint's `given.<id>`. A variable
  says its block (`VariableView.block`) only while its blueprint holds the block whole and as declared; a variable
  holding a block's id that is not that setting exactly is a problem (`NotTheBlocks`, the owner, 2026-12-01). A block's
  setting's meaning (its type, its bounds) is pinned to its id by a test: one that changes takes a new id, the old one
  kept retired and never used again. A block's settings are the character's: a value of its own the block accepts is
  kept across a switch of blueprint or a new version, and with no blueprint, dormant while the blueprint holds no
  variable taking it (`bot::keeps`, `bot::carried`), and never counted among the values a new version dropped.
- **Banking** stays per character: D3B's blueprints name their bank settings alike (`pods`, `bank`, `keep`), the bank
  block of ADR 0060, so a character switching blueprint keeps them, set once (the C# version made them general, its
  D405; no setting outside a blueprint here).
- **Other players**: a whisper received is a notification in the app and a line in the History, never an event of
  the graph; a player arriving on the map stays out. Nothing answers or flees.
- **Forced defaults outside fights**: an invitation (party, exchange, duel, guild) is an event, "Invitation
  received", for a blueprint that wants it, its kind its one output; unhandled, D3B refuses it and notes it in the
  History. The refusal comes with step 4's travel; the event with its first user, step 7's groups (a master's party
  accepted), and a flow answering an invitation by fleeing stays never. A dialog the
  server opens with no action waiting for it is closed the same way. Nothing is left open to block the run (the C#
  version's D455).
- **Long actions stay atomic** with their options (Harvest until does the tour, regrowth, rotation, maps crossed,
  bags and food): the **events are their hooks**, an event cutting the action at its next inner step and the action
  resuming after its flow (the owner, 2026-11-23); the small bricks (Harvest this map, Go to a map) stay for a
  tour rebuilt by hand.
- **Settings back from the C# version**: the challenges' bonus and playing the easy challenges (Combat and Chasseur,
  step 6); the guild's chest as a fourth bank, opted in, a stack it refuses going to the character's own chest
  (step 5); what follows a won fight or an aggression (resume, pause, stop; resume by default); opening the resource
  bags, on by default (step 5).
- **The night pause** logs off: an action "Log off" closes the game connection at the time set; in the morning the
  player logs in, and "Reconnected" resumes the run where it was (D3B never logs in itself: the launcher and Shield).
- **PvP**: the Kolizeum later, in its own design at step 7 or beyond; aggressing players, never.

#### Events

| Event | Outputs | Slice | Data |
| --- | --- | --- | --- |
| On start | — | v1 | runtime |
| Life below X % (re-arm) | — | v1, its modes (26) | pinned (out of fights) |
| Pods above X % (re-arm) | — | v1, (26) | pinned |
| A fight starts (forced: fought by the AI, then resume) | its kind: mine, a protector, an aggression | v1; kind 5·Récolte | pinned; kind C# (a protector ~2 ms after a use) |
| A fight ended | won, its kind; loot, experience | 5·Récolte (after a lost fight); loot 6·Combat | pinned; loot C# |
| Died (a lost fight, back at the save point) | — | v1 forced, held (26) | pinned |
| An action failed (forced: blocked) | the action, its reason | v1 | runtime |
| When … becomes true (re-arm when) | — | (26) | as its queries |
| Every (a duration) | — | (26) | clock |
| At (a time of day) | — | (26) | clock |
| An event of mine (Trigger, a timer; Cancel its timer) | its inputs | (26) | runtime |
| Disconnected | its reason when known | 4·Play | the relay sees the close; reason study |
| Reconnected (a character chosen again) | — | 4·Play | pinned |
| The map changed | the map, its sub-area | 4·Travel | pinned |
| Invitation received (party, exchange, duel or guild; no player's name) | its kind | the forced refusal 4·Travel; the event 7 (a group's master) | C# (party D435, exchange D442); duel, guild study |
| A server refusal no action waits for | the text's id, its words | 4·Travel | C# (texts 34, 175, 225, 356, 474) |
| Level gained | the level | 4·Play | pinned |
| A profession's level reached | the profession, its level | 5·Récolte | C# |
| An item obtained | the item, its quantity | 5·Récolte | studied for harvests; inventory C# |
| One harvest done | the resource, its quantity | 5·Récolte | studied |
| On my turn (overrides the class's profile), in a fight blueprint | — | 6·Combat | C# |
| Placement; a turn began; a fighter died, in a fight blueprint | the cells; the fighter | 6·Combat | C# |
| A challenge proposed, its result | the challenge | 6·Combat | C#, `artifacts/studies/challenges*` |
| A party member lost, needs the bank; the master moved | the member | 7 | C# (D437 to D490) |
| A quest's or a treasure hunt's step; a sale done | the step; the item | 7 | study |
| Subscription ending | days left | on demand | C# (D72) |
| A moderator speaks, a ban wave | — | never | — |

No event of its own, but **When** over a query: entering or leaving a zone, an item's count or the kamas past N,
energy below N, a resource grown back, a monster group appearing. Outside the graph: the player taking control and
resuming (4·Play), the watchdog of a run that sends nothing (4·Play), a whisper (a notification, 4·Play after a study of the chat).

#### The character

| Query | Gives | Slice | Data |
| --- | --- | --- | --- |
| Life %, life, its maximum | percentage, numbers | v1; 4·Play | pinned (out of fights) |
| Pods %, pods, their maximum | percentage, numbers | v1; 4·Play | pinned |
| An item's weight | a number | on demand | data |
| Level; the level's experience % | number; percentage | v1; 4·Play | pinned (experience inferred) |
| Kamas; energy and its maximum | numbers | 4·Play | pinned (energy inferred) |
| In a fight | yes or no | 4·Play | pinned |
| The run's counts: fights won and lost, deaths | numbers | 4·Play | runtime |
| How long the run has lasted; the time now; time since the last map change, fight, gesture sent | durations, a time | 4·Play | clock |
| Its class, its name | a class, a text | 4·Play | pinned |
| The account subscribed | yes or no | 4·Travel | study (identification; places' `fits`, the haven bag) |
| In the haven bag | yes or no | 5·Récolte (after its capture) | study (capture missing) |
| Busy: walking, using, in a dialog, an exchange, the bank | yes or no each | 4·Travel | studied |
| The zaaps known; the saved zaap | a list of maps; a map | 4·Travel | studied (`hgw`); saved: study |
| An item's count; whether one is carried; items of a type | a number; yes or no; a list of items | 5·Récolte | C# + data |
| What is equipped (a slot) | an item | 5·Récolte | C# |
| The bank's content, an item's count there; the haven bag chest's | a list, a number | 5·Récolte | studied (`irp`); chest study |
| A profession's level and experience; the professions known | numbers; a list | 5·Récolte | C# |
| The run's harvests, kamas and experience earned, banks made; fights lost in a row | numbers | 5·Récolte | runtime |
| Its spells and their levels | a list | 6·Combat | C# |
| The quests active or done; its party, members, leader | lists | 7 | study; party C# |
| Regenerating; AP and MP out of fights; other characteristics | yes or no; numbers | on demand | pinned in part |
| Sitting, mounted, a ghost at no energy | yes or no | on demand | study (does Dofus 3 keep ghosts?) |
| The day of the week | a choice | on demand | clock |

#### The world and the map

| Query | Gives | Slice | Data |
| --- | --- | --- | --- |
| The current map; its X and Y; its sub-area; its area and world | a map; numbers; a zone; a choice | 4·Play | pinned + data |
| Whether in a zone | yes or no | 4·Play (v1's Go to a zone checks it) | data + storage |
| The character's cell | a cell | 4·Travel | pinned |
| The NPCs here; the interactive elements here (a door, a zaap, a workshop, a chest) | lists of NPCs, of elements | 4·Travel | pinned + data |
| The nearest bank | a map | 4·Play (R9) | data (R7's NPC tables) |
| The distance to a map or a zone (map changes); the nearest zaap | a number; a map | 4·Travel | data (the world graph) |
| A profession's resources | a list of items | v1 | data |
| The resources here (the professions taken) | a list of resource records: item, element, level, harvestable | 5·Récolte | pinned + data |
| A sub-area's facts | a record: level, basic-account access, resources, monsters | 5·Récolte | data (format 5) |
| The places for my level (a row of `bot::places`) | a list of zones | 5·Récolte | data |
| The monster groups here (levels, size, monsters left out) | a list of group records: level, size, monsters, cell | 6·Combat | pinned |
| A map's kind: a dungeon, an interior, a bank, a zaap, a workshop | a choice | on demand | data |
| Whether a cell is walkable | yes or no | on demand | data |
| A sub-area's bonus (anomalies) | a percentage | on demand | study |
| The players here | — | out (2026-11-16, 2026-11-23) | pinned |

A resource's regrowth learned stays inside the harvest, after (26) as `docs/play.md` orders, as the C# version's D145.

#### The fight (6·Combat)

Step 6 designs them with the fight's state, the spells and the effects; what the default AI uses inside itself is not
a node. Every one is **C#** (`main` reads them all, D179 to D500): my turn, the turn's number and whose it is; my AP,
MP, life and cell; the enemies, allies and summons as fighter records (life %, cell, states, buffs, resistances);
distance, line of sight, reachable and free cells; whether a spell can be cast on a cell and why not, its cooldown;
a spell's zone, the best target of a zone, an estimated damage; the fight's challenges, their targets and results; the
placement cells of both teams; glyphs, traps, portals and runes.

**A fight AI of my own** (the owner's choices of 2026-11-23, ADR 0024): the class's **fight profile** plays by
default, as the C# version's one AI (D244); a player's own turn logic lives in a **fight blueprint**, a blueprint
of the one kind ADR 0014 keeps whose graph holds the fight's events, chosen in a character's setting (none by default:
the profile plays) and for one fight by the character's blueprint (Fight's input: a dungeon, an archmonster). The
character's run waits through the fight, its events pending (ADR 0020), while the fight blueprint's flow plays it:
one flow at work at a time (ADR 0017); its "a fight ended" runs first, then the character's. A fight blueprint:

| Node | Gives or does | Data |
| --- | --- | --- |
| Placement (my cells, the enemies' cells); On my turn; a turn began (the fighter); a fighter died; a fight ended | events, the fight's only ones | C# |
| My AP, MP, life %, cell; the turn's number | numbers, a cell | C# |
| The enemies, the allies, the summons | lists of fighter records: life %, cell, states, buffs, resistances, an archmonster or a wild mount | C# |
| Line of sight, distance, the reachable and free cells, the cells in a spell's range | yes or no, numbers, lists of cells | C# + data |
| Can I cast this spell there (and why not, a choice: AP, range, sight, cooldown, cell taken) | yes or no, its reason | C# |
| Cast a spell on a cell; move to a cell or toward a fighter (keeping a distance); place on a cell; ready; pass the turn; a summon's own turn | actions, each Done or Failed with its reason | C# |
| **Let the built-in AI play this turn**; **let it play one action** (the profile's next rule that holds) | actions, handing the turn back to the profile | runtime |

An unlinked Failed in a fight blueprint hands the rest of the turn to the profile and notes it, rather than blocking
the character mid-fight; a turn the server ends before the blueprint passes is noted too (settled alone).

**Captures** (the owner, 2026-11-23), measured by neither version, a study and captures owed first (step 6): settings
of Combat and Chasseur that the built-in AI plays, and nodes for an AI of mine:

| Node or setting | Gives or does | Data |
| --- | --- | --- |
| Capture the wild mounts met (dragoturkeys, muldos, volkornes; which ones) | a setting: the AI keeps the mount alive, casts the capture net or scroll when it may, carries one | study |
| Capture the archmonsters met (which soul stone, the monster's level and grade) | a setting: the AI keeps the archmonster alive until the stone is cast, the stone carried | study (format 5 flags archmonsters?) |
| Capture (a fighter, a net or a stone) | an action under On my turn: Done once cast | study |
| Its outcome: a mount obtained, a stone filled | outputs of "a fight ended" and "an item obtained" | study |
| The soul stones carried and their capacity; whether a fighter is an archmonster or a wild mount | a list of items, numbers; yes or no (a fighter's fields) | study + data |

#### Actions

| Action | Slice | Data |
| --- | --- | --- |
| Notify | v1 | runtime |
| Pause and notify; Block; Finish | v2.3, v1 | runtime |
| Start again (the main flow from On start, as the restart mode) | (26) | runtime |
| Note in the History; switch to another blueprint | 4·Travel | runtime |
| Refuse an invitation (the forced default; as a node with the event, 7) | 4·Travel | C# party, exchange |
| Go to a zone | v1, done 4·Play (R3) | studied (map change, walk) |
| Go to a map; walk to a cell; leave by an edge or a cell | 4·Travel | studied |
| Follow a route N laps (an action and a forced exit per anchor) | (21), done 4·Travel | studied |
| Go to the haven bag; leave it | 5·Récolte (after its capture) | study (capture missing) |
| Take a waypoint (a teleport of the world map) | on demand | study |
| Take a zaap or a zaapi to a map; save a zaap; discover the zaaps within reach | 4·Travel | studied (`hgz`, the cost rule; D499) |
| Go through a door; use an interactive element (its skill) | 4·Play (R5) | studied |
| Talk to an NPC, its replies in order; leave the dialog | 4·Play (R8, the banker); NPC ways 4·Travel | studied; NPC tables format 6 (R7) |
| Harvest until (pods, a count); its tour | v1, done 4·Play (R6) | studied |
| Harvest this map; on every map crossed (inside, never to the bank) | 5·Récolte | studied |
| Harvest this map's "at most N" (Advanced); harvest this element (a resource record) | on demand | studied |
| Go to the bank: the nearest; a map | v1, done 4·Play (R9); a map 5·Récolte | studied |
| Deposit all but what is worn and the items a setting keeps (Récolte automatique's "Garder"; settled alone) | v1, done 4·Play (R9) | studied |
| Withdraw (N of an item); deposit or withdraw kamas | 5·Récolte | studied (`jyj`); withdraw inferred, deposit study |
| Deposit to the haven bag's chest; to the guild's chest (opted in) | 5·Récolte | study; guild C# (D147) |
| Use an item, N at once (eat, a potion, a recall potion); open the resource bags | 5·Récolte | C# (D148, D156) |
| Equip the best I carry for my level; equip an item or a preset; unequip | 5·Récolte | C#; presets study |
| Set the game's "experience received" | 5·Récolte | study |
| Destroy items (cannot be undone, the History notes each) | 5·Récolte | study |
| Log off (the night pause) | 5·Récolte | relay; the idle kick C# (D481) |
| Hunt until; attack a group (its levels, size, monsters left out); fight with the class's profile or a fight blueprint; leave the fight | v1, 6·Combat | C# |
| Choose the challenges' bonus, play the easy ones; close the fight to others, no spectators | 6·Combat | C# (D438, D466, D480) |
| Choose a proposed challenge (a priority list of challenges, or the first) | 6·Combat | C# (D461) |
| Cast, move, pass the turn, place, ready (under "On my turn"); a summon's own turn | 6·Combat | C# |
| Attack a group's monsters required, its composition (Advanced) | 6·Combat | C# |
| Party: create, invite, accept, leave; follow a master, join its fights, ready with it; give to the master, receive from the members; wait for the members on one map; a member needing the bank; tell the members to stop, pause, resume; a dungeon's teleport offered and accepted | 7 | C# (D435 to D490) |
| Craft N of an item; sell at the auction house; buy there or from an NPC | 7 | study |
| Quests (start, validate a step), treasure hunts, dungeons (keys, rooms); the Kolizeum | 7 | study |
| Notify outside the app (the desktop, Discord) | on demand | — |
| Play another character of the account | on demand | the selection study |
| Mounts, pets, houses, smithmagic, achievements, cosmetics and titles; spend characteristic points | on demand | study |
| Log in again | never (credentials, Shield) | — |
| Answer private messages; flee or log off when a player or a moderator arrives | never | — |
| Wait at random between gestures (no random duration node, (v2.4)); an emote; sit (no effect left in Dofus 3) | never | — |
| Speak in the chat, whisper to a player | never | — |
| Buy the subscription or Ogrines; create accounts or characters; a proxy per account | never | — |
| Aggress players | never | — |
| Send raw messages (no untyped escape) | never | — |

#### Flow, values, types and variables

| Need | Slice |
| --- | --- |
| If, Wait, Wait for life, Finish; Get, Set, Call | v1 |
| Sequence, Switch, Repeat, While, For each, Leave the loop, Do N times, Alternate, Wait until, Retry, Pick, Block, Pause and notify | v2.3 |
| Comparisons, AND, OR, NOT, Choose; arithmetic, N seconds and minutes; randomness; Text and Join; lists | v2.4 |
| Trigger and Cancel its timer | (26) |
| Add to, Reset, a list's Add, Remove and Empty | (14) |
| Functions' exits, locals, pure calls | (15) |
| Ranges (a type) | v2.1 |
| "According to the range of …" (the value of the row a number reaches, or that row's output) | 5·Récolte |
| A choice (options on its variable) | 4·Play (an area's world, a fight's kind), its editor 5·Récolte (the resources' order) |
| Records and Break: an interactive element (its kind, skill, state) | 4·Play (R5) |
| Records and Break: a resource here, a sub-area | 5·Récolte |
| Records and Break: a monster group; a fighter | 6·Combat |
| A quantity of an item ("200 × an item", typed, with its list: restocking) | 5·Récolte |
| The Items selection "of these types" (resources only, the C# version's "harvest only") | 5·Récolte |
| A cell, a direction | 4·Travel |
| A class | 4·Play |
| A monster, a race; a spell, a challenge; a fight profile | 6·Combat |
| Variables shared between characters | 7 |
| Expression (a typed formula) | on demand, first after 5·Récolte (the players' copies) |
| A list's sum, min, max, last; filter and sort (For each covers them) | on demand |
| Decimal numbers | on demand |

An event's outputs come with its event; a type's editor with the first setting of that type.

#### Lua parity

The owner, 2026-11-23: "the bot must be able to do as many things as with the Lua scripts". This table is that check,
read for ideas only from the reference scripts (`vendor/metiers`'s 58 profession scripts, the 15 Retro scripts) and
MoonBot's API (`vendor/moonbot/lua-api.md`), their code never copied (`lua-reference-analysis.md` and its Retro
addendum in the sessions' notes). Every API the scripts call is a row, by how often they call it; the rest of the API
follows by family, so that nothing is left out silently. A row maps to the node or nodes that do it and their slice
(the tables above), **gap** when no node does it yet, its proposed node added above, **out** when D3B's model covers
it another way (why said), or **never**, with the never-list's reason. The scripts' own names (their functions,
`ERREUR`, `CRITIQUE`, `DROP`, `EQUIP_`) are not the API.

**The scripts' shape**

| Lua | Blueprint | Slice |
| --- | --- | --- |
| `move()`, called each turn, its route of steps "on map X, do Y" | On start, then Follow a route (resumed from the map the character is on) or Harvest until on a zone | v1, (21) |
| `bank()`, called past the pods' threshold; `PODS_THRESHOLD` | Pods above X % (or Harvest until's pods), then Go to the bank and Deposit all but; the setting `pods` | v1, 4·Play (R9), 5·Récolte |
| `phenix()`, the respawn | Died, or a fight ended lost ("after a lost fight") | (26), 5·Récolte |
| `onLoad()`, the preamble | On start's first nodes; Do N times of 1 | v1, v2.3 |
| `prefightManagement(myCells, enemyCells)`; `fightManagement()` | Placement; On my turn, in a fight blueprint, overriding the class's fight profile | 6·Combat |
| `challengeManagement(count, isMule)` (a priority list, a manual or random mode); `fightChallenge:challengeName`, `getLastChallengeProposalMessage`; `fight.selectChallenge`, `validateChallenge`, `challengeModSelect` | A challenge proposed; **gap**: Choose a proposed challenge (a priority list, else the first; no random mode); the bonus and easy challenges (settings) | 6·Combat |
| `afterFight`, `waitForFightEnd` | A fight ended (won, its kind); Wait until not in a fight | 5·Récolte, 4·Play |
| `mule_lost(bossMapId)`, `MOONBOT_TIMEOUT`, `lockedCustom(mode, fn)`, `MULE`, `TEAM_IDS_LIST`, `global:isBoss`, `getTeamMembersIds` | A party member lost; the party's queries and actions | 7 |
| `change()`, a field toward another zone | Go to a zone (goal-shaped, no field of arrows) | v1, 4·Play (R3) |
| A step's `map` (coordinates or id) | A route anchor: a map, by id, shown by its coordinates | (21) |
| A step's `path`: a direction, an edge cell | The world graph joins anchors; a forced exit (an edge or a cell) where it is not enough | (21), 4·Travel |
| `path = "top\|right"`, a random exit | Alternate, or Pick the least recently picked, in a function the anchor calls: D3B picks deterministically | v2.3 |
| `path = zaap(id)`, `zaapi(id)`, `havresac` | Take a zaap or a zaapi to a map; Go to the haven bag | 4·Travel, 5·Récolte |
| `path = waypoint(id)` | **gap**: Take a waypoint (a teleport of the world map; study) | on demand |
| A step's `gather = true`; `GATHER`, `JOB_ID` | Harvest this map, an anchor's action; the resources taken (Items) and the profession | 5·Récolte |
| A step's `fight = true`; `MIN_MONSTERS`, `MAX_MONSTERS` | Attack a group (its size), an anchor's action; fighting on the way | 6·Combat |
| `forcefight` (a dungeon: wait and retry) | Retry around Attack a group, with Wait until a group is here | 6·Combat, v2.3 |
| A step's `door`, `custom`, `npcBank`, `sale`, `craft` | Go through a door; an anchor calling a function of mine; Go to the bank; Sell; Craft | 4·Play, (21), 4·Play, 7 |
| `RC_CIRCULAR` (the route loops) | A route as a loop, one way or a round trip | (21) |
| `OPEN_BAGS` | Open the resource bags (the setting, on) | 5·Récolte |
| `AUTO_DELETE` | Items to destroy (the setting, none by default); Destroy items | 5·Récolte |
| `MAX_GATHER_DISTANCE` | **out**: the harvest leaves the elements it cannot reach, inside the action (the C# version's D424) | 5·Récolte |
| The settings file (`config.*`: colours, booleans per bank city, bonus) | Settings set per character, typed; a choice for one of several | v1, 4·Play |
| A level bracket chain (if/elseif on `job.level`), its pool of routes, a random pick | Ranges of zones or routes, According to the range of …, Pick | v2.1, 5·Récolte, v2.3 |
| `autoEquipGear` (a gear table per colour) | Equip the best I carry for my level; or a preset | 5·Récolte |
| A one-shot snippet (equip an item), a one-way travel that ends | A blueprint of a few nodes ending on Finish; Switch to another blueprint to chain | v1, 4·Play |

**What the scripts call** (counted over both sets)

| Lua | Blueprint | Slice |
| --- | --- | --- |
| `global:printMessage`, `printSuccess`, `printError`, `printColor` | Notify; Note in the History; Block with a reason for an error | v1, 4·Play, v2.3 |
| `global:delay` (fixed waits between gestures) | Wait (a duration); the actions wait for the game's answer themselves, no fixed wait needed | v1 |
| `global:random`; random waits | A random number, true N % of the time, a random element; a random wait, **never** (humanlike timings) | v2.4; never |
| `map.currentMap`, `map:currentMapId`, `map:onMap` | The current map, its X and Y; `=`; whether in a zone | 4·Play |
| `map:changeMap` | Leave by an edge or a cell | 4·Travel |
| `map:moveToCell` | Walk to a cell | 4·Travel |
| `map.moveTowardMap` | Go to a map | 4·Travel |
| `map:door` | Go through a door | 4·Play (R5) |
| `job:level`, `job.level`, `job:name` | A profession's level; Text reads a profession by its name | 5·Récolte, v2.4 |
| `character:level`, `character:name`, `character:id` | Level; its name; **out**: an id, the character being the run's | v1, 4·Play |
| `inventory:podsP` | Pods % | v1 |
| `inventory:itemCount`, `inventory.findByTemplate` | An item's count; whether one is carried | 5·Récolte |
| `inventory:equipItem` | Equip an item | 5·Récolte |
| `inventory.deleteItem` | Destroy items | 5·Récolte |
| `exchange:putAllItems`, `exchange:leave` | Deposit all but (what is worn); the bank's window closed by the action | 4·Play (R9) |
| `exchange.getItem`, `exchange.storageItemQuantity` | Withdraw (N of an item); an item's count in the bank | 5·Récolte |
| `npc:npcBank` | Go to the nearest bank (its banker opened) | 4·Play (R9) |
| `npc:npc`, `npc:reply` | Talk to an NPC, its replies in order | 4·Play (R8); NPC ways 4·Travel |
| `global:addInMemory`, `remember` | Variables of a run or memory; Get, Set | v1 |
| `global:AddInGlobalMemory`, `GetInGlobalMemory` | Variables shared between characters | 7 |
| `developer:createMessage`, `sendMessage`, `suspendScriptUntil` (the experience limit, the challenge handshake) | Set the game's "experience received"; Choose the challenges' bonus; raw messages **never** (no untyped escape) | 5·Récolte, 6·Combat; never |
| `global:getCurrentScriptDirectory` | **out**: a blueprint names no file | — |
| `fight.getNearestEnemy`, `myCell`, `myMP`, `isCellFree`, `adjacentCells` | The fight's queries (fighter records, cells) | 6·Combat |
| `fight.canCastSpell`, `canCastSpellOnCell`, `castSpell`, `move`, `passTurn` | Cast, move, pass the turn, under On my turn, or a fight profile's rule | 6·Combat |

**The rest of MoonBot's API**, by family

| Lua | Blueprint | Slice |
| --- | --- | --- |
| `map.x/y`, `cellId`, `currentArea`, `currentSubArea` | X and Y; the character's cell; its area and world; its sub-area | 4·Play, 4·Travel |
| `moveToward(x, y)` | Go to a map (typed "5,-18") | 4·Travel |
| `useInteractive(target, skill)`, `useInteractiveIndex`, `getInteractives`, `interactiveObjects` | Use an interactive element (its skill); the elements here (records) | 4·Play (R5) |
| `waitInteractiveState(el, state, ms)` | Wait until over an element's state (its record, Break), with a longest wait | 4·Play |
| `useZaap`, `useZaapi`, `zaapTo`, `openZaap`, `getZaapDestinations`, `knownZaapAt`, `hasZaapHere`, `saveZaap`, `knownZaaps` | Take a zaap or a zaapi; the zaaps known; the elements here; Save a zaap; Discover the zaaps | 4·Travel |
| `zaap(x, y)` (the chat's command) | **out**: Take a zaap does it typed | 4·Travel |
| `character.havreSac()`, `map.enterDreams()`, `map.exitDungeon()` | Go to the haven bag, leave it; dungeons | 5·Récolte, 7 |
| `isWalkable(cell)`, `waitForMapChange` | **gap**: whether a cell is walkable (a query); The map changed, or Wait until on the current map | on demand, 4·Travel |
| `getAnomalies`, `getAnomalyBonus` | A sub-area's bonus | on demand |
| `sit`; `sendEmote` | **never**: sitting no longer speeds regeneration (the owner, 2026-11-14) and an emote does nothing, their one use left to pass for a present player | never |
| `map.gather()`, `gatherAll(max)` | Harvest this map; **gap**: its "at most N" (an Advanced input) | 5·Récolte, on demand |
| `map.gatherResource(cell)`, `getResources()` | **gap**: Harvest this element (a resource record); the resources here | on demand, 5·Récolte |
| `config.setGatherList`, `setHarvestMode("whitelist"\|"blacklist")` | The resources taken or left (Items) | 5·Récolte |
| `inventory.list`, `count`, `findByUid`, `findByName`, `itemNameId` | Items of a type carried; an item's count; the item type's picker | 5·Récolte |
| `pods`, `podsMax`, `itemWeight`, `itemPods` | Pods, their maximum; **gap**: an item's weight (a query, from the data) | 4·Play, on demand |
| `useItem`, `useItemByGID`, `useMultipleItem` | Use an item, N at once | 5·Récolte |
| `unequipItem`, `isEquipped`, `getPresets`, `usePreset` | Unequip; what is equipped; Equip a preset | 5·Récolte |
| `getShortcuts`, `useShortcut` | **out**: Use an item and Equip a preset do it typed | — |
| `feedPet`, `getPets`; mounts; houses; wardrobe, cosmetics, titles | Mounts, pets, houses, cosmetics and titles | on demand |
| `dropItem` | **out**: Destroy items frees the pods; nothing is dropped on the map for others | — |
| `putItem`, `putItems`, `putExisting`, `putItemsKeeping({gid = keep})` | Deposit all but (the items kept); restocking keeps "N × an item" | 5·Récolte |
| `putCategory`, `putResources(except)` | **gap**: the Items selection "of these types" (resources only, as the C# version's "harvest only") | 5·Récolte |
| `getAllItems`, `getItemsQuantity`, `getCategory`, `getExisting` | Withdraw, with a quantity of an item or a list of them | 5·Récolte |
| `putKamas`, `getKamas`, `storageKamas`, `storageItems` | Deposit or withdraw kamas; the bank's content | 5·Récolte |
| `character.havreSacChest()`; `house.openChest`, `useChest` | Deposit to the haven bag's chest; houses | 5·Récolte, on demand |
| `config.setBankThreshold` | The setting `pods` | 5·Récolte |
| `putItemsKeeping`'s and `placeTeam`'s `delayMin/delayMax` | **never**: random pauses pass for a player | never |
| `fight.*` (turn, me, fighters, spells, cells, marks, challenges, placement, `abandon`, `playTurn`, the action log) | The fight's queries and actions; Leave the fight; the fight profile | 6·Combat |
| `fightSlave.*` (controlled summons) | **gap**: a summon's own turn under On my turn (step 6's design) | 6·Combat |
| `config.setMin/MaxMonsters`, `setForbiddenMonsters`, `setMandatoryMonsters`, `setMonsterComposition` | Attack a group's size, monsters left out; **gap**: monsters required, a group's composition (inputs, Advanced) | 6·Combat |
| `map.monsterGroups()`, `fightGroup(id)`, `fight()` | The monster groups here (records); Attack a group | 6·Combat |
| `gameData.*` (spells, monsters, states, challenges, recipes, sub-areas, dungeons, names) | The game data behind each picker and query; a sub-area's facts | as their users |
| `character.hp/hpMax/hpPercent`, `kamas`, `xp/xpPercent`, `energy` | Life, its maximum, life %; kamas; experience %; energy | v1, 4·Play |
| `classId`, `breed`, `sex`, `server` | Its class; **out**: sex and server, no blueprint reads them | 4·Play |
| `ap`, `mp`, `initiative`, `range`, `prospecting`, other characteristics, `statsPoint` | AP and MP, other characteristics | on demand |
| `statUpgrade`, `UpgradeX`, `resetStats`, `setSpellVariant`, `spellLevel` | Spend characteristic points; its spells | on demand, 6·Combat |
| `job.list`, `job.xp`, `xpNext`, `xpPercent` | The professions known; a profession's experience | 5·Récolte |
| `global.setXpReceived`, `setXpBlocked` | Set the game's "experience received" | 5·Récolte |
| `character.list/count/switch` (another character of the account) | **gap**: Play another character of the account (a study of the selection) | on demand |
| `isSubscribed`, `subscriptionDaysLeft`, `subscriptionEnd*` | The account subscribed; Subscription ending | 4·Travel, on demand |
| `subscription.buy7Days`, `isInProgress` | **never**: payment automation | never |
| Quests, achievements, treasure hunts (`quest.*`, `achievement.*`, `hunt.*`) | Quests and treasure hunts; achievements | 7, on demand |
| `npc.respond`, `leaveDialog`, `getQuestionId`, `getResponses`, `isInDialog`, `map.npcs()` | Talk to an NPC, its replies; Leave the dialog; busy in a dialog; the NPCs here | 4·Travel |
| Player exchanges (`exchange.requestById`, `accept`, `ready`, `myItems`…) | Party: give to the master; Refuse an invitation | 7, 4·Travel |
| `social.setPolicy`, `pending`, `accept/refuse` | Invitation received (refused by default); Refuse an invitation | 4·Travel, 7 |
| `group.setPartyTiming(acceptMin, acceptMax)` | **never**: a random "reading delay" | never |
| HDV (`autoSell`, `sellItem`, prices, `buyItem`, `waitForSale`, `undercutAll`…); NPC shops (`merchant.*`) | Sell at the auction house; buy there or from an NPC; a sale done | 7 |
| `craft.*`; smithmagic `fm.*` | Craft N of an item; smithmagic | 7, on demand |
| `sleep`, `fight.delay`, `elapsedTime`, `getTime`, `localTime(tz)`, `os.time` | Wait; how long the run has lasted; the time now (the computer's local time, no time zone) | v1, 4·Play |
| `finishScript`, `bot.stop`, `restartScript(reset)`, `switchScript(name)`, `bot.isRunning` | Finish; **gap**: Start again (the main flow from On start, as the restart mode); Switch to another blueprint | v1, (26), 4·Play |
| `disconnect()` | Log off | 5·Récolte |
| `reconnect()`, `reconnectTo(minutes)` | Reconnected resumes once the player logs in; logging in, **never** (credentials, Shield) | 4·Play; never |
| `editInMemory`, `deleteMemory`, `bot.scriptMemory` | Set, Reset of a memory variable | v1, (14) |
| `files.read/write/readJson/writeJson…` | **out**: memory and shared variables hold a blueprint's state; it writes no file | — |
| `bot.sessionStats()`, `connectionStats()`, `uptime()` | The run's counts; how long the run has lasted | 4·Play, 5·Récolte |
| `print`, `log`, `consoleLines`, `clearConsole` | Notify; the History and the debugger | v1, 4·Play |
| `chat.send`, `sendPM`, channel shortcuts | **never**: a bot speaking to players passes for a present one | never |
| `getPrivateMessages`, `waitForPrivateMessage` | A whisper received, a notification outside the graph; answering it, **never** | 4·Play; never |
| `developer.sendDiscordWebhook` | Notify outside the app | on demand |
| `postRequest`, `getRequest` | **out**: a blueprint makes no network call; D3B's data is the game's | — |
| `developer.sendRawPacket`, `registerMessage`, `bot.sendPacket`, `global.onMessage` | **never**: no untyped escape, every gesture typed and goal-shaped | never |
| `moonbot.accounts`, `account.profile:setProxy`, `scheduleCreation`, `deleteCharacter`, the controllers' "Proxy", "Subscribe", "Character creation" | **never**: account and fleet automation, a proxy per account | never |
| Controllers reading other accounts and starting their scripts | **out**: D3B runs each character's blueprint, any number at once, in the open (ADR 0014); a run reads no other's but by shared variables (7) | — |
| The dashboard's "anti-moderator", the AI replies to whispers | **never**: evading moderation, passing for a player | never |
| `move_zone`, `startBot` (Retro compatibility) | **out**: Dofus Retro's | — |
| `group.*`: `createGroup`, `map.inviteToGroup`, `acceptGroupInvite`, `leaveGroup`, `isLeader`, `isMule`, `getMembers`, `waitForMembers`, `allOnSameMap`, `anyMemberNeedsBank`, `giveToLeader`, `receiveFromMules`, `sendCommandToMules`, `setAutoJoinFight`, `setAutoReady`, `setAutoFollow`, `dungeonTeleportOffer`, `acceptDungeonTeleport` | **gap**: the party's family (Actions, 7): create, invite, accept, leave; follow, join and ready; give and receive; wait for the members; a member needing the bank; tell the members to stop, pause, resume; the dungeon's teleport | 7 |
| `map.players()` | **out**: the players here stay out (2026-11-16, 2026-11-23) | — |
| `map.challengePlayer`, `acceptChallenge`, `declineChallenge` (duels) | **out** until the Kolizeum's design (PvP, step 7 or beyond); a duel offered is refused by default | 7; 4·Travel |
| `map.exchangePlayer` | Give to the master (the party); otherwise **out**, no trade with players | 7 |
| `config.setBankKamas`, `setBankWithdrawKamas`, `addBankKeepItem`, `addBankWithdrawItem`, `addAutoDeleteItem` | Deposit or withdraw kamas; the items kept; restocking; items to destroy (settings) | 5·Récolte |
| `global.getCountFight`, `isInFight` | The run's fights won and lost; in a fight | 4·Play |
| `map.worldDistance` | The distance to a map or a zone | 4·Travel |
| `developer.listGlobalMemory` | Variables shared between characters | 7 |
| `developer.waitForAnyMessage` | **never**: raw messages, no untyped escape | never |
| `config.setConnectionMode`, `setServerId` | **never**: logging in (credentials, Shield) | never |
| `global.username`, `accountTag`, `thisAccountController` | **out**: no blueprint reads the account's identity | — |
| The dashboard's import from an account creator | **never**: mass account creation | never |

The gaps, each now a node of the catalogue above: Take a waypoint, whether a cell is walkable, Choose a proposed
challenge, the party's family, Harvest this map's "at most N", Harvest this element, an item's weight, the Items
selection "of these types", a summon's turn, monsters required and a group's composition, Play another character of
the account, Start again, and an interactive element's record.

## In the app

The shell's parts (`docs/shell.md`); no information is shown twice:

- **Characters** view: the characters the player has played, a closed client's greyed with its blueprint and values
  kept (a change: step 2's view lists open game connections only). From step 4, a row's hover holds Play, Pause and
  Stop, and the view's header Play all and Pause all.
- A **character's tab**: its blueprint (a list, and an arrow that opens it) and its settings above its observed state
  and map (`docs/game.md`), as the prototype laid them out (step 3's PR 11, the owner's choices of 2026-11-16): "No
  blueprint" at first; each setting by its name, its help on hover, the character's own value marked by a bar on its
  left and reset by a button saying the blueprint's value; a Zone by `ZoneField`, a number or percentage in a field
  within its bounds (one out of them marked and put back), a yes or no by a switch, a text by a line, a profession by
  the game's harvesting professions with their icons; a bank and items say their value, tagged "étape 5", until the
  step that uses them brings their editors. The settings come in groups (ADR 0060): the blueprint's own, then each
  block it holds under its name; a block's advanced settings are folded under « Avancé (n) », unfolded while one holds
  the character's own value and left unfolded after; a value the character has not set shows greyed, its source beside
  its name (« valeur de Récolte automatique »), none while the blueprint leaves it to choose; a test holds a block to 3 settings shown and D3B's blueprints to
  6. An offline character's tab holds the same, editable. From step 4: one line saying what it does now (its step, on what, since when), a tick on
  the Pods gauge at the current step's target, and Play, Pause and Stop as the tab's editor actions.
- **Jouer sur…** in a blueprint's header (E6, the owner, 2026-12-01): a menu of the characters played, those in the
  game first with what they run, the others greyed; choosing one stops its run under way, switches it to this
  blueprint (its block settings kept) and plays it from On start, a notification saying what it left. A blueprint
  with problems greys the button, its hover saying how many to fix.
- **Library** view: "Given by D3B", then "Mine"; a row opens the blueprint's editor. A row is its name alone, its
  description or what a copy is based on in its hover, an amber mark with how many problems it has; a right-click
  offers Duplicate and Export…, and on mine Rename (F2 too), its name edited in its row, Enter or leaving saving and
  Escape or a blank leaving it (the owner, 2026-11-17); Import… in the view's header (step 3's PR 22); last, folded, "Ignored": the player's files kept as they are, blueprints' and characters', each
  with why in its hover (the owner, 2026-11-14, mock-up 9). A blueprint's tab is its editor, D3B's read-only and mine
  edited in its graph (step 3's PR 12): on top its name, whose it is, its problems, its description, Duplicate and Export, a click on mine's name or
  description editing it in place, as a zone's name (the owner, 2026-11-17: Enter or leaving saves, Escape or a blank
  name puts it back, a description may be emptied; its id and file stay, so its characters and `.d3b` files keep
  naming it; saved through `edit_blueprint` and undone as the editor's changes); under them My Blueprint (the event
  graph, the functions, the variables with an eye on those set per character, a variable's help and default in its
  hover) and the graph chosen in it, and Details on the right (the owner, 2026-11-14): a node chosen says its sentence,
  its description, the step from which the bot does it, its inputs' values (or "wired"), what an unlinked Failed does,
  its problems, and for an event its priority and its four modes drawn as timelines, the one it has marked; a variable
  chosen in My Blueprint its type, default, bounds, whether each character sets it and its help, how long it lasts and
  the nodes that use it; nothing chosen, the blueprint's problems, each in the player's words. A node with a problem is
  marked in the graph. "Graph | Summary", the tab's editor action in the tab strip (the owner, 2026-11-14), shows the
  **Summary** in the graph's place: a section per event, "On start" first and the others by priority, with their mode;
  its steps numbered as the flow runs them, an action's Failed and an If's True and False numbered under their step
  ("2.1"), and from (v2.3) every output by its role (a Sequence's sub-steps, a Switch's line, a named exit "Si Plein
  :"), a node met again said "Back to 2" (or "Go on to 4" forward), a step's "étape N" tag; the events the game
  forces, when the blueprint leaves them, with their default (a fight by the default AI from step 6, then resume; a
  death stops the run; an unlinked Failed blocks with the reason); then each function from its entry. A step chosen
  shows its node in Details.
- The **blueprint editor** is Unreal's Blueprint Editor in a tab. Graph or Summary are its editor actions; its toolbar holds
  the graph's path, the problems, the character to debug, and Duplicate on a given blueprint, which opens locked. **My Blueprint** on the
  left lists the graphs, functions and variables, an eye on those set per character; the graph is in the centre,
  **Details** on the right. Nodes are sober sentence boxes: an icon coloured by family, the values in the sentence,
  typed pins (a triangle carries the flow, a circle a value, coloured by type), a visible Failed output. A wire dropped
  on the ground, Space or a right-click opens the picker: sentences with their description, what often comes there
  first; an action the bot does not do yet is marked with the step that brings it (the owner, 2026-11-13). "If" is a node with True and False; a function opens in place, its inputs and outputs as nodes. An event's
  Details hold its priority, its re-arming and its four modes, each drawn as a small timeline. **Summary** reads the
  blueprint as sentences. The IPC's `blueprint_graphs` gives the editor each graph's nodes (what each does, its family,
  the step from which it runs, its pins, the values typed and its place) and wires, typed; a blueprint's variables come
  with the Library's list; its problems, each with its kind, graph, node, pin and what it names, an event's priority and mode, a function's
  inputs and outputs, and a variable's bounds, for the Details (PR 8). The editor's changes (step 3's PR 12, the owner's
  choices of 2026-11-16) go through the IPC's `edit_blueprint`, one at a time, each saved at once into a blueprint of
  mine (D3B's are refused, locked), which gives back the graphs and their problems: a wire, checked by what its pins
  carry, in place of the one that fed its input (and of the value typed there) or left its flow output, since an input
  has one value and a flow one way on; a node the picker offers, where it opened, under an id read from what it does
  (`notify`, `notify_2`, `get_zone`), wired to the first pin of its that fits the one a wire dropped on the ground came
  from; nodes moved together, one change; nodes and wires deleted together, a node's wires with it (step 3's PR 13); a
value typed on an input no wire feeds (the owner's choices of 2026-11-17), in Details only, where each such input of a
node of mine is its editor by its type, a setting's (a Zone's field, a number or percentage within its bounds, a
Set's within its variable's, a switch, a line of text, a profession; a bank and items say their value until step 5),
saved when the field is left or Enter pressed, undone as the others, a value back at the pin's default, or a text
cleared, dropped from the file, and a button saying the default putting it back; the blueprint's name and description (`about`, the blueprint's whichever graph shows), a blank name refused.
Undo and redo (the owner, 2026-11-16) are Rust's: `storage` keeps a blueprint of mine as it was before each change
that changed it, 100 at most, for the session and across its graphs, and the IPC's `undo_blueprint` and
`redo_blueprint` write it back whole under the lock every save takes, so the file and the editor never disagree; a
deletion is not confirmed, undo brings it back. In the graph, Delete and Backspace delete the nodes and wires chosen,
and a right-click on a node or a wire offers Delete, which takes the whole selection when the node is in it, as
Unreal's; the keys act with the keyboard in that graph only. Ctrl+Z undoes and Ctrl+Y or Ctrl+Shift+Z redo, read by
the letter typed whatever the keyboard's layout, while the keyboard is in the blueprint's tab, a text field keeping
its own undo; the editor sends one change at a time, so Rust takes them in their order. The Library's right-click offers Delete on mine, which closes its tab. Each graph gives the picker its **choices** (`bot::choices`) with their pins: the catalogue's
  kinds in their place, an event held once never again and a function's entry once, then the blueprint's variables,
  read and written, and its functions called. **My variables** (step 3's (14), the owner's choices of 2026-11-17)
  go through `edit_blueprint` too, the blueprint's whichever graph shows: one created, yes or no and false, under an
  id made from its name that stays when it is renamed ("Nouvelle variable" is `nouvelle-variable`); one changed whole,
  its name, type, default, bounds, help, set per character and memory, a new type dropping the wires of its nodes it
  no longer fits, a default or a Set's value it refuses and bounds it cannot have, bounds changed bringing the default
  within them; one deleted with its Get and Set nodes, without a question; each undone as the others. The characters
  running the blueprint keep the values of their settings that still fit (`bot::carried`), after an undo too, a value
  lost staying lost. "+" on My Blueprint's Variables, in a blueprint of mine, creates "Nouvelle variable"
  and chooses it; Details then edits it, its name, type among the nine, default by its type's editor, bounds for a
  number or a percentage (both emptied for none), whether each character sets it, its help and memory, each field
  saved when left, and "Supprimer la variable". A variable dragged from My Blueprint onto the graph opens a small
  menu at the pointer, "Lire …" or "Écrire …", Ctrl (Cmd) reading it at once and Alt writing it (the owner's choice
  of 2026-11-17, Unreal's); the drag is `@dnd-kit`'s, by the pointer, since the window keeps Tauri's own drop for a
  `.d3b` file, and the picker reads and writes a variable by keyboard. In a graph of mine, a wire
  dragged from a pin is checked by type as it goes: a pin that refuses it says why beside the pointer (another type,
  two ends of one side, a node to itself); dropped on a pin, it is made; dropped on the ground, it opens the picker
  there, as Space (at the pointer) and a right-click do: a search, "Often here" after a Failed (Notify, Wait, Finish),
  after another flow (If, Notify, Wait) or from a value (the first three that take or give it), then every choice by
  family, only what the dragged pin fits, the arrows and Enter choosing. A node dragged keeps its place. A change not
  saved says why, and the blueprint is read again. The graph is drawn with React Flow: each node where the file puts it (a column on the left for those it does not place), its sentence's
  holes filled with what feeds them (a variable's name, a query's own sentence, a source pin's label, a value typed or
  a default), a get as a pill of its type's colour, a wire going back (a loop) out to the right, under its two nodes and into its input from the left (the owner, 2026-11-16), an action the bot does not do yet tagged "étape N", pins and wires
  coloured by type (the owner, 2026-11-14). From step 4, "Debug" a character lights the node at work and its wire; nothing is lit otherwise.
- **World** view: my zones, my routes, then the game's sub-areas, searchable. "My zones" (step 3's PR 20, the owner's
  choices of 2026-11-16) lists mine by name with their maps, matched by the search too; "+" on its header makes
  "Nouvelle zone" on the world the tab shows and opens it there with the brush; a row opens its zone on its world, F2
  or a right-click renames it in its row (Enter or leaving saves, Escape leaves it), and the right-click deletes it to
  the system's trash, closing it on the map; a zone's file kept is listed in the Library's "Ignored". A zone of mine
  open shows on the World tab in translucent amber with a sharp outline, its name, "Zone of mine" and its maps on top
  left, the view fitted to it, and a floating toolbar on top of the map: Select (V), Brush (B), Eraser (E) and Whole
  sub-area (S), their keys taken wherever the focus is while the World tab is the active one, unless a field holds it.
  The brush and the eraser paint by a press and a drag, every map the pointer crosses (those of the world only), with
  the tool the stroke began with, shown as it goes and saved once the button is released (a stroke the system cancels
  is dropped); the right or middle button, or Space held with the main one, moves the map; the hovered map is outlined
  alone. The whole sub-area tool
  outlines the hovered map's sub-area and a click adds it, or takes it away when the zone holds all its maps there;
  Select chooses a sub-area as without a zone, which closes it, as another world does. Details then holds the zone's
  name, edited in place (Enter or leaving saves, a blank one or Escape puts it back), "Zone of mine · <world>", its
  maps, the sub-areas it touches with how many of their maps are its, by that share then by name (the floors of one
  map's coordinates may belong to two sub-areas, and the zone holds them all, so such a map counts in both), whose
  Zone it is, those sub-areas' resources
  together by profession, and Delete, to the system's trash. Ctrl+Z undoes my zones' changes and Ctrl+Y or
  Ctrl+Shift+Z redo them, wherever the focus is in the World tab or the World view but in a field being typed in (the
  owner's choices of 2026-11-17): one history for all my zones, kept by Rust for the session, 100 changes, each written
  at once as the blueprint's (`storage::history`, the IPC's `undo_zone` and `redo_zone`): a stroke of the brush or the
  eraser, a whole sub-area, a rename, a creation (undone to the system's trash) and a deletion (undone by writing the
  zone again from what it held, its copy in the trash staying there); a change that changes nothing is no step, and a
  `.d3b` imported with zones ends the history, so that no step writes over a zone it brought. A step whose zone's file
  is kept as it is (a stray letter) is refused and stays, the changes before it waiting until the file reads again. An
  undo or a redo opens the zone it changed on the World tab, on its world, and closes it once it is gone; the changes
  reach Rust one after the other, so an undo always finds the stroke made before it. The **World tab** shows the world map
  from the data's tiles, at the level the zoom needs, with the client's **hints** as on the C# version (the owner,
  2026-11-13): zaaps, dungeons, auction houses, workshops, banks, class places and transports, each with the client's
  picture, at the zooms that have room for them, one switch per kind, the name on hover. Its tools: select, brush,
  eraser, whole sub-area, route; Details on the right. A Zone setting is chosen in a searchable list or by its target, which opens the map.
  The owner's choices of 2026-11-15 (mock-up 10): the map drawn by hand, its tiles as images moved and scaled, the
  level of tiles the zoom needs; one world at a time, the list of worlds being the tab's editor action, and a sub-area
  of another world switches to it; the view's sub-areas grouped by area in a folded tree, the search unfolding what it
  finds; the sub-area chosen in translucent teal with a sharp outline, the map around it untouched. The IPC's
  `world_atlas` gives the worlds the client shows (origin, a map's size, the image's size, the client's zoom bounds,
  each zoom with its tiles' files) and the named areas' named sub-areas that hold a map, each with its level and its
  maps' coordinates on each world shown. The World view lists the sub-areas under their areas by level, then by name (the
  owner, 2026-11-15), a level on each, the search unfolding what it finds; a click opens the World tab. The World tab (`src/world/`) shows the world its editor action chose, fitted
  to the sub-area chosen in the view, its name, area, level and number of maps on top, or, for one of the 211 no world
  shows (dungeons, houses, hidden worlds), "not on the map" (the owner, 2026-11-15), or the world it is on. The client
  parks at 0, 0 the maps it draws nowhere (1,820 on the Twelve): only those flagged with the priority on the world map
  are truly there, and on a map two sub-areas share, a click and the hover take the one with that priority (the
  owner, 2026-11-16). The map takes the focus: the arrows move it, + and − zoom, 0 fits it again;
  the coarsest level's tiles lie under the others, and the tiles drawn before stay under a level's still loading, so
  zooming or moving never shows the map's background (the owner's report of 2026-11-17: black patches for a few
  milliseconds while zooming); its zoom
  shows bottom left, its buttons bottom right; a map's sub-area and coordinates on hover. The hints (the owner's mock-up 11,
  2026-11-15): the client's pictures, 28 pixels on the screen at every zoom; where two would overlap, the more useful
  kind stays, chosen over the whole world for a zoom so that moving the map never changes it; nine kinds, the picture
  read before the client's category, which mixes the zaaps with the boats and the banks with the taverns: zaaps,
  banks, dungeons, workshops, auction houses, class places, other transports, other places and passages, all shown at
  first (the owner, 2026-11-17, in place of the last two off by default of 2026-11-15); their switches, with each kind's picture and count, behind "Hints" in the tab's editor action, for
  the session; a hint's name, and a dungeon's level, on hover in place of its map's. `world_atlas` gives each world its
  hints by kind, each with its name, coordinates, level and picture's file, the one the client lacks drawn as a dot.
  The game's sub-areas as zones (the owner's mock-up 12, 2026-11-15): a Zone's value is a sub-area's id or a zone of
  mine's (the blueprint's file, `bot::variable`). A Zone setting is a field saying the zone chosen, its area and level;
  a click unfolds a list under it, searched as the World view, "My zones" first by name, with their maps, then
  the sub-areas by area and level, the arrows and Enter choosing (a zone of mine gives `{"zone": id}`, said by its
  name, "Zone of mine" and its maps, or "Zone <id> not found" once gone); its target opens the World tab in a choosing mode, a
  banner saying for what, a map hovered outlining its whole sub-area, one click choosing it and going back to the tab
  it came from, Escape cancelling. A click on the map otherwise chooses its sub-area as the view does, the map staying
  where it is (a drag chooses nothing, nor a click off the maps), and **Details**,
  a column on the World tab's right, says what it is as a zone: its area, level and maps, its resources by profession
  with their icons and levels, how many kinds of monsters live there (their names need a data format the hunt, step 6,
  can bring), and, from step 3's PR 11, whose Zone it is: the characters whose
  blueprint sets a Zone per character that their own value, or its default, makes it ("Zone de Kalyx et Orrin"). `world_atlas` gives each sub-area its resources, the items
  of its `harvestables` that a profession's skill gathers, the loot boxes left out, by profession then level, and how
  many kinds of monsters it lists, with the professions and resources named and their icons' files. The field is
  `ZoneField` (`src/zone/`), which step 3's PR 11 puts in a character's tab; the World store holds the choice on the
  map under way, for whom and what takes the sub-area, and the tab active when it began, brought back when it ends;
  choosing on the map also shows the sub-area chosen there, and a map's hover outlines its sub-area dashed in white.
- The panel's **History** (step 4) follows the active character's tab. The **Protocol** view shows only with the
  "Advanced tools" setting, off by default (step 3's PR 24, [shell.md](shell.md#settings)); step 2's checklist items
  that read the inspector begin by turning it on.

The prototype fixed the model and the layout; each PR polishes its look, the World more beautiful and modern (the
owner, 2026-11-13).

## Storage

One JSON file per object in **Documents/D3B**, a schema version each, written atomically (a character's runs'
memory in `runs/`, [The runtime](#the-runtime)); History kept 7 days; a
`.d3b` file to share a blueprint with its zones and routes (ADR 0015). `storage` reads `blueprints/<id>.json` and
writes it whole (a `.d3b-tmp` file beside it, then a rename); a file that does not read, of a newer schema, or whose
name is not its id, in any case (a copy made by hand: the owner, 2026-11-14), is kept untouched, reported with why,
and never written over, as is one of mine holding the id of one of D3B's. The temporary file is flushed to the disk
before the rename, one save at a time. The folder is the system's documents folder's `D3B`, else the app's data
folder; the IPC lists D3B's blueprints, then mine, and the files kept with a typed reason the interface words.
The **`.d3b` file** (step 3's PR 22, the owner's choices of 2026-11-16, ADR 0018) is one indented JSON, `{"d3b": 1,
"blueprint": {…}, "zones": [], "routes": []}`: its format read first, then the blueprint's own file, read and checked
as one of the folder; then the zones of mine it names (`{"zone": "<id>"}` in a variable's default or a value typed on
a node, in a list too), each its zone's file, read and checked as one of `zones/`; at import a zone with the name,
world and maps of mine under its id is that zone, one whose id a zone or a file of `zones/` holds, in any case, takes a
free one and the blueprint is rewritten to name it, the others keep theirs, never over a file; the zones are written
before the blueprint. Routes stay empty until PR 21 fills them, and a file that holds some is refused by a version
that cannot import them. Export… (a row's right-click in the Library, or beside
Duplicate in its tab) writes it where the player chooses in the system's save dialog, named by the blueprint; one of
D3B's goes as mine based on it, in the player's words, under an id made from its name. Import… (the Library's header),
or a file dropped anywhere on the window, opens a **preview** first, a dialog: the name, description, what it is based
on, the settings per character then the other variables with their type and default, its problems in words, and what
it holds (graphs, nodes, zones, routes); Import puts it among mine under its own id when no blueprint and no file of the
folder holds it, in any case, else a free one, never over a file, and opens its tab; Cancel leaves all as it was. A file
not named `.d3b`, that does not read, not of its shape, or of a newer format or schema is refused with why in a
notification. The dialogs are `tauri-plugin-dialog`'s, called from Rust only: the webview has no permission for them.
A character played is `characters/<server>-<id>.json` (its id carries its server in its low 16 bits,
`artifacts/studies/character-key.md`): its id, name, level, breed, sex, when and on which map it was last seen,
written when it is first known, when who it is changes, on another map a minute after its last write, when
another character takes its connection and when the connection closes, by one writer thread so the protocol never
waits; a file that does not read is kept and listed. From schema 2 (step 3's PR 11; schema 1 reads as a character
without either) it also holds the blueprint the character runs and its own values of its settings, by variable, which
are the player's: a sight in game rewrites the rest and keeps them. The IPC's `set_character_blueprint` chooses a
blueprint, or none, under the same lock, keeping the values of the settings of the same id and type, and
`set_character_setting` sets one, refused when not of its type or out of its bounds, a value set back to its default
or reset dropped, so it shows unmarked (the owner, 2026-11-16). The IPC's `delete_blueprint` sends a blueprint of mine
to the system's trash, its undo history gone, without asking first, as Forget; the characters that run it keep naming
it, their tab saying it is not found, so restoring its file gives it back to them (the owner, 2026-11-16). From schema 3 (PR 23; schema 2 reads as
running a given blueprint's version 1) it notes `blueprintVersion`, the version of D3B's blueprint its settings were
carried to (none for one of mine), and `dropped`, the settings a new version could not keep, which
`dismiss_dropped_settings` clears; choosing a blueprint notes its version and clears them. Forget sends it to the system's trash (the `trash` crate; on
macOS through the file manager, without asking to control the Finder: the owner, 2026-11-14). A character's file is named by a key stable across
servers, from its study (below).
A zone of mine is `zones/<id>.json` (step 3's PR 20, the owner's choices of 2026-11-16): schema 1, its `id`, `name`,
`world` (the game's world map id, the Twelve's 1) and `maps`, its maps' coordinates on that world, each once, in order,
one a line so that a map painted changes one line; every floor of those coordinates counts, and the runtime resolves
them into the game's maps. It is created empty on the world the World tab shows, under an id made from its name as a
copy's is (a number when any file of the folder holds it, in any case), and keeps its id when renamed. The IPC's
`zones` lists them with the files kept; `create_zone`, `rename_zone` (a name of nothing but spaces refused),
`paint_zone` (a stroke: the maps added, or taken away by the eraser, saved at once) and `delete_zone` (to the system's
trash, without asking, as Forget). A file that does not read, of a newer schema, or whose name is not its id is kept
untouched, listed with why, never written over nor sent to the trash.
The app's own settings are `settings.json` at the folder's root (schema 1, step 3's PR 24,
[shell.md](shell.md#settings)), written whole under the same lock; one that does not read gives the defaults, is
reported at start and is never written over.

A blueprint's file (`bot::json`, schema 1, the owner's choices of 2026-11-13; schema 2 from (v2.1), "The language,
v2", a schema 1 file migrated as it is read): its `id`, `name`, `description`,
`version` and `based_on`; its `variables` (`type`, `default`, `bounds`, `per_character`, `memory`, both allowed at once
as in Unreal, and `help`); its `graphs`, an event graph or, with a `function` signature, a function, each a list of
`nodes` and of `wires` from `[node, pin]` to `[node, pin]`. A node does one thing: a catalogue `kind`, or `get`, `set`
or `call` of the blueprint's own variable or function; its `inputs` hold the values typed on pins no wire feeds, and an
event's `event` its priority and mode. Where nodes sit is under `layout`, by graph then node, at the end of the same
file, so a moved node changes only those lines. Ids are lowercase letters, digits, `_` and `-`. A file of a newer
schema, not JSON, or not of its shape (a field missing, unknown or given twice, a node doing two things) is refused; one that reads but does not hold (an id
twice, a wire to no node, a default its type or bounds refuse, a node on a variable or function the blueprint lacks)
opens with its **problems** and cannot run; a node kind this version does not know is one of them.

The **catalogue** (`bot::catalogue`, the owner's v1 list of 2026-11-13) holds 25 kinds by family (v1's; v2.1 adds an event of mine, a return by an exit, a pure function's result and N
minutes, and makes "at least" `≥`, `greater_or_equal`): the events on start,
life below, pods above, a fight starts (forced: the default fight, then resume), died and an action fails (forced:
blocked with the reason); the actions go to a zone, harvest until, go to the bank and deposit all but
(step 4's first slice, `docs/play.md`), hunt until (step 6), and notify; If, Wait, Wait for life (sitting no longer gives life back
faster: the owner, 2026-11-14) and Finish; the queries life %, pods %, level, at least (`greater_or_equal` from (v2.1)),
add and the resources of a profession; a function's entry, done return and failed return. Flow pins are `run` in, `then` out, an action's `done`
and `failed` with its `reason`; a get has `value`, a set and a call their variable's or function's. Rust holds ids
only: sentences, descriptions and icons are the interface's. A wire carries one type, but a percentage feeds a number.
The catalogue adds its problems: a kind unknown or out of place (an event in a function), a priority on a node that
takes none, a value on no input or not of its type, a wire to no pin, the wrong way or of another type, a flow
output wired twice, an input fed twice or by nothing, an event held once (on start, a forced one) held again. v2
(above, "The language, v2") extends this catalogue and the file to schema 2.

## Measure

On Windows x64 by the owner, on what step 3 shows; running a blueprint is measured with step 4's first actions:

1. The Library lists D3B's blueprints; one opens locked, its graph and its Summary readable.
2. Duplicate makes one in "Mine", editable; a node added, linked and saved is still there after a restart.
   The files are in `Documents/D3B/blueprints`, also in a Documents folder OneDrive syncs; on macOS, after its
   access prompt.
3. A character in game gets a blueprint in its tab; a setting changed is marked, its reset clears the mark; a second
   character keeps its own value; both are still there after a restart.
4. The World's map is sharp at every zoom; a sub-area is chosen as a Zone from the list and on the map; a zone painted
   and a route of four anchors are still there after a restart.
5. A `.d3b` exported, then imported on another D3B, shows its preview, then the same blueprint.
6. v2, once (16) declares variables and events of mine: in a blueprint of mine, a While on a goal holding a For each over a list of zones, a Switch on a profession, a
   When on "time ≥ 23:00 AND not in a fight" and an event of mine fired by a timer are drawn without a refused wire
   and read in the Summary as on the owner's mock-up of 2026-11-16; a file of schema 1 opens migrated, its
   "at least" a `≥`.
7. v2: Space opens the picker grouped by intent, "boucle" finds Tant que and Pour chaque; a Wait until dropped shows
   its condition and folds its longest wait under "Avancé", unfolded once set; the Library lists D3B's eight
   blueprints, each without problems and its settings at defaults that work (running them is measured at steps 5
   and 6).
