# Fighting by items (D615 to D618)

A part of [the decisions](README.md); each decision has one line in [the index](../decisions-index.md). The fighting activity it
grows is [D236](d209-d252-step-9.md), its automatic place [D166](d126-d175-step-6.md), [D245](d209-d252-step-9.md) and
[D391](d390-d392-step-9.md), the pack's formats [D25](d024-d033-step-2.md) and [D139](d126-d175-step-6.md), the criteria a bot
answers [D71](d064-d090-step-4.md).

## D615: A fight profile may fight for items: goals of an amount each, counted in the bags and the bank, the bank read when the activity banks and remembered per account

*2026-12-03, outside the roadmap's steps, asked by the owner (« fight until the character holds 50 of X, 750 of Y and 1225 of
Z »), in a session started by the lead's; the owner chose among three options. Builds on D236 and D405.*

- **Asked.** A third mode beside `Automatic` and `Chosen` (D236): the profile names items and an amount of each, and the bot
  finds which monsters drop them, goes where they live, and stops once every goal is met.
- **Decided.** A goal counts what the character's bags hold and what its account's bank holds. The goal items go to the bank
  as any loot. The bank is known only while it is open (`CharacterState.Storage`): the activity reads its goal items there at
  each banking, and, at a run's start, goes to the bank once when the bags alone do not meet every goal. What it read is kept
  per account in D3B's database, so that a new run starts from it; the bank's count is then the last read plus what the
  activity deposited since.
- **Rejected.** The bags alone with the goal items kept out of the bank: 1,225 of a resource can weigh thousands of pods and
  end the run "still full once banked" (D129). The bags alone with the items banked: a goal could only be met between two
  bankings.
- **Made.** `FightMode.Items` and `FightSettings.Goals`, a list of `ItemAmount` (a new setting kind, written
  `[{"Item":303,"Amount":750}]`, each item once, 1 to 100,000). `FightGoals` counts an item in every stack of the bags, worn or
  not, plus the `BankLedger`, one per host, which holds per account what its bank held when last read: `Banking.BankAsync`
  takes a callback told the open bank once the stacks are in, before it is left, and a master's group's bank tells the
  activity the same through `BotActivity.OnBankRead` after each deposit (D452). At each step the activity counts the goals,
  visits the bank first when no run read the account's yet and the bags alone miss one, and ends once each is met. The
  storage's `BankRecorder` keeps the ledger in a table `Banks` (migration `Banks`), read back before the host starts.
- **Debt.** The bot does not know the server: an account playing on two has two banks, which the ledger counts as one. Only a
  fight for items reads the bank into the ledger, and once a run has read an account's bank the next ones do not visit it
  first: what leaves or enters it between two reads is not seen, the player's own moves and the bot's other activities' alike,
  such as a transfer taking the goal items to the guild's chest (D560), and a run may then end with a goal it believes met.
- **Tested.** `FightForItemsTests` on the fake game (the bank read first, then the run done once bags and bank hold the goal;
  the bank read once the stacks are in, the bags' goal items counted in it; the attack with the bank known; the counts),
  `BankRecorderTests` (the next run knows the last read).

## D616: The place of a fight for items is the sub-area that brings the most progress per fight, summed over the goals still unmet

*2026-12-03, the same session, the owner's choice among three options. Refines D166, D245 and D391.*

- **Decided.** Each sub-area the character may enter holding monsters it can face (none whose lowest grade is above its
  level, as D166's worth) is scored by the drops of its monsters: for each goal still unmet, the items a monster met there
  is expected to drop (the mean, over the sub-area's monsters, of their chance at the mean of their grades), divided by the
  items the goal still lacks; the score is their sum. The sub-areas are ranked by it, those with at least ten maps shown first
  (D245), and drawn by the rotation (D391); the ranking is made again each time a goal is met.
- **Why the sum of shares.** It weighs 50 of a rare drop against 1,225 of a common one by what each still lacks, prefers a
  place that serves several goals at once, and turns to the next goals by itself as the first ones are met.
- **Left out.** The character's prospecting, the challenges' bonus and the group's size scale every place alike; how often a
  monster of a sub-area is met is not in the client's data, so each listed monster counts alike.
- **Rejected.** One goal at a time in the profile's order: it walks to two places for goals one sub-area serves together.
  The places serving the most goals first: it ignores how rare a drop is, a place with two drops at 0.5 % beating one at 60 %.
- **Made.** `DropPlanner.Rank` scores the sub-areas through `HuntingGround.RankBy`, which `HuntingGround.Rank` now uses too;
  the activity draws its rotation from it when the place is automatic, and draws again when a goal is met. With a place chosen
  or a zone, the goals only say when to stop. The profile editor's preview ranks the places the same way for each character,
  each goal lacking whole.
- **Tested.** `DropPlannerTests` (the most per fight, the weight of what each goal lacks, a monster above the level or left
  out, the ranking with a goal met) and `FightPreviewsTests`. Not tested: the activity drawing its place again when a goal is
  met, which the fake game's single sub-area cannot show.

## D617: A drop's condition is kept and answered when a bot can; one it cannot answer counts at its chance and is said; a goal nothing can drop is set aside

*2026-12-03, the same session, the owner's choice among three options. Builds on D71.*

- **Measured** (the installed client 3.7.14.18, `MonstersDataRoot`, a probe kept out of the repository). Of 13,567 drops,
  8,645 carry a condition. Of the 2,795 items dropped by the monsters that live in a sub-area, 1,518 have a drop with no
  condition, 167 a condition `D3B.Engine.Criteria` answers (level, objects held, professions, subscription, place), and 1,100
  only conditions it cannot: quests, and codes of the server, the season or the date (`Ms`, `Mt`, `Sc`, `Sv`, `DD`, `ST`, ...).
  Among those 1,100 are 319 resources, 242 of them behind `Ms=0` and `Mt=0` or `Mt=1` alone, whose meaning is not measured.
- **Measured again** (the installed client 3.8.2.5, 2026-12-08, its pack of format 18 and a probe kept out of the repository).
  Of 13,899 drops, 8,815 carry a condition. Of the 2,802 items dropped by the 1,711 monsters that live in a sub-area, 1,543
  have a drop with no condition, 151 a condition D3B answers, 1,108 only conditions it cannot, among them 317 resources,
  203 of them behind `Ms` and `Mt` alone; none drops only at chance 0. The decision holds unchanged.
- **Decided.** The pack keeps each drop's condition as the client writes it. The planner answers it with what the bot knows of
  the character and the place: a condition that fails leaves the drop out, one that holds or that the bot cannot answer counts
  the drop at its chance. The profile editor marks an item that drops only under a condition D3B cannot check, and an item no
  monster drops; the run's journal says the first once, and sets aside a goal no monster the character may face can drop, the
  others going on; the activity ends when only such goals are left.
- **Rejected.** Counting a condition it cannot answer as never met: it leaves out 319 resources, most behind two codes that may
  well hold in ordinary play. Refusing such an item in the editor: the same loss, said earlier.
- **Made.** `Criterion.IsAnswerable` says whether every code of a criterion is one D3B answers (`CriterionCodes.Knows`);
  `DropPlanner.ReachOf` says whether an item drops plainly, only under such a condition, or not at all, which the editor's
  goals field marks; `DropPlanner.Unplanned` finds the goals to set aside, judged again at each level gained, every goal
  included, since a met one may lack again. The journal says each in a new entry,
  `ActivityNoteEntry`, which carries a `GameText` the app writes in the player's language; the activity fails, finally (D519),
  once only set-aside goals are left.
- **Tested.** `CriterionTests`, `DropPlannerTests`, `FightForItemsTests`, `GroupBankTests`, and the app's
  `ItemAmountsFieldTests` and `LogsViewModelTests`.

## D618: Pack format 18 holds the monsters' drops, its pack of 3.8.2.5 published by the owner before the app's next release

*2026-12-03, the same session, the owner's choice among three options. Builds on D25, D33 and D139.*

- **Measured** (the same client, 3.7.14.18). A drop is an item, a chance in percent for each of the monster's five grades, a condition,
  and fields D3B does not read: `count` (63 on 12,916 drops, its meaning unknown), a coefficient by grade under a server type's
  condition (2,792 drops, such as ×0.2 under `ST=2`), whether a failed condition hides it, and whether drop bonuses apply.
  No field is a prospecting threshold. `temporisDrops` is empty in this build and the items' `dropMonsterIds` empty on every
  item, so the monsters' lists are the one source. `globalDrops` holds 14,249 drops of 1,013 items, two of them on every
  monster under the season's conditions, the rest at 0.03 to 1 % on a few monsters.
- **Measured again** (the installed client 3.8.2.5, 2026-12-08, its `MonstersDataRoot` read with `scripts/inspect.cs` and a
  probe kept out of the repository). The five floats are gone: a drop holds `percentDropsForGrades`, a list of doubles, one
  per grade, and the least and greatest of them with their grades, which only repeat the list (on 13,899 drops of 13,899);
  every chance fits a float to within a millionth. Monsters have 1 to 20 grades, 4,035 of 5,205 five; the list matches
  the monster's grades on 13,127 drops and is longer on the other 772, never shorter. Chances now differ between grades on
  3,469 drops, against 137. `count` is 63 on 13,200 drops; the coefficients by server type are on 2,792; `temporisDrops` is
  still empty and `dropMonsterIds` empty on every one of 21,877 items; `globalDrops` holds 29,852 drops of 1,032 items on
  5,115 monsters. `hasCriterions` is still set exactly when the condition's text is not empty.
- **Decided.** Format 18 adds the entry `monsters/drops`, a `DropCatalog`: each drop's monster, item, its chances at each
  grade the client lists, and the index of its condition's text, sorted by monster then item, the chances in a row, and the
  texts. A drop's mean chance is over its monster's grades, a grade the client lists none for counting 0. The global drops and the server types'
  coefficients are left out. The pack of 3.8.2.5 is extracted again as format 18; before the app's next release the owner
  publishes `data-18.pack` on the release `client-3.8.2.5`, as format 16 was on 3.7.14.18's (D600). Format 17 was the
  branch's first choice, taken on main by the 3.8 migration's Relative zones (D606) while the branch was open.
- **Rejected.** Adding the global drops: event and season items few goals will name, for a third more data. Keeping the format
  with an entry the host may lack: a published pack never changes what it holds (D33), and a host could not tell an old pack
  from one with no drops.
- **Made.** `MonsterDrop` (its `FirstChance` and `ChanceCount` in `DropCatalog.Chances`), `DropCatalog` (looked up by
  monster, and by item through an index built once asked; `ChanceAt`, `MeanChance`, and `Of`, which lays out drops given
  with their chances) and `GameTables.Drops`; `scripts/extract` writes the entry, `scripts/unity` now reading doubles and
  lists of doubles, which it skipped; `PackFormatTests` pins format 18's layout. The pack of 3.8.2.5 in format 18: 118,248,137
  bytes, 772 drops listing more grades than their monster has.
- **Tested.** `DropCatalogTests`, `GameTablesTests` and `PackFormatTests`.

## D619: Every bank a bot of the host leaves tells what the account's bank holds, whatever opened it

*2026-12-09, the same branch's review, the owner's choice over keeping it as a debt. Supersedes D615's bank read only by a
fight for items as it banks; builds on D452 and D560.*

- **Found.** The review of the branch: only a fight for items read the bank into `BankLedger`, and once a run had read an
  account's bank the next ones did not visit it first. A transfer taking the goal items from the bank to the guild's chest
  (D560), another profile's deposits or the player's hand left the count stale, and a new run could end at once on goals
  the bank no longer held.
- **Decided.** The bot records the account's bank as it holds it when the bank closes, whoever opened it: any activity, a
  group's master (D452), a behavior, or the player's own hand on a client D3B plays through. What went in or out while it
  was open is in by then. The guild's chest is not the bank and is never recorded.
- **Made.** `BotActor` tells `Bots.Ledger`, the host's one `BankLedger`, as its state's `Storage` goes from an open bank to
  none; `BotContext.Ledger` gives it to the activities, and `FightActivity` reads it there instead of taking one of its own.
  `BotsModule` registers the ledger, which the storage keeps (D615). The branch's activity route is gone: `Banking.BankAsync`'s
  `read` callback, `BotActivity.OnBankRead` and its relay through `GroupBank` and `BehaviorActivity`.
- **Rejected.** Feeding the ledger from each activity that banks: every new activity that opens the bank would have to
  remember it, and the player's hand would still be missed. An `IGameObserver` reading the storage frames on the relay:
  it would rebuild the storage the bot's state already holds.
- **Left.** What changes the bank through no connection D3B plays (another computer, a session without D3B) is not seen
  until a bot next leaves the bank; an account on two servers still has its two banks counted as one.
- **Tested.** `BankingTests` (the bank left recorded with what went in, not while open), `GuildChestTests` (the chest never
  recorded), `FightForItemsTests` on the host's ledger.
