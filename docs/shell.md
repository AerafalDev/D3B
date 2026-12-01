# The shell

The app's interface is rebuilt from scratch in VS Code's layout, one piece at a time, each decided with the owner and
shown to him before the next (the owner, 2026-11-12). The step-2 interface it replaces was removed (#185).

## Colours, type and sizes

Every colour of the interface is a token of `src/index.css`, VS Code's Dark Modern for the shell's own (the owner,
2026-11-12), and since U2 every other colour too (the owner, 2026-12-01): grounds (`selected`, `active`, `raised`,
`surface`, `overlay-edge`, the shell's `bar`, `editor`, `popover`, `input`), states (`success`, `warning`,
`destructive`, `error`, GitHub's, the same for a run's dot, a character's row and an icon), `notice`, `close` and
`icon`, the world's `sea`, `teal`, `amber` and `violet`, a character map's `map-*`, and a blueprint's `family-*` and
`type-*`; shadows as `shadow-float`, `-node` and `-key`. Near variants were merged into one token, so a few tints
moved slightly. A colour written anywhere else in `src/` but a test, a hexadecimal value (in a Tailwind arbitrary class
or not), a CSS colour function or a shade of Tailwind's default palette such as `teal-400`, fails `bun run rules`
(`scripts/tokens/`); black and white stay allowed, and a named CSS colour is left to review.

Type, radii and sizes follow (the owner, 2026-12-01): three type sizes, `text-small` (11 px), `text-ui` (13 px, VS
Code's, the body's) and `text-title` (15 px); a label's `tracking-label` (0.04 em); the theme's radii (`rounded-sm`
to `-4xl` from `--radius`, and Tailwind's own `rounded-xs`, 2 px), the arbitrary ones brought to the nearest, within a
pixel; and every size on Tailwind's
spacing scale, a quarter of a rem a step (`h-6.5` is 26 px, `w-85` 340 px), the same pixels as before. A Tailwind
arbitrary value of one length (`h-[26px]`, `rounded-[5px]`, `text-[11px]`) fails the same rule; `calc()`, `clamp()`,
`min()`, percentages and grid templates stay, and the shadcn registry's components (`src/components/ui`) keep their
own lengths. A canvas reads a token's value from the page
(the character's map); an SVG icon takes a class rather than a `color`, which Lucide writes into an attribute.

## The one picker

Every choice among the game's data takes one picker (U4, the owner's mock-up of 2026-12-01,
`src/components/picker/`): a field saying the choice, its icon and detail, and under it, never in a dialog, a list
searched by name, in groups, each line with its icon and detail, walked by the arrows, chosen by Enter or a click,
closed by Escape, scrolling whatever its length (`main`'s #468, a picker that stopped at about fifteen entries).
The caller filters its groups by the text typed, or asks the back end with it. Today the item, the zone and the
profession settings, and the graph's node picker, which opens its list (`PickerSearch`) where the node goes; the
monsters, NPCs, routes and cells take it as they come.
A dialog stays for a confirmation, and a menu (`Select`) for a few fixed choices: a variable's type, a Switch's
cases, a character's blueprint.

## Words

Every visible word goes through the glossary and the `common` namespace (U5, the owner, 2026-12-01), and the French
says « tu » (ADR 0031); `bun run rules` checks all three (`scripts/words/`):

- `src/i18n/glossary.json` names, for each notion, the word each language says and the words it never says: a
  blueprint is never a « plan », a route never an « itinéraire », a « trajet » or a « parcours ».
- A short label (three words at most, no interpolation) alike in every language is written once, in
  `locales/<language>/common.json`, and read as `t("common.…")`; a key read at run time (`blueprint.type.${type}`)
  points at it with i18next's nesting, `"$t(common.zone)"`. Two keys alike leave `common` the day a language tells
  them apart, as Spanish's « entendidas » and « entendida » took the Protocol's « understood » out. Sentences stay their context's, and the nodes' and the
  bundled blueprints' words are data.
- Every language says the informal « you » (the owner, 2026-12-01): French refuses « vous », « votre », « vos »,
  « veuillez » and the imperatives in « -ez »; German its capitalised « Sie », « Ihr » and « Ihnen »; Spanish « usted »;
  Portuguese (Brazil's) « o senhor », « a senhora » and « vós ».

## First steps

While a first step is still to do, the editor area's watermark shows them in its shortcuts' place (E8, the owner,
2026-12-01; `src/onboarding/`, through the shell's `welcome` contribution): the relay ready, Dofus found (its build),
a first character seen, a blueprint chosen for one, each ticked live from what the app knows and nothing saved, the
next one to do saying how. Gone once all are done, back if one falls back (the relay stopped). Where the relay is
unsupported (macOS and Linux for now) its two steps are left out. The client's build is read as the relay starts: a
client installed after D3B shows at the next start, which its step says.

## The fake host

In a browser, `bun run dev` runs on a fake host (U7, the owner, 2026-12-01; `src/host/`): Tauri's `mockIPC` answers
the back end's commands and events from a small world invented by hand (one isle, two areas, four sub-areas, two
professions, a few items, three characters, one zone), so that every screen can be used without Rust or the client.
Nothing in it comes from the client, so it is committed. What is done there (a zone painted, a character played) stays
in memory and starts again at each reload; a run says it runs and does nothing, there being no game. The status bar
says « Faux hôte » on the left. The shipped app never runs it: `main.tsx` imports it only in a `DEV` build outside
Tauri, so a release holds only its status label, which says nothing there. D3B's own blueprints are the back end's own views of them, which `cargo test` writes to
`src/host/given-blueprints.json` as it writes the bindings (`ipc::studio::fake_host`); one duplicated becomes mine,
which the editor changes in memory as `bot::edit` does but simpler: it renames, moves, adds (from the picker, with
what each kind takes, wired by its first pin that fits the one dragged), wires (a flow output keeps one wire, a value
input one wire and no typed value), deletes and sets values and texts, and undoes and redoes them, an edit that
changes nothing being no step; it leaves the problems as they were and refuses the other edits (the variables, the
options). The kinds' extras come in the same file. A command it does not answer yet rejects, as the back end does, saying so.

## Layout

VS Code's, part for part (`src/shell/`):

- **Title bar** (35 px): the app's icon and menus, the command centre, the layout toggles, and on Windows the window's
  buttons, drawn by the app since the window has no frame there (`src-tauri/tauri.windows.conf.json`, which repeats the
  main window's entry since Tauri replaces the array whole; a test keeps the two equal). The window keeps its shadow,
  which rounds its corners on Windows 11, and the window-state plugin restores everything but its frame, which former
  versions saved. Everything in the bar but its controls drags the window, and double-clicked maximises it. On macOS
  and Linux the system keeps its frame and buttons; on macOS its menu bar holds the menus, so none is drawn. The menus
  hold only what works: File, Exit; View, the palette, the three parts,
  Advanced tools and the runs' notification, each checked while on. Measured by the owner on Windows 11
  (2026-11-12): our frame only, rounded corners, drag, double-click, the window's buttons.
- **Activity bar** (48 px, left): one entry per view of the primary side bar, a 20 px
  Lucide icon (Characters: a person, the owner's pick of 2026-11-13); the view showing is a rounded pill, and choosing it again hides the side bar, as in VS Code. Today:
  Characters, then the Library (Lucide's `library-big`, the owner's mock-up 9 of 2026-11-14).
- **What the areas contribute** (the owner, 2026-11-30): the shell names no area. Each area that adds to it has its
  own `src/<area>/contributes.ts`, found by `import.meta.glob` (`src/shell/contributions.ts`): its editors by the name
  `openEditor` gives them, with their actions; its side bar's views, placed by their order; its panel's views, placed by their order, an
  advanced one shown only with Advanced tools; its status bar's items, left or right; and what stays mounted beside
  the shell (a dialog, an effect); and its welcome, shown in the editor area's watermark in the shortcuts' place while
  its hook says so (the first steps). A test keeps every name given once.
- **Primary side bar** (300 px, left), **panel** (260 px, under the editor area), **secondary side bar** (300 px,
  right): each resizable, and hidden by its header's button or VS Code's keys (Ctrl+B, Ctrl+J, Ctrl+Alt+B); the
  title bar's toggles or the View menu. Hidden by a command, a part keeps its size for its return; dragged
  below its minimum it hides, and reopens at its last size before a command hid it, else at its minimum. Shown or
  hidden by a command, it slides open or closed in 200 ms (none when the system asks for less motion); a drag follows
  the pointer. Parts keep their pixel size when the window is resized; the editor area takes the rest. As in VS Code,
  the secondary side bar starts hidden. The primary side bar's header names its view, and the view may add to it after
  its name; a part without a view says its views come with the features. The panel's views are the protocol inspector,
  "Protocol" ([protocol.md](protocol.md#the-inspector)), its counts and tools sharing the header's one line, shown only
  with **Advanced tools** on (below); and the characters' **History** ([bot.md](bot.md#the-runtime), B9b), always.
  With more than one view, their names are tabs in the panel's header, as VS Code's, the view the player or an area
  chose shown, else the first (the owner, 2026-12-01). The panel starts hidden; with Advanced tools on, it
  opens as a connected character's tab becomes active (a click on its row in the Characters view, or on its tab):
  closed by hand, it stays closed while tabs change, until a click on a character online in the Characters view; a
  character whose client is closed never opens it (the owner, 2026-11-17).
- **Editor area**: tabs and splits by `dockview-react`. An editor opens by `openEditor` (one tab per id; opening it
  again brings its tab forward). With no editor open it shows the app's mark in relief and the main shortcuts, these
  only when it is at least 480 px wide. At the right of a group's tabs, VS Code's **editor actions**: those of the
  editor its active tab holds (`EditorActions`, the owner, 2026-11-14): a blueprint's "Graph | Summary", the World's
  list of worlds.
- **Tabs** (`EditorTab`, the owner's choice from mock-ups, 2026-11-12): an icon, the title, a close button; the active
  tab rises from the strip with rounded top corners on the editor's ground and merges into it, without a blue line;
  the strip lies on the frame's ground so the active tab stands out, the others' text dimmer.
- **Status bar** (22 px, `src/shell/status-bar/`), the owner's layout "A" from mock-ups (2026-11-13), as VS Code's:
  the app's state on the left, its context on the right. Left, the app's name and version after its one accent, a
  small blue dot (the name alone until the back end answers, and in the browser preview), then the relay
  ([relay.md](relay.md#in-the-app)). Right, the game data:
  a library icon and "Client 3.7.13.17", or its yellow warning and "No game data"; then, once an update is
  downloaded, the offer to restart into it ([updates.md](updates.md#pieces)), the bar's one button. An item is an icon and a
  short label, grey; colour only marks a problem. An item with details takes the focus and opens a hover as VS Code's
  rich ones: sections of lines set apart by a rule, the first brighter, the others grey. A hover never repeats what
  the bar already says (the owner, 2026-11-13), not even as a title: the data's build has none; no data has its reason.
- **Command palette** (Ctrl+Shift+P, or the command centre): every command with its shortcut, itself included,
  filtered as one types, under the title bar, dimming nothing behind it; "Toggle advanced tools" ("Afficher ou masquer
  les outils avancés") has no shortcut.
- **Shortcuts** are written as the platform and the language do (`Ctrl+Maj+P` in French, `⌘⇧P` on macOS).

## Settings

The app's own settings, apart from a character's (the owner, 2026-11-16, for step 3's PR 24): no Settings view yet,
which comes when there are several; each setting is a command of the palette and an entry of the menus.
`settings.json`, at the root of the player's folder (`Documents/D3B`, [bot.md](bot.md#storage)), holds them all, with
its schema (1), written whole by `storage` as every file there; a setting missing from it takes its default, and a
file that does not read gives the defaults, is never written over, and a notification at start says why. A setting is saved the moment it
changes (`set_app_settings`, off the webview's thread, one save after another so the last change is the one kept); one
that cannot be saved holds for the session, and a notification says why. The front
end reads them once at start (`app_settings`, `src/shell/app-settings.ts`); the browser preview keeps the defaults.
A setting changed before that read lands keeps the player's value, the read bringing the others, and the saves wait
for it, so no default is written over the file. Two settings so far: Advanced tools, off by default, and the runs'
notification (B6, [bot.md](bot.md#the-runtime)), on by default. Each has its row in View, which a test holds: a
setting the file holds with no row fails it (ADR 0060).

- **Advanced tools** ("Outils avancés"), off by default: the Protocol view (above). Turned on, the panel
  slides open only if a connected character's tab is active (the owner, 2026-11-17); off, it stays as it is, showing the History, which is no close
  by hand. The inspector follows the frames even while off, so turning them on shows the
  session's frames (the owner, 2026-11-16).

## Look

The owner's "2 / 3 sober" (2026-11-12), chosen from mock-ups: VS Code's layout with its parts as discreet islands.

- **Islands**: each part (side bars, editor area, panel) is a card with 6 px corners and a faint 1 px edge (`#232323`),
  5 px from the next on the window's frame (`#111111`; 3 px at first, the owner asked for a little more room), the
  title, activity and status bars lying on the frame. The gaps turn blue under the pointer, as VS Code's sashes.
- **Colours**: VS Code's Dark Modern, the parts `#181818`, the editor `#1f1f1f`, text `#d6d6d6` and `#a8a8a8`; the
  blue accent `#0078d4` kept rare; a problem's text VS Code's error red `#f48771` (`--error`). Dark only: nothing switches to a light theme.
- **Shapes**: the activity bar's active entry is a rounded pill, not VS Code's blue line; a list's selection is a
  rounded grey row; tabs as above.
- **Inter** at 13 px (`@fontsource-variable/inter`, OFL-1.1, the owner's go).
- **Lucide's icons** for every icon (the owner, 2026-11-13, replacing the JetBrains icons chosen on 2026-11-12):
  `lucide-react`, ISC, already the shadcn components'; `src/icons/icons.ts` names those in use. Drawn grey (`#ced0d6`)
  with a 1.5 px stroke; colour only for a warning (yellow), an error (red) and the update offer (orange). The one
  exception: the window's buttons on Windows draw Windows 11's own glyphs, 10 px with a 1 px line (the owner,
  2026-11-13).
- **Licences**: the font's, Lucide's and those of every other package and crate the app bundles ship in its packages
  as `THIRD-PARTY-NOTICES.txt`, beside the app (the owner, 2026-11-13; [updates.md](updates.md#third-party-notices)).
  The interface does not show it yet.
- No part ever shows a native scrollbar while it resizes; a scrollbar, where content scrolls, is VS Code's: 10 px, no
  arrows, a translucent thumb.

## Next

Features one at a time, the owner choosing which and how each looks: the characters list, a character's details, the
world map, the blueprint editor, the history. The stores (`src/characters/`, `src/relay/`)
are followed again by the first feature that shows them.

## Tests

Vitest and Testing Library: the shortcuts (each part, a field focused, the palette, the key taken from the webview),
their labels per platform and language, a part's hide button, the title bar (the window's buttons on Windows only,
restore once maximised, no menus on macOS, each toggle pressed while its part shows, the command centre, File > Exit
through the close request, View's checked parts, the panel's toggle and View's Panel without Advanced tools, View's
Advanced tools turning them on and off and saved), the app's settings (off and the panel hidden at start, read at
start leaving the panel closed, on leaving it closed and off leaving it as it is, the browser preview asking nothing, a save failed holding for the session and saying why,
no folder, saves sent one after another, a file kept said at start, a read ending after a change dropped, a read
failed), `settings.json` (no file, read back with its schema,
a missing setting's default, a newer or malformed file kept and never written over), the Windows window's config against the main one, the palette (its
commands, filtering, running one, the panel's offered without Advanced tools, an advanced command only with them), the shortcuts (Ctrl+J toggling
the panel without Advanced tools), the panel's views as tabs (the one shown selected, a click showing another, a
single view named with no tab), the Protocol panel's opening (closed at start, opened by
a connected character's tab and not without Advanced tools, nor by a closed client's, another editor or none, a close
by hand holding while tabs change, a click on a character online reopening it and an offline one not, Advanced tools
turned on opening it only with such a tab, turning them off forgetting a close by hand, a client connecting under its
tab), the activity bar (its pressed entry, hiding and showing the side bar), an
editor's tab (its title followed, its close), the status bar (the name alone before the back end answers, the
version and the data's build without a hover, no data and its reason in the hover, the relay after the version), the
relay's item (nothing before its status, grey arrows, red once off, its hover from the keyboard) and its hover's lines, the
update's offer (nothing until downloaded, the restart once chosen, its notes and the warning in its hover, none when
it has nothing to add, no second choice while installing) and the app's info (asked once, not in the browser
preview, asked again after a failure), and a part's collapse and slide against a fake panel (starting hidden,
first opening at its default size, hide and show, the 200 ms slide, two quick toggles, a drag below the minimum). The
layout itself is checked in the browser preview, not in happy-dom, which has no layout.
