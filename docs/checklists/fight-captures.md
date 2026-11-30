# Step 6, the fights captured: the tournament server, then monsters

Status: waiting

**Waiting on the tournament server**: the owner cannot connect to it for now (2026-12-01); the account there has
characters of level 200, four or more connected at once. These captures are what the fight's reading, the bench and
the AI are tested on ([now/fight.md](../now/fight.md)): the C# version's fight captures hold ten classes, mostly at
low levels, no invisible fighter, no throw and few portals. Never paste or show a capture: it holds the
account's ticket. Send back only each file's name and the notes below.

**How to record.** From `bun run app` on `next` with `D3B_RECORD` set to an absolute folder
([protocol.md](../protocol.md#captures)), PowerShell: `$env:D3B_RECORD = "C:\captures\fights"; bun run app`. Nothing
of D3B plays: you play every character by hand. For each item, start a new fight and write one line in a text file
beside the captures: the item's number, the time (your clock, to the minute), the classes on each side, and anything
odd ("the throw was refused", "the portal did not teleport"). One fight may cover several items: write each number.

## 0. Before anything

1. The tournament server is reached through D3B: a capture is written, and the character's tab shows it live or
   says its build has no pins.
2. Its client build is the one `next`'s data is for (the Protocol panel's header, or the capture's name): if it
   differs, say which; the captures still serve the reading, the bench waits for the build's data.
3. Whether it has monsters (a zone, a dungeon, a training dummy) or only duels between players: say which. If only
   duels, every item below is played 2 against 2 (A and B against C and D); part "Against monsters" waits for the
   usual server.
4. Whether challenges, placement and "ready" work in a duel as in a fight against monsters.
5. Which classes you can make or play there at level 200: part 3 needs each of the 19, four at a time.

## 1. The five subjects first (one session)

1. **Invisibility, an enemy**: a Sram against you turns invisible (Invisibilité), walks, casts while invisible, is
   hit by a zone spell aimed at cells where it might be, then shows again. Twice, once ending its turn invisible.
2. **Invisibility, an ally**: the same Sram on your side; your other character plays while it is invisible. The Sram's
   double, cast once, and hit.
3. **Summons**: an Osamodas summoning several creatures, each playing its own turn, one killed; a Sadida's tree and a
   doll; a Xélor's dial; a Roublard's bombs set off; a Steamer's turret; the common Chaferfu, cast by two classes.
4. **Glyphs and traps**: a Féca's glyphs, an enemy walking into one and ending its turn in one, a glyph that ends; a
   Sram's traps, an enemy walking onto one and pushed onto one; a Huppermage's runes, then Runification.
5. **Carry and throw**: a Pandawa carrying an ally (Karcham), then an enemy, throwing each (Chamrak), the carried one's
   turn, and a drop; a carry tried on a fighter in the state Enraciné or Pesanteur, to see the refusal.
6. **Portals**: an Eliotrope setting two, then three, then four portals; a walk ending on a portal, a walk passing
   over one; an enemy pushed onto one; a spell cast through the portals; the portals at the next turn.

## 2. Moves and states (one session)

1. Pushes: a long one against a wall, one into another fighter, an attraction; a teleport, a swap of places, a
   symmetric teleport (Xélor, Steamer), a Iop's leap.
2. Effects later or on a trigger: a poison over turns, an effect when hit, a glyph or state ending on its own.
3. States: a Pandawa drinking, Sobre then Saoul; a Forgelance throwing its lance, the lance hit, then recalled; a
   state that forbids weapon blows (the Pandawa's, `main`'s D511), then a weapon blow tried; a dispel on a fighter
   with several buffs.
4. AP and MP removed, dodged and not; a fighter at 0 MP; one going below 0 AP.

## 3. Every class (one or two sessions)

One fight of at least four turns per class, 2 against 2, casting each of its spells once if it can: Féca, Osamodas,
Enutrof, Sram, Xélor, Ecaflip, Eniripsa, Iop, Crâ, Sadida, Sacrieur, Pandawa, Roublard, Zobal, Steamer, Eliotrope,
Huppermage, Ouginak, Forgelance. The C# version's captures lack the Osamodas, Sram, Xélor, Ecaflip, Eniripsa,
Sadida, Roublard, Steamer and Ouginak: those first.

## 4. Against monsters (the usual server, if the tournament server has none)

1. A monster turning invisible; a monster summoning; a group of monsters of four or more against one character.
2. The Chaferfu and a class's summon against monsters.
3. A fight lost, a fight fled, a fight won with a summon still alive.
4. Mount and soul captures, as ADR 0024 asks ([bot.md](../bot.md#the-fight-6combat)): a net worn against wild mounts,
   a soul stone against an archmonster.
5. For the groups later, if four characters are at hand: four entering one fight, one joining late, one placed and
   readied by hand.
