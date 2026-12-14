using System.Globalization;
using D3B.Bot.Activities;
using D3B.Bot.Tests.Activities;
using D3B.Bot.Characters;
using D3B.Bot.Harvesting;
using D3B.Bot.Interactives;
using D3B.Bot.Journal;
using D3B.Bot.Localization;
using D3B.Bot.Runtime;
using D3B.Bot.Tests.Movement;
using D3B.Bot.Tests.Runtime;
using D3B.Data.Tests;
using D3B.Protocol.Game;

namespace D3B.Bot.Tests.Harvesting;

public sealed class HarvestActivityAttacksTests : IAsyncDisposable
{
    private const long GroupId = -3;
    private const int GroupCell = 412;
    private const int Larva = TestPlay.LarvaId;
    private const int Archmonster = TestPlay.ArchmonsterId;

    private static readonly CultureInfo _english = CultureInfo.GetCultureInfo("en");

    private readonly TestPlay _play = new();

    public ValueTask DisposeAsync()
    {
        return _play.DisposeAsync();
    }

    private static string Say(GameText text)
    {
        var format = text.Many is { } many && text.Count != 1 ? many : text.Format;

        return string.Format(_english, format.In(_english), [.. text.Values.Select(value => value.Text ?? value.Id.ToString(_english))]);
    }

    private static MapMonsterGroup Group(int? cell, params (int Monster, int Level)[] monsters)
    {
        return new MapMonsterGroup(GroupId, cell, [.. monsters.Select(monster => new MonsterInGroup(monster.Monster, 1, monster.Level))]);
    }

    private static Actor GroupActor(int cell, params (int Monster, int Level)[] monsters)
    {
        return GroupActor(GroupId, cell, monsters);
    }

    private static Actor GroupActor(long actorId, int cell, params (int Monster, int Level)[] monsters)
    {
        var group = new MonsterGroup { Main = new GroupMonster { MonsterId = monsters[0].Monster, Grade = 1, Level = monsters[0].Level } };

        group.Others.AddRange(monsters.Skip(1).Select(monster => new GroupMonster { MonsterId = monster.Monster, Grade = 1, Level = monster.Level }));

        return new Actor
        {
            Id = actorId,
            Disposition = new ActorDisposition { CellId = cell },
            Information = new ActorInformation { Roleplay = new RoleplayActor { MonsterGroup = new MonsterGroupActor { Monsters = group } } },
        };
    }

    private static FightEndEvent Ended(FightOutcome outcome)
    {
        return new FightEndEvent { Results = { new FightResult { Fighter = new FightResultFighter { FighterId = TestPlay.CharacterId }, Outcome = outcome } } };
    }

    private static HarvestSettings Attacking(int[] monsters, HarvestAfterFight afterFight = HarvestAfterFight.Resume, bool onlyWinnable = true)
    {
        return new HarvestSettings { Resources = [TestPlay.Ash], SubAreas = [TestPlay.SubAreaId], AttackMonsters = monsters, AfterFight = afterFight, AttackOnlyWinnable = onlyWinnable };
    }

    private static async Task<ActivityReport> ReportedAsync(BotActivity activity, Func<ActivityReport, bool> condition)
    {
        var deadline = DateTime.UtcNow + Polling.Deadline;

        while (activity.Report is not { } report || !condition(report))
        {
            Assert.True(DateTime.UtcNow < deadline, $"The activity still says {(activity.Report is { } last ? Say(last.Doing) : "nothing")}.");
            await Task.Delay(5, TestContext.Current.CancellationToken);
        }

        return activity.Report;
    }

    // The fight the attack began, played, then the character back on the map, the group gone when it was won.
    private static void Fought(TestConnection connection, FightOutcome outcome)
    {
        connection.Server(new ContextDestroyEvent());
        connection.Server(new ContextCreationEvent { Context = ContextCreationEvent.Types.GameContext.Fight });
        connection.Server(Ended(outcome));

        if (outcome is FightOutcome.Won)
            connection.Server(new MapActorRemovedEvent { ActorId = GroupId });

        connection.Server(new ContextDestroyEvent());
        connection.Server(new ContextCreationEvent { Context = ContextCreationEvent.Types.GameContext.Roleplay });
    }

    private static async Task WaitForAsync(Func<bool> condition)
    {
        var deadline = DateTime.UtcNow + Polling.Deadline;

        while (!condition())
        {
            Assert.True(DateTime.UtcNow < deadline, "The condition never held.");
            await Task.Delay(5, TestContext.Current.CancellationToken);
        }
    }

    private HarvestActivity Activity(HarvestSettings settings, IPlaceZones? zones = null)
    {
        return new HarvestActivity(settings, _play.World, _play.Tables, _play.Maps, new HarvestSightings(), new GraphicSkills(), _play.Places, new Regrowths(), _play.Time, zones: zones);
    }

    // The character stands on the map of the tree, a group of monsters on it.
    private async Task<(TestConnection Connection, BotActor Bot)> BesideAGroupAsync(params (int Monster, int Level)[] monsters)
    {
        var (connection, bot) = await _play.EnterAsync(433);

        connection.Server(new MapActorShownEvent { Actors = { GroupActor(GroupCell, monsters) } });
        await bot.ProcessedAsync();

        return (connection, bot);
    }

    [Fact]
    public void AGroupIsAttackedWhenItHoldsAMonsterNamedWithinItsSizeAndNoneWhenNoneIsNamed()
    {
        var settings = new HarvestSettings { AttackMonsters = [Archmonster], AttackLeastMonsters = 2, AttackMostMonsters = 3 };

        Assert.True(HarvestAttacks.Allows(settings, Group(GroupCell, (Larva, 10), (Archmonster, 12))));
        Assert.True(HarvestAttacks.Allows(settings, Group(GroupCell, (Larva, 10), (Larva, 10), (Archmonster, 12))));
        Assert.False(HarvestAttacks.Allows(settings, Group(GroupCell, (Larva, 10), (Larva, 12))));
        Assert.False(HarvestAttacks.Allows(settings, Group(GroupCell, (Archmonster, 12))));
        Assert.False(HarvestAttacks.Allows(settings, Group(GroupCell, (Larva, 10), (Larva, 10), (Larva, 10), (Archmonster, 12))));
        Assert.False(HarvestAttacks.Allows(settings, Group(null, (Larva, 10), (Archmonster, 12))));

        // Unlike a route's fight, for which no monster named lets every group through (D384), a harvest then attacks none (D604).
        Assert.False(HarvestAttacks.Allows(new HarvestSettings(), Group(GroupCell, (Larva, 10), (Archmonster, 12))));
    }

    [Fact]
    public async Task AHarvestAttacksNoGroupUnlessItsProfileNamesMonsters()
    {
        var (connection, bot) = await BesideAGroupAsync((Larva, 10), (Archmonster, 12));
        var settings = new HarvestSettings { Resources = [TestPlay.Ash], SubAreas = [TestPlay.SubAreaId] };
        var run = bot.StartActivity(Activity(settings));

        Assert.Empty(settings.AttackMonsters);
        Assert.False(settings.CaptureSouls);
        Assert.NotEqual(GroupCell, await TestWalks.WalkedAsync(_play, connection, 1));
        Assert.IsType<InteractiveUseRequest>(await TestWalks.SentAsync(_play, connection, 2));
        Assert.DoesNotContain(connection.Sent, message => message is AttackMonsterRequest);

        run.Stop();

        Assert.Equal(ActivityOutcome.Stopped, await run.Completion);
    }

    [Fact]
    public async Task AGroupHoldingAMonsterNamedIsAttackedBeforeTheMapIsHarvested()
    {
        var (connection, bot) = await BesideAGroupAsync((Larva, 10), (Archmonster, 12));
        var activity = Activity(Attacking([Archmonster]));
        var run = bot.StartActivity(activity);

        Assert.Equal(GroupCell, await TestWalks.WalkedAsync(_play, connection, 1));
        Assert.Equal(new AttackMonsterRequest { MonsterGroupId = GroupId }, await TestWalks.SentAsync(_play, connection, 2));
        Assert.Equal("Attacking a group of 2 monsters", Say(activity.Report!.Doing));

        run.Stop();

        Assert.Equal(ActivityOutcome.Stopped, await run.Completion);
    }

    [Fact]
    public async Task AGroupWithoutAMonsterNamedIsLeftAndTheMapHarvested()
    {
        var (connection, bot) = await BesideAGroupAsync((Larva, 10), (Larva, 12));
        var run = bot.StartActivity(Activity(Attacking([Archmonster])));

        Assert.NotEqual(GroupCell, await TestWalks.WalkedAsync(_play, connection, 1));
        Assert.IsType<InteractiveUseRequest>(await TestWalks.SentAsync(_play, connection, 2));
        Assert.DoesNotContain(connection.Sent, message => message is AttackMonsterRequest);

        run.Stop();

        Assert.Equal(ActivityOutcome.Stopped, await run.Completion);
    }

    [Theory]
    [InlineData(true, false)]
    [InlineData(false, true)]
    public async Task AGroupTheAIDoesNotExpectToBeatIsLeftUnlessTheProfileSaysOtherwise(bool onlyWinnable, bool attacked)
    {
        // Before the server gave the character's characteristics, a group is judged by levels (D249): the character is of 200.
        var (connection, bot) = await BesideAGroupAsync((Larva, 10), (Archmonster, 250));
        var run = bot.StartActivity(Activity(Attacking([Archmonster], onlyWinnable: onlyWinnable)));

        await TestWalks.WalkedAsync(_play, connection, 1);

        if (attacked)
        {
            Assert.IsType<AttackMonsterRequest>(await TestWalks.SentAsync(_play, connection, 2));
        }
        else
        {
            Assert.IsType<InteractiveUseRequest>(await TestWalks.SentAsync(_play, connection, 2));
            Assert.Contains(_play.Log.GetSnapshot(), record => record.Message.Contains("which the AI does not expect it to beat", StringComparison.Ordinal));
        }

        run.Stop();

        Assert.Equal(ActivityOutcome.Stopped, await run.Completion);
    }

    [Theory]
    [InlineData(true)]
    [InlineData(false)]
    public async Task AJourneyCrossingAMapWithAGroupNamedStopsThereForItAndOtherwiseGoesOn(bool named)
    {
        // The zone is the north and east maps: the journey between them crosses the middle one, out of the zone, its tree taken.
        var (connection, bot) = await _play.EnterAsync(300, TestPlay.NorthMapId);
        var zones = new TestPlaceZones().Add("woods", TestPlay.NorthMapId, TestPlay.EastMapId);
        var settings = new HarvestSettings { Resources = [TestPlay.Ash], Place = HarvestPlace.Zone, Zone = "woods", AttackMonsters = named ? [Archmonster] : [] };
        var run = bot.StartActivity(Activity(settings, zones));

        Assert.True(await TestWalks.WalkedAsync(_play, connection, 1) >= 532);
        Assert.Equal(new MapChangeRequest { MapId = (int)TestPlay.MapId }, await TestWalks.SentAsync(_play, connection, 2));

        var crossed = TestPlay.Information(20);

        crossed.InteractiveElements[0] = TestPlay.Tree(enabled: false);
        crossed.Actors.Add(GroupActor(GroupCell, (Larva, 10), (Archmonster, 12)));
        connection.Server(new MapCurrentEvent { MapId = TestPlay.MapId });
        connection.Client(new MapInformationRequest { MapId = (int)TestPlay.MapId });
        connection.Server(crossed);

        if (named)
        {
            Assert.Equal(GroupCell, await TestWalks.WalkedAsync(_play, connection, 3));
            Assert.Equal(new AttackMonsterRequest { MonsterGroupId = GroupId }, await TestWalks.SentAsync(_play, connection, 4));
        }
        else
        {
            Assert.Equal(TestPlay.ActionCell, await TestWalks.WalkedAsync(_play, connection, 3));
        }

        run.Stop();

        Assert.Equal(ActivityOutcome.Stopped, await run.Completion);
    }

    [Fact]
    public async Task OnceItsAttackIsWonTheHarvestGoesOnWhereItWasWhateverItAnswersOtherFights()
    {
        // The profile pauses after a fight that cuts a harvest; its own attack is no such cut (D604).
        var (connection, bot) = await BesideAGroupAsync((Larva, 10), (Archmonster, 12));
        var activity = Activity(Attacking([Archmonster], HarvestAfterFight.Pause));
        var run = bot.StartActivity(activity);

        Assert.Equal(GroupCell, await TestWalks.WalkedAsync(_play, connection, 1));
        Assert.IsType<AttackMonsterRequest>(await TestWalks.SentAsync(_play, connection, 2));

        connection.Server(new ContextDestroyEvent());
        connection.Server(new ContextCreationEvent { Context = ContextCreationEvent.Types.GameContext.Fight });

        var fighting = await ReportedAsync(activity, report => Say(report.Doing) == "Attacked a group: waiting for the fight's end");

        Assert.Contains("1 fight, protectors 0", fighting.Counts.Select(count => Say(count.Text)));

        connection.Server(Ended(FightOutcome.Won));
        connection.Server(new MapActorRemovedEvent { ActorId = GroupId });
        connection.Server(new ContextDestroyEvent());
        connection.Server(new ContextCreationEvent { Context = ContextCreationEvent.Types.GameContext.Roleplay });

        // The same map, the same tour: its tree, from where the fight left the character.
        Assert.NotEqual(GroupCell, await TestWalks.WalkedAsync(_play, connection, 3));
        Assert.Equal(new InteractiveUseRequest { SkillInstanceId = TestPlay.TreeInstanceId, ElementId = TestPlay.TreeElementId }, await TestWalks.SentAsync(_play, connection, 4));

        var interrupted = bot.Journal.All().OfType<ActivityInterruptedEntry>().Single();

        Assert.Equal((Interruption.Fight, InterruptionResponse.Resume), (interrupted.Reason, interrupted.Response));
        Assert.Equal("a group the harvest attacked on its way", Say(interrupted.Note!));
        Assert.False(bot.IsPaused);

        run.Stop();

        Assert.Equal(ActivityOutcome.Stopped, await run.Completion);
    }

    [Fact]
    public async Task AnAttackLostLeavesTheMapInTheTourAndItsGroupsAlone()
    {
        // A map an aggression beat the character on leaves the tours (D582); one its own attack lost on stays, its groups left (D604).
        var (connection, bot) = await BesideAGroupAsync((Larva, 10), (Archmonster, 12));
        var run = bot.StartActivity(Activity(Attacking([Archmonster])));

        await TestWalks.WalkedAsync(_play, connection, 1);
        Assert.IsType<AttackMonsterRequest>(await TestWalks.SentAsync(_play, connection, 2));

        Fought(connection, FightOutcome.Lost);

        Assert.NotEqual(GroupCell, await TestWalks.WalkedAsync(_play, connection, 3));
        Assert.IsType<InteractiveUseRequest>(await TestWalks.SentAsync(_play, connection, 4));
        Assert.Single(connection.Sent, message => message is AttackMonsterRequest);

        run.Stop();

        Assert.Equal(ActivityOutcome.Stopped, await run.Completion);
    }

    [Fact]
    public async Task AGroupTheServerAnswersNothingForIsLeftForTheVisitAndTheMapHarvested()
    {
        var (connection, bot) = await BesideAGroupAsync((Larva, 10), (Archmonster, 12));
        var run = bot.StartActivity(Activity(Attacking([Archmonster])));

        await TestWalks.WalkedAsync(_play, connection, 1);
        Assert.IsType<AttackMonsterRequest>(await TestWalks.SentAsync(_play, connection, 2));

        Assert.NotEqual(GroupCell, await TestWalks.WalkedAsync(_play, connection, 3));
        Assert.IsType<InteractiveUseRequest>(await TestWalks.SentAsync(_play, connection, 4));

        run.Stop();

        Assert.Equal(ActivityOutcome.Stopped, await run.Completion);
    }

    [Fact]
    public async Task BeforeAttackingAGroupWithAnArchmonsterTheHarvestWearsTheSmallestStoneThatCapturesIt()
    {
        var (connection, bot) = await _play.EnterAsync(433);

        connection.Server(new InventoryContentEvent
        {
            Objects =
            {
                new InventoryObject { Item = new ObjectItem { Uid = 61, ItemId = 9_686, Quantity = 4 }, Position = InventoryItem.NotWorn },
                new InventoryObject { Item = new ObjectItem { Uid = 62, ItemId = 9_687, Quantity = 1 }, Position = InventoryItem.NotWorn },
            },
        });
        connection.Server(new MapActorShownEvent { Actors = { GroupActor(GroupCell, (Larva, 30), (Archmonster, 40)) } });
        await bot.ProcessedAsync();

        var settings = Attacking([Archmonster]);

        settings.CaptureSouls = true;

        var activity = Activity(settings);
        var run = bot.StartActivity(activity);

        Assert.True(activity.CapturesSouls);
        Assert.Equal(new ObjectSetPositionRequest { Quantity = 4, Uid = 61, Position = InventoryItem.FightConsumable }, await TestWalks.SentAsync(_play, connection, 1));
        connection.Server(new ObjectMovementEvent { Uid = 61, Position = InventoryItem.FightConsumable });

        Assert.Equal(GroupCell, await TestWalks.WalkedAsync(_play, connection, 2));
        Assert.IsType<AttackMonsterRequest>(await TestWalks.SentAsync(_play, connection, 3));

        run.Stop();

        Assert.Equal(ActivityOutcome.Stopped, await run.Completion);
    }

    [Theory]
    [InlineData(true, -4L, 118)]
    [InlineData(false, GroupId, GroupCell)]
    public async Task AHarvestCapturingSoulsAttacksTheGroupHoldingAnArchmonsterBeforeANearerOne(bool capture, long attacked, int walked)
    {
        // D622: as the hunt's, the archmonster before every other group of the map; without the option, the nearest.
        var (connection, bot) = await _play.EnterAsync(433);

        connection.Server(new MapActorShownEvent { Actors = { GroupActor(GroupCell, (Larva, 10)), GroupActor(-4, 118, (Larva, 10), (Archmonster, 12)) } });
        await bot.ProcessedAsync();

        var settings = Attacking([Larva, Archmonster]);

        settings.CaptureSouls = capture;

        var run = bot.StartActivity(Activity(settings));

        Assert.Equal(walked, await TestWalks.WalkedAsync(_play, connection, 1));
        Assert.Equal(new AttackMonsterRequest { MonsterGroupId = attacked }, await TestWalks.SentAsync(_play, connection, 2));

        run.Stop();

        Assert.Equal(ActivityOutcome.Stopped, await run.Completion);
    }

    [Theory]
    [InlineData(true, true, true)]
    [InlineData(false, true, false)]
    [InlineData(true, false, false)]
    public void TheEmptySoulStonesStayOutOfTheBankWhileTheHarvestCapturesSouls(bool captures, bool attacks, bool kept)
    {
        // A capture the editor hides, no monster named, keeps no stone either.
        var activity = Activity(new HarvestSettings { Deposit = HarvestDeposit.AllButWorn, KeepEquipment = false, CaptureSouls = captures, AttackMonsters = attacks ? [Archmonster] : [] });
        var stone = new InventoryItem(61, 9_686, 4, InventoryItem.NotWorn);

        Assert.Equal(kept, activity.CapturesSouls);
        Assert.Equal(kept, activity.Keeps(stone));
        Assert.Equal(!kept, activity.Deposits(stone));
    }

    [Fact]
    public async Task AnAttackLostIsAnsweredAsTheProfileSaysOfALostFightNotOfAFightThatCutTheHarvest()
    {
        var (connection, bot) = await BesideAGroupAsync((Larva, 10), (Archmonster, 12));
        var settings = Attacking([Archmonster]);

        settings.AfterLostFight = HarvestAfterFight.Pause;

        var run = bot.StartActivity(Activity(settings));

        Assert.Equal(GroupCell, await TestWalks.WalkedAsync(_play, connection, 1));
        Assert.IsType<AttackMonsterRequest>(await TestWalks.SentAsync(_play, connection, 2));

        Fought(connection, FightOutcome.Lost);
        await WaitForAsync(() => bot.IsPaused);

        Assert.Equal(InterruptionResponse.Resume, bot.Journal.All().OfType<ActivityInterruptedEntry>().Single().Response);

        run.Stop();

        Assert.Equal(ActivityOutcome.Stopped, await run.Completion);
    }

    [Fact]
    public async Task AnAggressionAfterAnAttackTheServerAnsweredNothingIsNoAttackOfTheHarvests()
    {
        var (connection, bot) = await BesideAGroupAsync((Larva, 10), (Archmonster, 12));
        var run = bot.StartActivity(Activity(Attacking([Archmonster], HarvestAfterFight.Pause)));

        await TestWalks.WalkedAsync(_play, connection, 1);
        Assert.IsType<AttackMonsterRequest>(await TestWalks.SentAsync(_play, connection, 2));

        // Full while the attack waits for an answer: the run goes to the bank before any step begins again.
        connection.Server(new InventoryWeightEvent { Weight = 99, MaxWeight = 100 });
        await TestWalks.SentAsync(_play, connection, 3);

        connection.Server(new ContextDestroyEvent());
        connection.Server(new ContextCreationEvent { Context = ContextCreationEvent.Types.GameContext.Fight });
        await WaitForAsync(() => bot.Journal.All().OfType<ActivityInterruptedEntry>().Any());

        var interrupted = bot.Journal.All().OfType<ActivityInterruptedEntry>().Single();

        Assert.Equal(InterruptionResponse.Pause, interrupted.Response);
        Assert.NotEqual("a group the harvest attacked on its way", interrupted.Note is { } note ? Say(note) : null);

        run.Stop();

        Assert.Equal(ActivityOutcome.Stopped, await run.Completion);
    }
}
