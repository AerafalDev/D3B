# The keepers' other wordings (D600)

A part of [the decisions](README.md); each decision has one line in [the index](../decisions-index.md). The wordings the
extraction keeps for the dungeons' keepers.

## D600: The extraction knows the keepers' other ways of entering with a key or the keyring, and the pack of 3.7.14.18 is extracted again as format 16

*2026-12-01, a fix from a user's two reports of 30 November (Cache de Kankreblath, dungeon 88, client 3.7.14.18, pack 15),
the owner's go relayed by the lead session for main's last release. Refines D522 and D523.*

- **Found** (the report's capture and journal). The character carried the keyring and 60 keys of dungeon 88; its keeper,
  NPC 2766, asked question 19697 with replies 23588, 23591 and 23592. None was in the pack's lists, so the bot chose none,
  left the dialog and shut the dungeon as « no NPC at the door let the character in », twice. Their French texts are
  "Utiliser la clef et monter.", "Montrer le trousseau de clefs." and "Téléporter les membres du groupe.": the extraction
  knew a key only by "Donner … clef" and the keyring only by "Utiliser le trousseau de clefs".
- **Found** (the npcs table of 3.7.14.18, every reply naming a key or the keyring). Other keepers say "Utiliser la clef.",
  "Présenter la clef et rentrer", "Passer grâce à la clef.", "Accepter et entrer avec la clef.", "Accepter et utiliser la
  clef du labyrinthe.", "Confirmer l'utilisation d'une clef." and, for the keyring, "Montrer le trousseau de clefs.",
  "Utiliser uniquement le trousseau et entrer.", "Accepter et utiliser le trousseau de clefs.", "Accepter et entrer avec le
  trousseau de clefs.", "Confirmer l'utilisation du trousseau de clefs.": about fifteen NPCs.
- **Made.** `DungeonsExtractor` keeps those beginnings too, and "Montrer le trousseau de clefs." only whole, the same words
  beginning a quest's reply. The pack of 3.7.14.18 extracted again holds 182 replies giving a key and 126 using the keyring,
  from 167 and 118; the confirmations are the same 301. Replayed on the report's capture, question 19697 now offers a key
  reply and a keyring reply, and the keyring's is chosen (D523). A published pack is never replaced (D33), and a host keeps
  the pack 15 it has: the pack's format becomes 16, the same layout, published beside 15 on the release `client-3.7.14.18`
  before the app's next release, which embeds it.
- **Rejected.**
  - Any reply naming a key or the keyring: many are a quest's ("Demander une nouvelle clef.", "Prendre la clef.").
  - "Utiliser le trousseau et la clef pour entrer." and "Montrer les plumes, et utiliser le trousseau de clefs.", which
    need more than the keyring, and "Affronter le Minotot et utiliser le trousseau de clefs.", which starts a fight: their
    keepers offer another reply the lists hold.
  - The pack 15 published again: the release tool refuses it (D33), and a host that has one would never read the new.
  - A reply chosen by its place in the dialog when none is known: nothing says which reply of an unknown keeper enters.
