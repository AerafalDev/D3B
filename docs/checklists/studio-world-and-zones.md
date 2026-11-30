# Studio, the World and my zones

Status: open

Consolidated on 2026-11-30 from `world.md`, `zones-painted.md`, `zones-undo.md` (ADR 0027): one section per former file,
its text and its measures as they were. The file is measured once every section is.

## Step 3, the World

**step 3, the World**, on Windows x64 from `bun run app` on `next` or the next release. Measured by the owner on
2026-11-17: items 1 to 11 pass; item 8 then changed at the owner's request (every kind ticked at first). Measured by
the owner on 2026-11-17, Windows x64, `bun run app` on `next` 75c2e7b: item 12 passes, and 8 but for what was not
tried (the pictures on the map, unticking, "Tout cacher", "Tout montrer", Incarnam's list).

The checklist:

1. the activity bar has "Monde" under "Bibliothèque"; its view lists "Sous-zones du jeu" by area, folded, each
   area with its count; a click on Astrub unfolds it, its sub-areas by level, then by name;
2. type "foret" in the search: the areas holding a matching sub-area unfold, the others go; a nonsense word says
   "Aucune sous-zone ne correspond.";
3. click Forêt d'Astrub: the World tab opens on "Monde des Douze" (its editor action), the forest in translucent
   teal with a sharp outline, fitted in view, "Forêt d'Astrub" then "Astrub · niv. 20 · N cartes" on top left;
4. the map is sharp at every zoom from 20 % to 100 % (the wheel, + and − on the focused map, the buttons); dragging
   moves it; hovering a map says its sub-area and coordinates; 0 or the fit button frames the forest again;
5. choose Incarnam in the editor action: its map shows; click an Incarnam sub-area in the view: it shows there;
6. a sub-area no world shows (a dungeon) is greyed with a crossed pin, its hover saying "Pas sur la carte"; clicking
   it says so on top of the map;
7. (with format 4's data, `bun run data:fetch 3.7.13.17`) on the Twelve's map, the hints' pictures stand on their maps, the same size at every
   zoom, more of them as it zooms in, none overlapping, and dragging never changes which are shown; hovering a zaap
   says "Zaap" and its coordinates, a dungeon also its level;
8. "Indices" beside the worlds lists the kinds the world holds, each with its picture and count, all ticked,
   "Autres lieux" and "Passages" too (the owner, 2026-11-17), their pictures on the map; unticking Zaaps takes them off the map with the menu still open; "Tout cacher"
   and "Tout montrer" do what they say; Incarnam's list has only its own kinds;
9. with nothing chosen, Details on the right of the World tab says "Choisis une sous-zone dans la vue ou sur la
   carte."; choose Forêt d'Astrub in the view: Details says "Forêt d'Astrub", "Sous-zone du jeu · Astrub", Niveau
   20, Cartes 68, Monstres 8 sortes, then Ressources: Bûcheron, ten woods from Bois de Frêne 1 to Bois d'Orme 180,
   each with its icon, and Alchimiste, five plants from Ortie 1 to Orchidée Freyesque 80;
10. click a map of another sub-area: it turns teal, the forest no longer, the card and Details follow it, and the map
   stays where it was; dragging the map chooses nothing; a click on the sea changes nothing; a dungeon chosen in the
   view says "Pas sur la carte" beside Cartes;
11. (the owner's report of 2026-11-16, fixed) choose Route des âmes in Incarnam: only its row of 7 maps turns teal,
   and hovering 0, 0 no longer says Dofus Games, which is greyed "Pas sur la carte" with the Taverne and Beta; a
   dungeon of the Twelve (Donjon des Bworks) is greyed too, and no longer frames Village d'Amakna; "Indices" and the
   worlds' menu are the same height.
12. (the owner's report of 2026-11-17, fixed) zoom in and out with the wheel from 20 % to 100 % and back, quickly,
   then drag the map far at 100 %: no part of it ever shows black, even for an instant; a part not loaded yet shows
   blurred, then sharp.

## Step 3, my zones painted

**step 3, my zones painted** ((20)), on Windows x64 from `bun run app` on `next` or the next release, with format 4's
data:

Measured by the owner on 2026-11-17, Windows x64, `bun run app` on `next` 60cf228: item 1 passes, and 2 to 5 but for
what was not tried (Space with the main button, V then a click, F2, Renommer, a blank name or Escape, the file's
form); a zone of mine is listed first in a character's Zone field. Not measured yet: choosing it there (item 6), its
deletion (7) and a file kept (8).

1. the World view says "Mes zones" above the sub-areas, "Aucune zone : « + » en peint une."; click "+": "Nouvelle
   zone" appears with 0 carte, the World tab opens on the world it showed, the brush pressed in the toolbar on top,
   "Nouvelle zone" and "Zone à moi · 0 carte" on top left, Details with its name and "Aucune : peins ses cartes.";
2. press and drag over Forêt d'Astrub: each map crossed turns amber as the pointer goes, the sea stays as it was;
   release: the row says N cartes; the right button and Space with the main one move the map without painting;
3. E, then drag over painted maps: they go; S: hovering outlines a whole sub-area; click Champs d'Astrub: all its
   maps turn amber; click it again: they go; V, then click a sub-area: it is chosen, the zone and toolbar go;
4. type a name in Details' field, Enter: the row and the top left follow; a blank name or Escape puts it back;
   F2 on the row and Renommer in its right-click do the same in place; Details lists Forêt d'Astrub with its share
   ("12/68") and the Bûcheron's woods;
5. restart D3B: the zone is there with its maps, in `Documents/D3B/zones/nouvelle-zone.json`, one map a line;
6. in a character's tab, Zone lists it first under "Mes zones" with its maps; choose it: "<name> · Zone à moi · N
   cartes"; the World tab's Details of the zone says "Zone de <the character>";
7. right-click the row, Supprimer: it goes to the system's trash, the map closes it, the character's Zone says
   "Zone nouvelle-zone introuvable"; put it back from the trash and restart D3B: everything is back;
8. put a stray letter in a zone's file: the Library's "Ignorés" lists it, and it is never written over.

## Step 3, undo and redo of my zones

**step 3, undo and redo of my zones** (the owner's request of 2026-11-17), on Windows x64 from `bun run app` on
`next` or the next release, with format 4's data:

Measured by the owner on 2026-11-17, Windows x64, `bun run app` on `next` 75c2e7b: items 1 and 2 pass, and 4 and 6 but
for what was not tried (the file and the trash, the stroke undone at once). Not measured yet: items 3 and 5.

1. "+" makes "Nouvelle zone"; paint two strokes with the brush, then a whole sub-area with S: Ctrl+Z three times
   undoes the sub-area, then each stroke, one stroke a step; Ctrl+Y twice and Ctrl+Shift+Z once bring them back;
2. rename it in Details, then Ctrl+Z on the map: the old name is back in the row, the top left and Details; while
   typing in the name's field, Ctrl+Z undoes the typing only;
3. click a row of "Mes zones" in the World view, then Ctrl+Z there: the change is undone the same way;
4. delete the zone from its row: Ctrl+Z brings it back, open on the map with its maps, its file in
   `Documents/D3B/zones` again (its copy stays in the system's trash); Ctrl+Y deletes it again;
5. make a second zone on Incarnam and paint a stroke, then open the first zone on the Twelve: Ctrl+Z undoes the
   stroke, the map going to Incarnam with the second zone open; Ctrl+Z again removes it, sent to the trash, and
   the map closes it;
6. a stroke then Ctrl+Z at once, quickly: the stroke is undone, never the change before it; restart D3B: Ctrl+Z
   undoes nothing (the history lasts the session).
