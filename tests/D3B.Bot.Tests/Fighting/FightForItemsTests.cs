using System.Collections.Frozen;
using System.Collections.Immutable;
using System.Globalization;
using D3B.Bot.Activities;
using D3B.Bot.Banks;
using D3B.Bot.Characters;
using D3B.Bot.Fighting;
using D3B.Bot.Journal;
using D3B.Bot.Localization;
using D3B.Bot.Settings;
using D3B.Bot.Tests.Movement;
using D3B.Bot.Tests.Runtime;
using D3B.Protocol.Game;

namespace D3B.Bot.Tests.Fighting;

/// <summary>The fight for items (D615 to D617): its goals counted in the bags and the bank, the bank read first, a goal no monster drops set aside.</summary>
public sealed class FightForItemsTests : IAsyncDisposable
{
    private const long GroupId = -3;
    private const int GroupCell = 412;

    private static readonly CultureInfo _english = CultureInfo.GetCultureInfo("en");

    private readonly TestPlay _play = new();
    private readonly BankLedger _ledger = new();

    public ValueTask DisposeAsync()
    {
        return _play.DisposeAsync();
    }

    private static string Said(GameText text)
    {
        return string.Format(_english, text.Format.In(_english), [.. text.Values.Select(value => value.Text ?? value.Id.ToString(_english))]);
    }

    private static InventoryObject Carried(int uid, int itemId, int quantity)
    {
        return new InventoryObject { Item = new ObjectItem { Uid = uid, ItemId = itemId, Quantity = quantity }, Position = InventoryItem.NotWorn };
    }

    private static Actor Larvae(int cell)
    {
        return new Actor
        {
            Id = GroupId,
            Disposition = new ActorDisposition { CellId = cell },
            Information = new ActorInformation { Roleplay = new RoleplayActor { MonsterGroup = new MonsterGroupActor { Monsters = new MonsterGroup { Main = new GroupMonster { MonsterId = TestPlay.LarvaId, Grade = 1, Level = 20 } } } } },
        };
    }

    private FightActivity Activity(params ItemAmount[] goals)
    {
        return new FightActivity(new FightSettings { Mode = FightMode.Items, Goals = goals, Heal = false }, _play.World, _play.Tables, ledger: _ledger);
    }

    private void BankRead(params (int ItemId, long Count)[] items)
    {
        _ledger.Remember(TestPlay.Key.AccountId, items.ToDictionary(item => item.ItemId, item => item.Count), DateTimeOffset.UnixEpoch);
    }

    [Fact]
    public async Task WithTheBankNeverReadTheHuntReadsItFirstAndEndsOnceTheBagsAndTheBankHoldEachGoal()
    {
        var (connection, bot) = await _play.EnterAsync(396, TestPlay.InsideMapId);

        connection.Server(new ObjectAddedEvent { Object = Carried(12, TestPlay.Ash, 4) });
        await bot.ProcessedAsync();

        var run = bot.StartActivity(Activity(new ItemAmount(TestPlay.Ash, 10)));

        // Four ashes in the bags miss the goal, and no run read the bank: the banker first, as the bank's tests measure.
        Assert.Equal(new NpcActionRequest { Action = 3, MapId = TestPlay.InsideMapId, NpcActorId = TestPlay.BankerActorId }, await TestWalks.SentAsync(_play, connection, 1));
        connection.Server(new NpcDialogCreationEvent { MapId = TestPlay.InsideMapId, NpcActorId = TestPlay.BankerActorId });
        connection.Server(new NpcDialogQuestionEvent { MessageId = 48_366, Replies = { new NpcReply { ReplyId = TestPlay.ChestReplyId } } });
        Assert.Equal(new NpcDialogReplyRequest { ReplyId = TestPlay.ChestReplyId }, await TestWalks.SentAsync(_play, connection, 2));
        connection.Server(new DialogLeaveEvent { Type = DialogType.Npc });
        connection.Server(new ExchangeStartedWithStorageEvent { Type = ExchangeType.Storage, MaxSlots = int.MaxValue });
        connection.Server(new StorageContentEvent { Objects = { Carried(500, TestPlay.Ash, 6) } });

        // No loot to put in: the bank is read and left, and the six ashes it holds meet the goal.
        Assert.Equal(new DialogLeaveRequest(), await TestWalks.SentAsync(_play, connection, 3));
        connection.Server(new ExchangeLeaveEvent { Type = DialogType.Storage });

        Assert.Equal(ActivityOutcome.Done, await run.Completion);
        Assert.True(_ledger.TryGet(TestPlay.Key.AccountId, out var bank));
        Assert.Equal(6, bank.Items[TestPlay.Ash]);
        Assert.Equal("10 303 gathered", Said(Assert.Single(bot.Journal.All().OfType<ActivityNoteEntry>()).Note));
    }

    [Fact]
    public async Task TheBankIsReadOnceTheStacksAreInSoThatWhatTheBagsHeldStillCounts()
    {
        var (connection, bot) = await _play.EnterAsync(396, TestPlay.InsideMapId);

        connection.Server(new ObjectAddedEvent { Object = Carried(12, TestPlay.Ash, 4) });
        await bot.ProcessedAsync();

        var activity = new FightActivity(new FightSettings { Mode = FightMode.Items, Goals = [new ItemAmount(TestPlay.Ash, 10)], Heal = false, Deposit = FightDeposit.AllButWorn }, _play.World, _play.Tables, ledger: _ledger);
        var run = bot.StartActivity(activity);

        Assert.Equal(new NpcActionRequest { Action = 3, MapId = TestPlay.InsideMapId, NpcActorId = TestPlay.BankerActorId }, await TestWalks.SentAsync(_play, connection, 1));
        connection.Server(new NpcDialogCreationEvent { MapId = TestPlay.InsideMapId, NpcActorId = TestPlay.BankerActorId });
        connection.Server(new NpcDialogQuestionEvent { MessageId = 48_366, Replies = { new NpcReply { ReplyId = TestPlay.ChestReplyId } } });
        Assert.Equal(new NpcDialogReplyRequest { ReplyId = TestPlay.ChestReplyId }, await TestWalks.SentAsync(_play, connection, 2));
        connection.Server(new DialogLeaveEvent { Type = DialogType.Npc });
        connection.Server(new ExchangeStartedWithStorageEvent { Type = ExchangeType.Storage, MaxSlots = int.MaxValue });
        connection.Server(new StorageContentEvent { Objects = { Carried(500, TestPlay.Ash, 6) } });

        // The four ashes leave the bags for the bank: read before they are in, bags and bank would hold six of the ten.
        Assert.Equal(new ExchangeTransferFromInventoryRequest { Uids = { 12 } }, await TestWalks.SentAsync(_play, connection, 3));
        connection.Server(new ObjectsDeletedEvent { Uids = { 12 } });
        connection.Server(new StorageObjectsUpdateEvent { Objects = { Carried(500, TestPlay.Ash, 10) } });

        Assert.Equal(new DialogLeaveRequest(), await TestWalks.SentAsync(_play, connection, 4));
        connection.Server(new ExchangeLeaveEvent { Type = DialogType.Storage });

        Assert.Equal(ActivityOutcome.Done, await run.Completion);
        Assert.True(_ledger.TryGet(TestPlay.Key.AccountId, out var bank));
        Assert.Equal(10, bank.Items[TestPlay.Ash]);
    }

    [Fact]
    public async Task TheHuntAttacksWhereTheMonstersDropWhatAGoalLacksAndCountsEachGoal()
    {
        BankRead((TestPlay.Ash, 2));

        var (connection, bot) = await _play.EnterAsync(GroupCell);

        connection.Server(new MapActorShownEvent { Actors = { Larvae(GroupCell) } });
        connection.Server(new ObjectAddedEvent { Object = Carried(12, TestPlay.Ash, 3) });
        await bot.ProcessedAsync();

        var activity = Activity(new ItemAmount(TestPlay.Ash, 10));
        var run = bot.StartActivity(activity);

        // The larvae of the sub-area drop ashes: the bank, read by an earlier run, is not visited again.
        Assert.Equal(new AttackMonsterRequest { MonsterGroupId = GroupId }, await connection.SentAsync(1));
        Assert.Equal("5 / 10 303", Said(activity.Report!.Counts[0].Text));
        Assert.Empty(bot.Journal.All().OfType<ActivityNoteEntry>());

        run.Stop();

        Assert.Equal(ActivityOutcome.Stopped, await run.Completion);
    }

    [Fact]
    public async Task AGoalNoMonsterDropsIsSetAsideAndSaidAndTheHuntFailsOnceOnlySuchGoalsAreLeft()
    {
        BankRead();

        var (_, bot) = await _play.EnterAsync(GroupCell);
        var run = bot.StartActivity(Activity(new ItemAmount(TestPlay.Chestnut, 5)));

        // No restart would make a monster drop it (D519).
        Assert.Equal(ActivityOutcome.Failed, await run.Completion);
        Assert.Equal(0, run.Restarts);
        Assert.Equal("No monster the character may fight drops the items still lacking.", Said(Assert.IsType<ActivityException>(run.Failure).Reason!));
        Assert.Equal("No monster the character may fight drops 473: set aside", Said(Assert.Single(bot.Journal.All().OfType<ActivityNoteEntry>()).Note));
    }

    [Fact]
    public void TheBankReadStandsForTheAccountUntilTheNextAndOneTakenBackNeverHidesAFresherRead()
    {
        var ledger = new BankLedger();
        var read = new List<long>();

        ledger.Read += read.Add;
        ledger.Seen(7, new OpenStorage(0) { Stacks = ImmutableSortedDictionary<int, StorageItem>.Empty.Add(1, new(1, TestPlay.Ash, 4)).Add(2, new(2, TestPlay.Ash, 3)) }, DateTimeOffset.UnixEpoch);
        ledger.Remember(7, new Dictionary<int, long> { [TestPlay.Ash] = 100 }, DateTimeOffset.UnixEpoch);
        ledger.Remember(8, new Dictionary<int, long> { [TestPlay.Ash] = 100 }, DateTimeOffset.UnixEpoch);

        Assert.Equal([7L], read);
        Assert.True(ledger.TryGet(7, out var seen));
        Assert.Equal(7, seen.Items[TestPlay.Ash]);
        Assert.True(ledger.TryGet(8, out var remembered));
        Assert.Equal(100, remembered.Items[TestPlay.Ash]);
        Assert.False(ledger.TryGet(9, out _));
    }

    [Fact]
    public void AGoalIsHeldInEveryStackOfTheBagsAndInTheBankAsLastRead()
    {
        var state = new CharacterState
        {
            Key = TestPlay.Key,
            Name = "Character",
            Inventory = ImmutableSortedDictionary<int, InventoryItem>.Empty
                .Add(1, new InventoryItem(1, TestPlay.Ash, 3, InventoryItem.NotWorn))
                .Add(2, new InventoryItem(2, TestPlay.Ash, 2, InventoryItem.NotWorn))
                .Add(3, new InventoryItem(3, TestPlay.Bread, 9, InventoryItem.NotWorn)),
        };
        var bank = new KnownBank(new Dictionary<int, long> { [TestPlay.Ash] = 4 }.ToFrozenDictionary(), DateTimeOffset.UnixEpoch);

        Assert.Equal(9, FightGoals.Held(TestPlay.Ash, state, bank));
        Assert.Equal(new Dictionary<int, int> { [TestPlay.Ash] = 1, [TestPlay.Chestnut] = 2 }, FightGoals.Lacking([new(TestPlay.Ash, 10), new(TestPlay.Chestnut, 2)], state, bank));
        Assert.Equal(0, FightGoals.Lacking([new(TestPlay.Ash, 5)], state, null)[TestPlay.Ash]);
    }
}
