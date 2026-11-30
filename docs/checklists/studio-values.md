# Studio, the values

Status: open

Consolidated on 2026-11-30 from `v2-4-values.md`, `node-values.md`, `my-variables.md` (ADR 0027): one section per former
file, its text and its measures as they were. The file is measured once every section is.

## Blueprints v2.4, the values

**Blueprints v2's (v2.4), the values** ([bot.md](../bot.md#the-values-v24)), on Windows x64, in a copy of mine
(nothing acts in the game before step 4): (1) Space: the group "Conditions et calculs" lists the comparisons, ET, OU,
NON, the Si … : … sinon …, the arithmetic, the draws, the lists, Texte and Joindre; (2) a `… < …` placed: drawn
compact, "<" in its middle, no head, its inputs unlabelled; 80 typed on its second input shows as a chip beside its pin,
gone once a wire feeds it; its whole sentence on hover; (3) Pods % wired into that `<`, the `<` into a Tant que: the
graph's and the Summary's sentence read "Tant que Pods % < 80"; a variable Récoltes into a `+` with 5, the `+` into a
`×` with 2: the `×` reads "(Récoltes + 5) × 2"; an ET of three inputs reads "… ET … ET …"; (4) a `÷` with 0 typed on
its divisor: the Library counts one problem, "L'entrée … divise par 0 : le personnage serait bloqué."; a 0 that comes
by a wire is no problem; (5) an ET's "Ajouter une entrée" adds a third input, the right-click on it "Retirer" removes
it and its wire, greyed at two; a Liste likewise, from one; (6) a Texte, "Récolté {n} en {temps}" typed in Details'
"Modèle du texte" and left: the pins `n` and `temps` appear; renaming `{n}` drops its wire; a Prévenir fed by it reads
the template filled; (7) a Si … : … sinon … typed by the wire into its first value, the other value's pin takes the
same type; (8) D3B's blueprints show any value they hold compact and read-only, a Texte's template shown, not editable;
(9) the app in English: the same nodes read "AND", "While Pods % < 80" and "(Récoltes + 5) × 2";
(10) `cargo test --manifest-path src-tauri/Cargo.toml -- --ignored the_owners_game_captures_run_v2s_values` with
`D3B_CAPTURES` set: it passes, no run blocked but by a death.

## Step 3, values typed on a node's inputs

**step 3, values typed on a node's inputs** (the owner's request of 2026-11-17), on Windows x64 from `bun run app`
on `next` or the next release:

Measured by the owner on 2026-11-17, Windows x64, `bun run app` on `next` 75c2e7b: item 1 passes, and 2 and 3 but for
what was not tried (the Library's count of problems, the file, "Zone" and "Pods" saying "relié"). Not measured yet:
item 4.

1. open Récolte automatique and choose "Récolter": Details says its inputs' values, no field;
2. in a copy of mine, add a Prévenir and choose it: Details shows "Texte" as a field; type "Objectif atteint",
   press Enter: the node's sentence says it, the Library's count of problems drops by one, and the file
   `Documents/D3B/blueprints/<id>.json` holds `"inputs": {"text": "Objectif atteint"}`; Ctrl+Z (outside the field)
   takes it back, Ctrl+Y puts it again;
3. choose "Récolter": "Zone" and "Pods" say "relié", without a field; add "Attendre … de vie" from the picker and
   choose it: set "Vie" to 101: the field is marked and put back when left; set 80: a button "Revenir à la valeur
   par défaut (90 %)" shows; click it: 90 %, and the file holds no `life` on that node;
4. add "Écrire Banque à" (Banque à is bounded from 10 to 100): 5 is refused, 50 kept; add "Aller dans …": its
   "Zone" is the Zone field, its target choosing on the World's map and coming back to the blueprint's tab; clear
   a Prévenir's text and press Enter: its value goes and its problem comes back.

## Step 3, my variables

**step 3, my variables** ((14)'s first PR, the owner's choices of 2026-11-17), on Windows x64 from `bun run app` on
`next` or the next release:

Measured by the owner on 2026-11-17, Windows x64, `bun run app` on `next` 75c2e7b: item 5 passes, and 2, 3 and 6 but
for what was not tried (the file, the help line, the bounds narrowed to 0 to 4000, Escape, a click only choosing,
Récolte automatique's variables). Not measured yet: items 1 and 4.

1. open Récolte automatique: no "+" on Variables, its variables do not drag, Details only says them;
2. in a copy of mine, "+" on Variables: "Nouvelle variable" joins the list, chosen, Details showing its fields;
   name it "Objectif", type Nombre, default 5000, bounds 0 to 10000, "Réglage par personnage" on, an help line:
   each is in `Documents/D3B/blueprints/<id>.json` at once (`"id": "nouvelle-variable"`), and Ctrl+Z (outside a
   field) undoes them one by one;
3. give the copy to a character: its tab shows "Objectif" at 5000; set it to 7000 there, then in the editor narrow
   the bounds to 0 to 6000: the character's 7000 goes (its file holds no `objectif`) and its tab says 5000; narrow
   them to 0 to 4000: the default becomes 4000;
4. Space on the graph: the picker offers "Objectif" and "Écrire Objectif"; add both, wire "Objectif" into
   "Attendre … min", type 3 on "Écrire Objectif", then make Objectif a Texte: the wire goes, the 3 with it;
5. "Supprimer la variable": it goes with its Lire and Écrire nodes and their wires, without a question; Ctrl+Z
   brings all back.
6. drag "Objectif" from My Blueprint onto the graph: its name follows the pointer, and a menu "Lire Objectif" /
   "Écrire Objectif" opens where it is dropped; Escape closes it; drag again with Ctrl held: a Lire node at once,
   where it was dropped; with Alt: an Écrire node; a click on "Objectif" still only chooses it; in Récolte
   automatique, its variables do not drag.
