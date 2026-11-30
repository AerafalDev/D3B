# Studio, the blueprints' files

Status: open

Consolidated on 2026-11-30 from `library.md`, `rename-blueprint.md`, `blueprint-update.md`, `d3b-file.md` (ADR 0027):
one section per former file, its text and its measures as they were. The file is measured once every section is.

## Step 3, the Library

**step 3, the Library**, on Windows x64 from `bun run app` on `next` or the next release:

1. the activity bar has "Bibliothèque" under "Personnages"; it lists "Donnés par D3B": Récolte automatique, Récolte
   d'un métier, Chasse (in English after switching the language), and "Les miens", empty at first;
2. click Récolte automatique: its tab says "Donné par D3B · v1 · verrouillé", its description, and its settings:
   Zone à choisir, Banque à 90 %, Banque la plus proche, Garder rien;
3. Dupliquer (the tab's button or a right-click): "Récolte automatique (copie)" under "Les miens", its tab says
   "À moi · basé sur Récolte automatique v1", `Documents/D3B/blueprints/recolte-automatique-copie.json` exists,
   and it is still listed after a restart;
4. a blueprint's tab shows "Mon blueprint" on the left (Graphe d'événements, the variables with an eye on Zone, Banque
   à, Banque, Garder) and the graph: Au lancement → Aller dans [Zone] (étape 4) → Récolter [Tout] dans [Zone]
   jusqu'à [Banque à] de pods (étape 5) → Aller à [Banque] → Déposer à la banque, garder [Garder], then back; Vie
   sous [40 %] → Attendre [90 %] de vie; no node over another; pan and zoom; nothing can be moved or wired;
5. click Vie sous 40 %: Details on the right says its sentence, its inputs (Seuil 40 %, Réarmement 60 %), priority 1,
   and "Interrompre, puis reprendre" marked among the four modes, each drawn; click Récolter: "Le bot le fera à
   partir de l'étape 5" and what an unlinked Échec does; click Banque à in Mon blueprint: Pourcentage, 90 %, de 10
   à 100, set per character, 1 nœud; click the empty graph: "Choisis un nœud ou une variable.";
5b. with the blueprint's tab active, "Graphe | Résumé" sits at the right of the tabs; Résumé shows "Au lancement"
   with steps 1 to 4 (Aller dans [Zone] étape 4 … Déposer à la banque, garder [Garder]) and "Revenir à 1.", then
   "Vie sous [40 %] · priorité 1 · Interrompre, puis reprendre" with Attendre [90 %] de vie, then the three
   defaults (Un combat commence, Le personnage est mort, Une action échoue · par défaut); click step 2: Details
   shows Récolter; Graphe brings the graph back; a character's tab shows no toggle;
6. put a broken file in `Documents/D3B/blueprints` (a stray letter), then show the Library again (Personnages,
   then Bibliothèque): "Ignorés 1" appears folded at the bottom; open it: the file, and why in its hover.

## Step 3, renaming a blueprint of mine

**step 3, renaming a blueprint of mine** (the owner's request of 2026-11-17), on Windows x64 from `bun run app` on
`next` or the next release:

Measured by the owner on 2026-11-17, Windows x64, `bun run app` on `next` 75c2e7b: item 4 passes, and 1 to 3 but for
what was not tried (the description not a button, no "Renommer" in the Library's right-click on it, the file; in 3,
only one of "Renommer" and F2 may have been tried).

1. open Récolte automatique: its name and description are not buttons; right-click it in the Library: no
   "Renommer", and F2 on its row does nothing;
2. open a copy of mine, click its name: a field; type "Mes blés", Enter: the tab's title, the Library's row and
   `Documents/D3B/blueprints/<id>.json`'s `"name"` follow, the file keeping its name and `"id"`; click the
   description, empty it, leave: "Ajouter une description" shows, and the file holds no `"description"`;
   Ctrl+Z (outside a field) puts the description back, then the name;
3. in the Library, right-click it, "Renommer": its row becomes a field, its name chosen; type "Mes bouftous",
   Enter: renamed; F2 on its row, type, Escape: unchanged; F2, empty it, Enter: unchanged;
4. a character running it keeps running it, its tab naming it "Mes bouftous"; export it: the `.d3b` is named
   "Mes bouftous.d3b".

## Step 3, a given blueprint's update

**step 3, a given blueprint's update** ((23)), on Windows x64 from `bun run app` on `next` or the next release:

1. give a character Récolte automatique and set Banque à to 80; quit D3B; in its file
   `Documents/D3B/characters/<server>-<id>.json`, set `"blueprintVersion": 0` and add `"gone": 1` to `"settings"`;
   start D3B: its tab says above its settings "Récolte automatique v1 : ta valeur de gone ne s'applique plus.",
   Banque à still 80, and the file says `"schema": 3`, `"blueprintVersion": 1`, `"dropped": ["gone"]`, no `gone`;
2. close a client: its offline tab shows the same notice; click its ×: the notice goes, and stays gone after a
   restart (`dropped` gone from the file); restart again: nothing changes;
3. choose Chasse, then Récolte automatique: no notice; the file's `blueprintVersion` follows (1), and none for a
   copy of mine;
4. when a release first ships a given blueprint at version 2: a copy made before shows a blue arrow on its
   Library row, its hover and its tab's line saying "son original a une version plus récente, v2"; a character
   running it keeps its values, a notice naming any lost.

## Step 3, the .d3b file

**step 3, the `.d3b` file** ((22)), on Windows x64 from `bun run app` on `next` or the next release:

Measured by the owner on 2026-11-17, Windows x64, `bun run app` on `next` 60cf228: items 1, 2 and 3 pass, and a
`.json` refused (item 5). Not measured yet: item 4, the rest of item 5, and item 6.

1. right-click Récolte automatique in the Library, Exporter…: the system's save dialog offers
   `Récolte automatique.d3b`; save it: a notification names the file; it is indented JSON beginning `"d3b": 1`;
2. on another D3B (or after moving the file away from `Documents/D3B`), Importer… in the Library's header, choose
   the file: the preview shows its name, description, "Basé sur Récolte automatique v1", Zone, Pods and Banque under
   "Réglages par personnage" with their defaults, no problem, and what it holds; Annuler: nothing in "Les miens";
3. drop the file on the window, Importer: it joins "Les miens" as `recolte-automatique` and its tab opens, its graph
   the same as the given one's; import it again: `recolte-automatique-2`, the first untouched;
4. export one of mine with the Exporter button of its tab, import it: the same nodes, wires, values and layout;
5. drop a `.json`, a `.d3b` cut in half, and one whose `"d3b"` is 2: each is refused with why (not a .d3b, its line
   and column, a newer D3B), and nothing is added;
6. paint a zone `Blé` of three maps, set it as the Zone default of a blueprint of mine, export it, delete the zone,
   import the file: `Blé` comes back with its three maps and the blueprint names it; import it again: the same zone
   is reused, no `ble-2`; paint a fourth map on `Blé`, import once more: a zone `ble-2` holds the three maps and
   the new blueprint names it, `Blé` keeps its four.
