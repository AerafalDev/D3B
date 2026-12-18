# The transfer into the bags, and the items a hunt keeps out of the bank (D634, D635)

A part of [the decisions](README.md); each decision has one line in [the index](../decisions-index.md). The transfer it widens is
[D550 to D552](d550-d552-bank-chest-transfer.md), its list take [D580](d580-bank-list-takes.md), the equipment kept
[D592](d592-keep-equipment.md), the fight for items [D623 to D627](d623-d627-fight-by-items.md).

## D634: The transfer may take from the bank into the bags, in one opening, at most counting what the bags already hold

*2026-12-18, outside the roadmap's steps, asked by the owner for a behavior gathering every bounty map's fragments: « get 1 of
each piece in the bank on the inventory so it can keep track of the progress without having to go to the bank every time ».*

- **Why.** No activity nor node took objects out of the bank and left them in the bags: the transfer went only between the bank
  and the guild's chest, every take followed by a put.
- **Made.** `TransferDirection.BankToBags`. A round opens the bank, takes what the settings choose and the pods hold, the list
  and the stacks alone as from the bank to the chest (D580), and leaves: what it took is where it goes, counted as moved and
  noted as the character's own, and the transfer is done, one round. What the pods leave in the bank stays there, since no put
  frees them. With `AtMost`, the amount is what the bags end up holding: what they held before counts, so that "at most 1"
  leaves one of each item in the bags whatever the run before brought. `EmptyBagsFirst` is passed by: it would bank what the
  transfer is to bring. A take a cut left carried is already where it goes, so a run on the same connection puts nothing back.
- **Rejected.** A goal option of the fight for items taking its goals out of the bank: each step of a behavior would walk to
  the bank for its own goals, where one transfer at the start takes them all; the transfer serves any profile.
- **Tested** on the fake game (one opening taking what the bags lack, the bags' own counted; the list for stacks taken whole; a
  bank holding nothing the bags lack ends it at once). Not seen in game.

## D635: A hunt's profile names the items and the types of items it never banks, whatever it deposits

*2026-12-18, the same ask: « when it banks items into the bank, it banks everything except for map pieces and archmonster souls ».*

- **Why.** A hunt deposited its loot or everything but what is worn (D236), the equipment kept apart (D592): neither left in the
  bags the fragments a fight for items gathers, nor the captured souls.
- **Made.** `FightSettings.KeptTypes` and `KeptItems`, empty by default so that a profile stored before banks as it did, both
  advanced in the editor, hidden when the hunt goes on full. `FightActivity.Keeps` says them with the equipment, so that neither
  the bank nor the guild's chest gets them, and a master's group's bank leaves them with each member as D592's. Bags full of them
  end the run as bags full of the equipment kept do.
- **Not made.** The same on the harvest and the dungeons: the owner asked for a hunt's behavior.
- **Tested** in the activity (the types and the items kept, the rest banked) and the settings (advanced). Not seen in game.
