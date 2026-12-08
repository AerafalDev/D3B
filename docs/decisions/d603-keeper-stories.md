# The keepers who tell a story (D603)

A part of [the decisions](README.md); each decision has one line in [the index](../decisions-index.md). How the door's and
the exit's talks get through an NPC who tells a story before its reply comes.

## D603: A keeper or an exit's NPC who tells a story first is heard out by its single replies, at most 12 a talk

*2026-12-01, a fix from the owner's report of 1 December ("the bot failed to enter Astrub beach dungeon"), the owner's choice of
the rule. Refines D522, D524, D526 and D600.*

- **Found** (the owner's journal of 1 December and the `NpcQuestions` and `NpcOutcomes` of their `d3b.db`, app 1.4.0, pack 16).
  At the door of the Château Ensablé, dungeon 19, map 190056961, the character carried the keyring; the one NPC there, Captain
  Igloute (NPC 798), asked question 3281 with the single reply 2936, "Écouter la suite.", in no list of the pack. The bot
  chose none, left the dialog and shut the dungeon, « no NPC at the door let the character in », twice. The owner then
  entered by hand: questions 3281 to 3288 each offer one reply no list names ("Continuer à écouter.", "Poursuivre la
  discussion." and so on), then question 3289 offers the key's 2944, the keyring's 6617 and the group's teleport 11177, the
  keyring's leading to the confirmation 20328 and the first room.
- **Found** (the same run). After the boss the character came to map 193730560, of the dungeon's sub-area, Igloute standing
  there too. The bot took his exit reply 2945, "Se laisser faire.", then question 3291 offered the single reply 2946, "Se
  sauver en courant.", in no list: the bot left the dialog and the run failed, « no NPC of the last map let the character
  out ». The owner's 2946 led to the door's map.
- **Found.** Once, carrying a key, Igloute's question 3281 offered 2936 and 38230, "Préciser que vous voulez entrer dans le
  Château Ensablé.", which leads to the key's reply and the confirmation but offers no keyring's.
- **Made.** `DungeonDoors`, at the door and at the exit, takes a question's single reply that no list of the pack names when
  none of the replies it would choose is offered, at most 12 times a talk with an NPC (`MostStoryReplies`), Igloute's door
  needing 8. Several unknown replies are still left, as D600 leaves them, and so is a single reply a list names that the
  character cannot use, such as a key's without the key. A keeper turning the character away with one reply is answered,
  the dialog ends where it stands, and the dungeon is shut as before (D524). A story heard out at the door that takes the
  character elsewhere than a room of the dungeon shuts it too: whoever told it was no keeper, and the door tried again would
  send the character away for ever. Nothing in the pack changes.
- **Rejected.**
  - The first reply when no known one is offered (the lead's first proposal): it covers Igloute's question 3281 with a key
    carried, the story always first, but it is the choice by place D600 rejected, and on an unknown keeper it may take a
    quest's or the group's teleport. The owner chose the single reply.
  - The extraction naming Igloute's story replies, or "Préciser que vous voulez entrer": a new pack format for one keeper,
    and 38230 would spend a key where the keyring opens the door (D523).
  - The dialogs the host learned (`KnownNpcs`, D383) walked to the door's reply: only what a player went through is known,
    so the first visit would still fail.
- **Left.** With a key carried, question 3281's two unknown replies still shut the door; not measured whether 38230 comes
  with the key alone or with the story heard once.
