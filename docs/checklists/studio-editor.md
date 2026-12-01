# Studio, the editor

Status: open

Consolidated on 2026-11-30 from `v2-2-editor-reads-it.md`, `v2-3-flow-kinds.md`, `graph-delete-undo.md`,
`character-blueprint.md`, `advanced-tools.md` (ADR 0027): one section per former file, its text and its measures as they
were. The file is measured once every section is.

## Blueprints v2.2, the editor reads it

**Blueprints v2's (v2.2), the editor reads it** ([bot.md](../bot.md#the-editor-reads-it-v22)), on Windows x64, in a
copy of mine: (1) add "≥": its pins hollow grey; drag "N minutes"' output onto A: accepted, the pins turn violet;
drag Life % onto B: refused while dragging; (2) delete that wire: "≥" untyped again; in Details choose Heure on B
and type 23:00: the node turns the time's violet, its file holds `"options": {"type": "time"}`, Ctrl+Z undoes it;
(3) a variable "Mes objets", Objet, Liste: its pill square; search "ble", add two items with their icons; (4) a
Carte variable: its target opens the World, a hover outlines one map, a click picks it, "5,-18 · Champs d'Astrub";
with a character online, "Où est <perso>" picks its map, an inside too; (5) a Zone variable "Par niveau": paste
`1-49: Forêt d'Astrub` and `40-80: Champs d'Astrub`: two rows, the overlap marked and the variable with a problem;
change 40 to 50: the problem goes; "Copier en texte" then paste it back: the same table; (6) in Récolte
automatique (D3B's), nothing editable, the pins drawn the same; (7) add a Séquence: "Alors 1", "Alors 2"; "+
Ajouter une sortie": "Alors 3"; wire all three, right-click "Alors 2", "Retirer": the third's wire moves up to
"Alors 2", Ctrl+Z puts it back; in Details, the Séquence's outputs, × on "Alors 2" by the keyboard alone (Tab,
Enter) does the same; add a Selon, choose Métier as its cases' type in Details and add Bûcheron and Mineur: two
outputs "Bûcheron" and "Mineur", then Sinon; add Bûcheron again: marked and the blueprint with a problem; × on a
case removes it with its wire; a right-click on "Alors 1" of a Séquence of two offers "Retirer", greyed, never
"Supprimer"; on D3B's blueprints, no "+", the cases listed;

## Blueprints v2.3, the flow's kinds

**Blueprints v2's (v2.3), the flow's kinds** ([bot.md](../bot.md#the-flows-kinds-v23)), on Windows x64, in a copy of
mine (nothing acts in the game before step 4): (1) Space, type "boucle": Répéter, Tant que, Pour chaque and Sortir
de la boucle; (2) a Sortir de la boucle wired after On start: the Library counts one problem, "Sortir de la boucle
n'est dans le corps d'aucune boucle."; moved into a Répéter's body: the problem goes; (3) the Summary of On start →
Répéter 3 → body: Attendre que Vie % ≥ 90 (au plus 5 min), Trop long → Prévenir; then Selon Métier with Bûcheron
and Mineur; reads "Répéter 3 fois", "À chaque tour :", "Attendre que … (au plus 5 min)", "Trop long :", "Bûcheron
→ … · Mineur → … · Sinon → …"; (4) an Essayer jusqu'à 3 fois around a call of a function of mine: "Essai :" and
"Si tous les essais échouent :"; an Au plus 1 fois reads "Une seule fois", a wire into its Réarmer "Réarmer N.";
Alterner reads "D'abord → … · Ensuite → …"; (5) `cargo test --manifest-path src-tauri/Cargo.toml -- --ignored
the_owners_game_captures_run_v2s_flow` with `D3B_CAPTURES` set: it passes, no run blocked but by a death;

## Step 3, deleting and undoing in a blueprint's graph

**step 3, deleting and undoing in a blueprint's graph** ((13)), on Windows x64 from `bun run app` on `next` or the
next release:

Measured by the owner on 2026-11-17, Windows x64, `bun run app` on `next` 60cf228: item 6 passes, and 2 to 5 but for
what was not tried (Ctrl+Shift+Z, Delete with the Library's list focused, a right-click inside a box, two nodes moved
together undone in one step, the file following each change, after a restart). Not measured yet: item 1, and Ctrl+Z in
the picker's search (item 4).

1. open Récolte automatique: a click on a node then Delete or Backspace removes nothing, a right-click on a node
   offers no "Supprimer", Ctrl+Z changes nothing;
2. duplicate it and open the copy: click "Récolter", press Delete: it goes with its four wires, at once, without
   a question; Ctrl+Z (the key Z of the keyboard's layout, AZERTY's too): it comes back where it was, with its
   wires; Ctrl+Y: it goes again; Ctrl+Shift+Z after a Ctrl+Z does the same; choose a node, click the Library's
   list, press Delete: nothing goes;
3. Shift and drag a box around two nodes (or Ctrl and click the second), then Backspace: both go with their wires;
   one Ctrl+Z brings both back; right-click inside the box: "Supprimer" deletes both; move two nodes dragged
   together, then Ctrl+Z: both go back in one step;
4. right-click a node: "Supprimer · Suppr" deletes it; right-click a wire: "Supprimer" deletes that wire alone;
   right-click the empty graph: the picker opens, no menu; type in the picker's search and press Ctrl+Z: the text
   is undone, not the graph;
5. make three changes, close the tab and reopen it: Ctrl+Z still undoes them, one at a time, and the file in
   `Documents/D3B/blueprints/<id>.json` follows each; restart D3B: Ctrl+Z undoes nothing;
6. give the copy to a character, then right-click it in the Library: "Supprimer" (absent on D3B's) sends it to
   the system's trash without asking and closes its tab; the character's tab says "Blueprint <id> introuvable";
   restore the file from the trash and reopen the Library: it is back, and the character runs it again with its
   values.

## Step 3, a character's blueprint and settings

**step 3, a character's blueprint and settings** ((10)'s Zone field and (11)), on Windows x64 from `bun run app` on
`next` or the next release, with format 4's data:

Measured by the owner on 2026-11-17, Windows x64, `bun run app` on `next` 60cf228: items 1, 3, 4, 6 and 8 pass, and 2,
5 and 7 but for what was not tried (the arrow opening the blueprint's tab, "Zone de A et B", the file's schema and an
older file still reading). Not measured yet: item 9.

1. play a character: its tab says "Blueprint", "Aucun blueprint" in the list, its arrow greyed, no setting; then
   its state and map as before;
2. choose Récolte automatique: Zone "À choisir", Banque à 90 %, Banque "La plus proche" and Garder "Rien", both
   tagged "étape 5"; the arrow opens the blueprint's tab; the help of each setting shows on hover;
3. Banque à: type 5, leave the field: it turns red, then 90 again; type 80, Enter: a blue bar on its left and a
   reset button "Revenir à la valeur du blueprint (90 %)"; click it: 90, the bar gone; type 90 again: no bar;
4. click Zone: the list unfolds under it, "Mes zones" first, then the sub-areas by area and level; type "foret",
   arrows and Enter choose Forêt d'Astrub: the field says "Forêt d'Astrub · Astrub · niv. 20", marked; its target
   opens the World tab with a banner for the character, a hovered map outlines its whole sub-area, one click
   chooses it and the character's tab comes back with it; Escape on the map cancels and comes back too;
5. in the World tab, choose Forêt d'Astrub in the view: Details says "Zone de <the character>"; a second character
   given the same Zone: "Zone de A et B"; another sub-area: no "Zone de";
6. set Banque à to 80, then choose Récolte d'un métier: the Zone and Banque à 80 are kept, marked; Métier "À choisir" lists the harvesting
   professions with their icons, by name; choose Bûcheron: marked; choose "Aucun blueprint", then Récolte
   automatique again: back to its defaults;
7. a second character keeps its own values; restart D3B: both kept, in `Documents/D3B/characters/<server>-<id>.json`
   (`"blueprint"` and `"settings"`, `"schema": 3` since (23)); a file written before keeps reading;
8. close a character's client: its offline tab shows the same block, and a setting changed there is kept when it
   plays again;
9. duplicate Récolte automatique, give it to a character, then delete its file by hand and restart D3B: the list says "Blueprint
   <id> introuvable" and no setting shows.

## Step 3, Advanced tools

**step 3, Advanced tools** ((24)), on Windows x64 from `bun run app` on `next` or the next release:

Measured by the owner on 2026-11-17, Windows x64, `bun run app` on `next` 60cf228: items 1, 2, 3 and 5 pass, and 4 but
for the palette's command, not tried. The owner then asked for the panel closed by default and opened by a character
online (2026-11-17), measured below. Not measured yet:

4. "Afficher ou masquer les outils avancés" in the palette: Advanced tools turn off and the panel closes; restart:
   they stay off;
6. write `{"schema": 9}` in `settings.json` and restart: a notification says the file is kept as it is and why,
   and Advanced tools are off; turn them on: a notification says the setting holds until D3B closes and why, and
   the file is unchanged.

## Settings by block (ADR 0060)

**A character's settings by block** ([bot.md](../bot.md#in-the-app)), on Windows x64: (1) a character running
Récolte automatique: Zone first, then « BANQUE » above Banque à, Banque and Garder, no « Avancé »; (2) switch it to
Chasse: the same block, its values kept; (3) a screen reader names the group « Banque »; (4) back on Récolte
automatique, Banque à, Banque and Garder greyed, « valeur de Récolte automatique » beside their names, the Zone none; set Banque à to 70: its source
goes and its reset comes; (5) choose « Aucun blueprint », then Chasse: 70 is still there (the block's settings kept, #565).

## Play on a character from the editor (E6)

**« Jouer sur… »** ([bot.md](../bot.md#in-the-app)), on Windows x64, two characters in the game: (1) open Chasse:
« Jouer sur… » lists them first, with what they run, a closed client greyed; (2) choose one running Récolte
automatique: it stops, switches to Chasse, its bank settings kept, and starts; a notification says « … arrête Récolte
automatique et lance Chasse »; (3) in a copy of mine with a problem, the button is greyed, its hover saying how many.

## First steps (E8)

**The first steps** ([shell.md](../shell.md#first-steps)), on Windows x64, with a new player folder: (1) D3B started
before Dofus: « Premiers pas » under the logo, the relay and Dofus ticked, « Un premier personnage vu » saying how;
(2) start Dofus and log in: the step ticks at once; (3) choose a blueprint for the character: the list goes and the
shortcuts come back.

## U2's tokens (2026-12-01)

**The look after U2** ([shell.md](../shell.md#colours-type-and-sizes)), on Windows x64, beside a build of before
2026-12-01 if at hand: (1) the states keep their colours: a selected row, a hovered button, a run's dot (running,
paused, blocked), a problem's amber, an error's red; (2) the World's map colours (my zones, the sub-areas, the hints)
and the graph's families and pin types as before; (3) the type sizes read the same: the status bar, a node, a tab's
title; (4) nothing too tight or clipped where a size became a step of Tailwind's scale (a node's pins, the tabs).
