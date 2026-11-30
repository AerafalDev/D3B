# The equipment kept out of the bank (D592)

A part of [the decisions](README.md); each decision has one line in [the index](../decisions-index.md).

## D592: The hunt, the harvest and the dungeons keep the equipment the character does not wear out of the bank and the guild's chest, whatever they deposit, a profile setting on by default, a group's followers keeping theirs too

*2026-11-30, outside the roadmap's steps, the owner's « whenever my character banks, it should not bank equipments »; a setting
on by default rather than a fixed rule, and the transfer left as it is, the owner's choices between the two the session put.
Refines D80, D459, D529 and D568. Builds D552.*

- **Found.** No profile could leave the equipment out: the hunt's default, `FightDeposit.Loot`, banks every drop of its fights,
  the gear the monsters drop included; "All but what is worn" (`AllButWorn`), the hunt's and the harvest's, banks every piece of
  gear the character does not wear; a group's followers give their master every stack they do not wear (D442), which the master
  then banks. A journal of the owner's « Hunt meat » profile shows it banking 26 stacks on 2026-11-30.
- **Made.** `KeepEquipment`, a flag of the hunt's, the harvest's and the dungeons' profiles, in their bank section, on by default;
  a profile stored before reads it on. On, the activity's `Keeps` says yes for a stack of the inventory's equipment tab
  (`StoredItems.IsEquipment`: category 0, amulets to shields, weapons, pets and mounts, Dofus and trophies, D552's measure), and
  its `Deposits` says no for what it keeps, so the bank and the guild's chest, the harvest's own chest and the guild's, never get
  it. As `Keeps` is what a master's group's bank asks (D529), the master deposits none of its own and its followers give it none of
  theirs. An item the tables lack is not equipment: the storage answers for it, as before.
- **Full of what it keeps.** A character still full once banked ends its run, as D519 left it (`IsFinal`, never restarted, so no
  loop): when the character would no longer be full without the equipment its profile keeps, the hunt and the harvest say that
  equipment fills the bags, which only the player takes out (`FailStillFullEquipment`), else what they said before; the dungeons
  end it as before (`Next.StillFull`).
- **Not changed.** The transfer between the bank and the guild's chest (D550 to D552, D564, D575), whose profile picks its
  categories, equipment among them, on purpose; its first step still empties the bags into the bank, gear included, the owner's
  choice.
- **Not measured.** Seen on the fake game only (`StoredItemsTests`, `FightActivityTests`, `HarvestActivityTests`,
  `DungeonActivityTests`, `GroupGiftsTests`, the modules' tests). To see in game: a hunt with the default loot that drops gear, the
  bank asked for the rest only; a hunter's bags filling with the gear it keeps over a long run, the run then ending, which the
  card says.
- **Rejected.**
  - A fixed rule, no setting: the owner's choice was a setting, so that a profile may still bank its gear.
  - A third value of the deposit's choice, such as "The loot but the equipment": two choices, and a third for the harvest, where
    one flag says it for all of them and for the group's bank.
  - Leaving the equipment out in `StoredItems.IsDeposited`, which every deposit asks: no profile could bank its gear any more,
    and the followers would still give theirs to a master that could not bank it.
  - Keeping the equipment in the transfer's first step too: the owner left the transfer as it is.
