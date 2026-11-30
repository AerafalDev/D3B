# Step 6, the fights captured on the owner's characters

Status: open

**The owner's usual characters, on the usual server** (the tournament server is out of reach, the owner, 2026-12-01):
these captures cover only their classes and levels. They are what the fight's reading, the bench and the AI are
tested on ([now/fight.md](../now/fight.md)), beside the C# version's fight captures (ten classes, mostly at low levels:
Féca, Enutrof, Iop, Crâ, Sacrieur, Pandawa, Zobal, Eliotrope, Huppermage, Forgelance). Never paste or show a capture:
it holds the account's ticket. Send back only each file's name and the notes below.

**How to record.** From `bun run app` on `next` with `D3B_RECORD` set to an absolute folder
([protocol.md](../protocol.md#captures)), PowerShell: `$env:D3B_RECORD = "C:\captures\fights"; bun run app`. Nothing
of D3B plays: you play by hand. For each item, start a new fight and write one line in a text file beside the
captures: the item's number, the time (your clock, to the minute), the classes and levels on your side, the monsters,
and anything odd ("the throw was refused", "the portal did not teleport"). One fight may cover several items.

## 0. Before anything

1. Your characters at hand: each one's class and level, and how many you can connect at once.
2. The client's build (the Protocol panel's header, or the capture's name): if it is not the one `next`'s data is
   for, say which.

## 1. The subjects first, with the classes you have

1. **Summons**: the common Chaferfu, cast by two classes; a class's own summon if one of yours has it; a summon
   killed; a fight won with a summon still alive.
2. **Glyphs**, if you have a Féca: its glyphs, a monster walking into one and ending its turn in one, a glyph that
   ends.
3. **Runes**, if you have a Huppermage: its runes, then Runification.
4. **Carry and throw**, if you have a Pandawa: carrying an ally (Karcham), then a monster, throwing each (Chamrak),
   the carried one's turn, a drop; a carry tried on a fighter in the state Enraciné or Pesanteur, to see the refusal.
5. **Portals**, if you have an Eliotrope: setting two, then three, then four portals; a walk ending on one, a walk
   passing over one; a monster pushed onto one; a spell cast through them; the portals at the next turn.
6. **Invisibility, from a monster**: if you know a monster that turns invisible within your levels, a fight against it.

## 2. Moves and states

1. Pushes: a long one against a wall, one into another fighter, an attraction; a teleport, a swap of places, a Iop's
   leap, with the classes you have.
2. Effects later or on a trigger: a poison over turns, an effect when hit, a state ending on its own.
3. States: a Pandawa drinking, Sobre then Saoul; a Forgelance throwing its lance, the lance hit, then recalled; a
   state that forbids weapon blows (the Pandawa's, `main`'s D511), then a weapon blow tried; a dispel on a fighter
   with several buffs.
4. AP and MP removed, dodged and not; a fighter at 0 MP; one going below 0 AP.

## 3. Each class you have

One fight of at least four turns per character, casting each of its spells once if it can, at its level.

## 4. Fights as they come

1. A group of monsters of four or more against one character; a fight lost, a fight fled.
2. Mount and soul captures, as ADR 0024 asks ([bot.md](../bot.md#the-fight-6combat)): a net worn against wild
   mounts, a soul stone against an archmonster.
3. For the groups later, if several characters are at hand: all entering one fight, one joining late, one placed and
   readied by hand.

## What stays without a capture

The Osamodas, Sram, Xélor, Ecaflip, Eniripsa, Sadida, Roublard, Steamer and Ouginak, and any class you do not play;
a Sram's invisibility, an invisible ally; the glyphs, runes, carry and portals of a class you do not have; the spells
of levels your characters have not reached. These are covered by situations built from data format 7 on the bench,
marked inferred, never verified, until a capture comes.
