using System.Collections.Immutable;
using System.Globalization;
using D3B.Bot.Activities;
using D3B.Bot.Banks;
using D3B.Bot.Tests.Activities;
using D3B.Bot.Characters;
using D3B.Bot.Fights;
using D3B.Bot.Harvesting;
using D3B.Bot.Interactives;
using D3B.Bot.Journal;
using D3B.Bot.Localization;
using D3B.Bot.Runtime;
using D3B.Bot.Tests.Movement;
using D3B.Bot.Tests.Runtime;
using D3B.Data.Tests;
using D3B.Engine.Maps;
using D3B.Protocol.Game;

namespace D3B.Bot.Tests.Harvesting;

public sealed class HarvestActivityTests : IAsyncDisposable
{
    private static readonly CultureInfo _english = CultureInfo.GetCultureInfo("en");

    private readonly TestPlay _play = new();
    private readonly HarvestSightings _sightings = new();
    private readonly GraphicSkills _graphics = new();

    public ValueTask DisposeAsync()
    {
        return _play.DisposeAsync();
    }

    private static string Say(GameText text)
    {
        return string.Format(_english, text.Format.In(_english), [.. text.Values.Select(value => value.Text ?? value.Id.ToString(_english))]);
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

    private static async Task WaitForAsync(Func<bool> condition)
    {
        var deadline = DateTime.UtcNow + Polling.Deadline;

        while (!condition())
        {
            Assert.True(DateTime.UtcNow < deadline, "The bot never got there.");
            await Task.Delay(5, TestContext.Current.CancellationToken);
        }
    }

    private static CharacterState Weighing(int weight, int maxWeight)
    {
        return new CharacterState { Key = TestPlay.Key, Name = "Character", Weight = weight, MaxWeight = maxWeight };
    }

    private HarvestActivity Activity(HarvestSettings settings, Regrowths? regrowths = null, BankingPreferences? banking = null, IPlaceZones? zones = null)
    {
        return new HarvestActivity(settings, _play.World, _play.Tables, _play.Maps, _sightings, _graphics, _play.Places, regrowths ?? new Regrowths(), _play.Time, banking: banking, zones: zones);
    }

    // The clock moves in small ticks until the report comes, whenever each of the bot's delays set its timer: moved once, it
    // could pass before a delay began, which would then wait for ever.
    private async Task<ActivityReport> ReportedAdvancingAsync(BotActivity activity, Func<ActivityReport, bool> condition)
    {
        var deadline = DateTime.UtcNow + Polling.Deadline;

        while (activity.Report is not { } report || !condition(report))
        {
            Assert.True(DateTime.UtcNow < deadline, $"The activity still says {(activity.Report is { } last ? Say(last.Doing) : "nothing")}.");
            _play.Time.Advance(TimeSpan.FromMilliseconds(100));
            await Task.Delay(5, TestContext.Current.CancellationToken);
        }

        return activity.Report;
    }

    // The tour goes to the east map, through the middle one, which holds the tree: a journey from the north map crosses it.
    private async Task<(TestConnection Connection, HarvestActivity Activity, ActivityRun Run)> CrossingTheMiddleMapAsync(Regrowths regrowths)
    {
        var (connection, bot) = await _play.EnterAsync(300, TestPlay.NorthMapId);

        _sightings.Seen(TestPlay.EastMapId, [TestPlay.Ash], _play.Time.GetUtcNow());

        var activity = Activity(new HarvestSettings { Resources = [TestPlay.Ash], SubAreas = [TestPlay.SubAreaId] }, regrowths);
        var run = bot.StartActivity(activity);

        Assert.True(await TestWalks.WalkedAsync(_play, connection, 1) >= 532);
        Assert.Equal(new MapChangeRequest { MapId = (int)TestPlay.MapId }, await TestWalks.SentAsync(_play, connection, 2));
        TestWalks.Arrive(connection, TestPlay.MapId, 20);

        return (connection, activity, run);
    }

    [Fact]
    public async Task AJourneyCrossingAMapHoldingAWantedElementStopsThereAndHarvestsIt()
    {
        var (connection, activity, run) = await CrossingTheMiddleMapAsync(new Regrowths());

        // The character walks to the tree, not to the cell leading east, then harvests it.
        Assert.NotEqual(TestPlay.ActionCell, await TestWalks.WalkedAsync(_play, connection, 3));
        Assert.Equal(new InteractiveUseRequest { SkillInstanceId = TestPlay.TreeInstanceId, ElementId = TestPlay.TreeElementId }, await TestWalks.SentAsync(_play, connection, 4));
        Assert.Equal(TestPlay.MapId, activity.Report!.Focus!.MapId);

        run.Stop();

        Assert.Equal(ActivityOutcome.Stopped, await run.Completion);
    }

    [Fact]
    public async Task AMapTheTourHoldsBackAsGrowingIsHarvestedWhenTheJourneyCrossesItAndTheServerOffersTheElement()
    {
        // Seen harvested a minute ago, a resource that takes an hour by the reckoning: the tour holds the map back, and the server
        // offers the tree on it anyway, as it grew back faster than the reckoning or unseen.
        var regrowths = new Regrowths();

        regrowths.Remember(TestPlay.TreeSkillId, new Regrowth(TimeSpan.FromHours(1), 1, null));
        _sightings.SeenElements(TestPlay.MapId, [new SightedElement(TestPlay.TreeElementId, TestPlay.TreeSkillId, TestPlay.Ash, false, _play.Time.GetUtcNow() - TimeSpan.FromMinutes(1))], _play.Time.GetUtcNow());

        var (connection, activity, run) = await CrossingTheMiddleMapAsync(regrowths);

        // The character walks to the tree, not to the cell leading east, then harvests it.
        Assert.NotEqual(TestPlay.ActionCell, await TestWalks.WalkedAsync(_play, connection, 3));
        Assert.Equal(new InteractiveUseRequest { SkillInstanceId = TestPlay.TreeInstanceId, ElementId = TestPlay.TreeElementId }, await TestWalks.SentAsync(_play, connection, 4));
        Assert.Equal(TestPlay.MapId, activity.Report!.Focus!.MapId);

        run.Stop();

        Assert.Equal(ActivityOutcome.Stopped, await run.Completion);
    }

    // The zone holds the north and east maps only: the middle map, which holds the tree, is out of it, crossed on the way east.
    private async Task<(TestConnection Connection, HarvestActivity Activity, ActivityRun Run)> CrossingTheMiddleMapOutOfTheZoneAsync()
    {
        var (connection, bot) = await _play.EnterAsync(300, TestPlay.NorthMapId);
        var zones = new TestPlaceZones().Add("woods", TestPlay.NorthMapId, TestPlay.EastMapId);
        var activity = Activity(new HarvestSettings { Resources = [TestPlay.Ash], Place = HarvestPlace.Zone, Zone = "woods" }, zones: zones);
        var run = bot.StartActivity(activity);

        Assert.True(await TestWalks.WalkedAsync(_play, connection, 1) >= 532);
        Assert.Equal(new MapChangeRequest { MapId = (int)TestPlay.MapId }, await TestWalks.SentAsync(_play, connection, 2));
        TestWalks.Arrive(connection, TestPlay.MapId, 20);

        return (connection, activity, run);
    }

    [Fact]
    public async Task AJourneyCrossingAMapOutOfTheZoneHoldingAWantedElementStopsThereAndHarvestsIt()
    {
        var (connection, activity, run) = await CrossingTheMiddleMapOutOfTheZoneAsync();

        // The character walks to the tree, not to the cell leading east, then harvests it, though the map is not of the zone.
        Assert.NotEqual(TestPlay.ActionCell, await TestWalks.WalkedAsync(_play, connection, 3));
        Assert.Equal(new InteractiveUseRequest { SkillInstanceId = TestPlay.TreeInstanceId, ElementId = TestPlay.TreeElementId }, await TestWalks.SentAsync(_play, connection, 4));
        Assert.Equal(TestPlay.MapId, activity.Report!.Focus!.MapId);

        run.Stop();

        Assert.Equal(ActivityOutcome.Stopped, await run.Completion);
    }

    [Fact]
    public async Task AnElementRefusedOnAMapOutOfTheZoneIsLeftAndTheJourneyGoesOnToTheZone()
    {
        var (connection, activity, run) = await CrossingTheMiddleMapOutOfTheZoneAsync();

        // The tree is refused: the map is left for the tour, and the journey goes on east instead of stopping on it again.
        Assert.NotEqual(TestPlay.ActionCell, await TestWalks.WalkedAsync(_play, connection, 3));
        Assert.IsType<InteractiveUseRequest>(await TestWalks.SentAsync(_play, connection, 4));
        connection.Server(new InteractiveUseErrorEvent { ElementId = TestPlay.TreeElementId });

        Assert.Equal(TestPlay.ActionCell, await TestWalks.WalkedAsync(_play, connection, 5));

        // A map out of the zone is no map of the tour: the maps gone through are the zone's north map alone, the crossed one would make 2.
        var report = await ReportedAsync(activity, report => report.Progress is not null);

        Assert.Equal(1, report.Progress!.Done);

        run.Stop();

        Assert.Equal(ActivityOutcome.Stopped, await run.Completion);
    }

    [Fact]
    public async Task AnElementTheServerRefusesIsLeftAndTheTourGoesOnToTheEastMap()
    {
        var (connection, _, run) = await CrossingTheMiddleMapAsync(new Regrowths());

        // The tree is refused: the map is gone through, and the journey goes on from it instead of stopping again.
        Assert.NotEqual(TestPlay.ActionCell, await TestWalks.WalkedAsync(_play, connection, 3));
        Assert.IsType<InteractiveUseRequest>(await TestWalks.SentAsync(_play, connection, 4));
        connection.Server(new InteractiveUseErrorEvent { ElementId = TestPlay.TreeElementId });

        Assert.Equal(TestPlay.ActionCell, await TestWalks.WalkedAsync(_play, connection, 5));

        run.Stop();

        Assert.Equal(ActivityOutcome.Stopped, await run.Completion);
    }

    [Fact]
    public async Task TheTourWeighsTheLevelsTheCharacterHasAndAMapHoldingOnlyWhatItCannotHarvestIsNotProbable()
    {
        var (connection, bot) = await _play.EnterAsync(433);

        connection.Server(new JobExperiencesEvent { Jobs = { new JobExperience { JobId = TestPlay.Lumberjack, Level = 1 } } });
        await WaitForAsync(() => bot.State.Jobs.ContainsKey(TestPlay.Lumberjack));

        // A bot saw the chestnut, which asks the lumberjack's level 20, on the map north of the character's, who is level 1 (D417).
        _sightings.SeenElements(TestPlay.NorthMapId, [new SightedElement(1, TestPlay.ChestnutSkillId, TestPlay.Chestnut, true)], DateTimeOffset.UnixEpoch);

        var activity = Activity(new HarvestSettings { Resources = [TestPlay.Chestnut, TestPlay.Ash], SubAreas = [TestPlay.SubAreaId] });
        var run = bot.StartActivity(activity);

        await TestWalks.WalkedAsync(_play, connection, 1);

        Assert.Equal(new InteractiveUseRequest { SkillInstanceId = TestPlay.TreeInstanceId, ElementId = TestPlay.TreeElementId }, await connection.SentAsync(2));

        var report = await ReportedAsync(activity, report => report.Progress is not null);

        Assert.Equal("Tour 1, map 1 of 3", Say(report.Progress!.Text));
        Assert.Contains(report.Focus!.Zone, map => map.MapId == TestPlay.NorthMapId && map.State is ZoneMapState.ToVisit);

        run.Stop();

        Assert.Equal(ActivityOutcome.Stopped, await run.Completion);
    }

    [Theory]
    [InlineData(19, true)]
    [InlineData(20, false)]
    public async Task TheCurrentTierAloneLeavesTheResourcesBelowItOnTheMapAndGoesOn(int lumberjack, bool cut)
    {
        var (connection, bot) = await _play.EnterAsync(433);

        connection.Server(new JobExperiencesEvent { Jobs = { new JobExperience { JobId = TestPlay.Lumberjack, Level = lumberjack } } });
        await WaitForAsync(() => bot.State.Jobs.ContainsKey(TestPlay.Lumberjack));

        // The map's tree gives the ash, of level 1; the chestnut asks 20: a lumberjack of 20 has outgrown the ash (D599).
        var activity = Activity(new HarvestSettings { Mode = HarvestMode.ByProfession, Jobs = [TestPlay.Lumberjack], CurrentTierOnly = true, SubAreas = [TestPlay.SubAreaId] });
        var run = bot.StartActivity(activity);

        await TestWalks.WalkedAsync(_play, connection, 1);

        var sent = await TestWalks.SentAsync(_play, connection, 2);

        if (cut)
            Assert.Equal(new InteractiveUseRequest { SkillInstanceId = TestPlay.TreeInstanceId, ElementId = TestPlay.TreeElementId }, sent);
        else
            Assert.IsType<MapChangeRequest>(sent);

        run.Stop();

        Assert.Equal(ActivityOutcome.Stopped, await run.Completion);
    }

    [Fact]
    public async Task TheLowerTiersOnTheWayAreHarvestedOnTheMapTheCharacterStandsOn()
    {
        var (connection, bot) = await _play.EnterAsync(433);

        connection.Server(new JobExperiencesEvent { Jobs = { new JobExperience { JobId = TestPlay.Lumberjack, Level = 20 } } });
        await WaitForAsync(() => bot.State.Jobs.ContainsKey(TestPlay.Lumberjack));

        // A lumberjack of 20 has outgrown the ash of the map's tree, which the profile still takes where it stands (D617).
        var activity = Activity(new HarvestSettings { Mode = HarvestMode.ByProfession, Jobs = [TestPlay.Lumberjack], CurrentTierOnly = true, LowerTiersOnTheWay = true, SubAreas = [TestPlay.SubAreaId] });
        var run = bot.StartActivity(activity);

        await TestWalks.WalkedAsync(_play, connection, 1);

        Assert.Equal(new InteractiveUseRequest { SkillInstanceId = TestPlay.TreeInstanceId, ElementId = TestPlay.TreeElementId }, await TestWalks.SentAsync(_play, connection, 2));

        run.Stop();

        Assert.Equal(ActivityOutcome.Stopped, await run.Completion);
    }

    [Theory]
    [InlineData(true)]
    [InlineData(false)]
    public async Task AJourneyStopsForALowerTierOnAMapItCrossesOnlyWhenTheProfileTakesThemOnTheWay(bool onTheWay)
    {
        var (connection, bot) = await _play.EnterAsync(300, TestPlay.NorthMapId);

        connection.Server(new JobExperiencesEvent { Jobs = { new JobExperience { JobId = TestPlay.Lumberjack, Level = 20 } } });
        await WaitForAsync(() => bot.State.Jobs.ContainsKey(TestPlay.Lumberjack));

        // The chestnut, the lumberjack's current tier, was seen on the east map: the tour goes there through the middle map, whose
        // tree gives the outgrown ash (D599, D617).
        _sightings.Seen(TestPlay.EastMapId, [TestPlay.Chestnut], _play.Time.GetUtcNow());

        var activity = Activity(new HarvestSettings { Mode = HarvestMode.ByProfession, Jobs = [TestPlay.Lumberjack], CurrentTierOnly = true, LowerTiersOnTheWay = onTheWay, SubAreas = [TestPlay.SubAreaId] });
        var run = bot.StartActivity(activity);

        Assert.True(await TestWalks.WalkedAsync(_play, connection, 1) >= 532);
        Assert.Equal(new MapChangeRequest { MapId = (int)TestPlay.MapId }, await TestWalks.SentAsync(_play, connection, 2));
        TestWalks.Arrive(connection, TestPlay.MapId, 20);

        if (onTheWay)
        {
            // The character walks to the tree, not to the cell leading east, then harvests it.
            Assert.NotEqual(TestPlay.ActionCell, await TestWalks.WalkedAsync(_play, connection, 3));
            Assert.Equal(new InteractiveUseRequest { SkillInstanceId = TestPlay.TreeInstanceId, ElementId = TestPlay.TreeElementId }, await TestWalks.SentAsync(_play, connection, 4));
        }
        else
        {
            Assert.Equal(TestPlay.ActionCell, await TestWalks.WalkedAsync(_play, connection, 3));
        }

        run.Stop();

        Assert.Equal(ActivityOutcome.Stopped, await run.Completion);
    }

    [Fact]
    public async Task TheWantedResourceIsHarvestedThenTheTourGoesOnToTheNextMap()
    {
        var (connection, bot) = await _play.EnterAsync(433);
        var activity = Activity(new HarvestSettings { Resources = [TestPlay.Ash], SubAreas = [TestPlay.SubAreaId] });
        var run = bot.StartActivity(activity);

        await TestWalks.WalkedAsync(_play, connection, 1);

        Assert.Equal(new InteractiveUseRequest { SkillInstanceId = TestPlay.TreeInstanceId, ElementId = TestPlay.TreeElementId }, await connection.SentAsync(2));
        Assert.Equal(TestPlay.TreeElementId, activity.Report!.Focus!.TargetElementId);
        Assert.Equal("Harvesting 303", Say(activity.Report.Doing));

        connection.Server(new InteractiveElementUpdatedEvent { Element = TestPlay.Tree(enabled: false) });
        connection.Server(new InteractiveUsedEvent { ActorId = TestPlay.CharacterId, ElementId = TestPlay.TreeElementId, SkillId = TestPlay.TreeSkillId, Duration = 15 });
        connection.Server(new InteractiveUseEndedEvent { ElementId = TestPlay.TreeElementId, SkillId = TestPlay.TreeSkillId });
        connection.Server(new ObjectAddedEvent { Object = new InventoryObject { Item = new ObjectItem { Uid = 12, ItemId = TestPlay.Ash, Quantity = 3 }, Position = 63 } });

        var travelling = await ReportedAsync(activity, report => Say(report.Doing) == "Heading to the next map");

        Assert.Equal(["303 3"], travelling.Counts.Select(count => Say(count.Text)));
        Assert.Equal(TestPlay.Ash, travelling.Counts[0].ItemId);
        Assert.True(_sightings.TryGet(TestPlay.MapId, out var seen));
        Assert.Equal([TestPlay.Ash], seen.Resources);
        Assert.Contains(travelling.Focus!.Zone, map => map.MapId == TestPlay.MapId && map.State is ZoneMapState.Visited);
        Assert.Equal("Tour 1, map 2 of 3", Say(travelling.Progress!.Text));

        // The journey to the nearest map of the tour begins with a walk to the edge, an action cell or the door.
        Assert.IsType<MapMovementRequest>(await TestWalks.SentAsync(_play, connection, 3));

        run.Stop();

        Assert.Equal(ActivityOutcome.Stopped, await run.Completion);
    }

    [Fact]
    public async Task AHarvestWhoseWalkTheServerCutsByMovingTheCharacterLeavesItsMapGoneThrough()
    {
        // Measured in a mine (D488): the walk to the ore crossed a map action; the server showed it, then answered the client's
        // confirmation with the walk's refusal and the next map in the same millisecond, never the walk's end. The map was
        // never gone through, and the tour came back to it for 18 minutes.
        var (connection, bot) = await _play.EnterAsync(433);
        var activity = Activity(new HarvestSettings { Resources = [TestPlay.Ash], SubAreas = [TestPlay.SubAreaId] });
        var run = bot.StartActivity(activity);
        var walk = Assert.IsType<MapMovementRequest>(await TestWalks.SentAsync(_play, connection, 1));

        Assert.True(CellPathfinder.TryFind(_play.Maps.Get(walk.MapId).Cells.Span, walk.KeyMovements[0] & 0xFFF, walk.KeyMovements[^1] & 0xFFF, out var path));

        var before = MapGeometry.PointOf(path.Cells.Span[^2]);

        connection.Server(new MapMovementEvent { ActorId = TestPlay.CharacterId, Cells = { path.Cells.ToArray() } });
        connection.Client(new MapMovementConfirmRequest());
        connection.Server(new MapMovementRefusedEvent { X = before.X, Y = before.Y });
        TestWalks.Arrive(connection, TestPlay.EastMapId, 20);

        // The walk ends on its confirmation's delay, on the clock, which moves only once the server named the next map.
        var report = await ReportedAdvancingAsync(activity, report => report.Focus is { MapId: TestPlay.EastMapId } && Say(report.Doing) == "Heading to the next map");

        Assert.Contains(report.Focus!.Zone, map => map.MapId == TestPlay.MapId && map.State is ZoneMapState.Visited);

        run.Stop();

        Assert.Equal(ActivityOutcome.Stopped, await run.Completion);
    }

    [Fact]
    public async Task AHarvestWhoseWalkWasRefusedLeavesItsMapGoneThroughWhenTheServerMovesTheCharacterOnlyAfterTheStep()
    {
        // The refusal ends the use at once, and what the server sends after it reaches the bot's state whenever it does: here
        // only once the step that asked the use is over, the bot waiting between two steps on a clock the test holds.
        _play.Bots.Delays = BotDelays.Measured with { BetweenSteps = TimeSpan.FromSeconds(1) };

        var (connection, bot) = await _play.EnterAsync(433);
        var activity = Activity(new HarvestSettings { Resources = [TestPlay.Ash], SubAreas = [TestPlay.SubAreaId] });
        var run = bot.StartActivity(activity);
        var walk = Assert.IsType<MapMovementRequest>(await TestWalks.SentAsync(_play, connection, 1));
        var stood = MapGeometry.PointOf(walk.KeyMovements[0] & 0xFFF);

        connection.Server(new MapMovementRefusedEvent { X = stood.X, Y = stood.Y });
        await WaitForAsync(() => run.Steps >= 1);
        TestWalks.Arrive(connection, TestPlay.EastMapId, 20);

        var report = await ReportedAdvancingAsync(activity, report => report.Focus is { MapId: TestPlay.EastMapId } && Say(report.Doing) == "Heading to the next map");

        Assert.Contains(report.Focus!.Zone, map => map.MapId == TestPlay.MapId && map.State is ZoneMapState.Visited);

        run.Stop();

        Assert.Equal(ActivityOutcome.Stopped, await run.Completion);
    }

    [Fact]
    public async Task AMapLeftDuringAPauseAfterAHarvestsRefusedWalkIsNotTakenForGoneThrough()
    {
        // Paused between two steps, the bot runs no behavior to cut: what moved the character then may be the player's hand. A
        // pause of a few seconds is longer than the delay between steps, the only wait the step after a use leaves.
        _play.Bots.Delays = BotDelays.Measured with { BetweenSteps = TimeSpan.FromSeconds(1) };

        var (connection, bot) = await _play.EnterAsync(433);
        var activity = Activity(new HarvestSettings { Resources = [TestPlay.Ash], SubAreas = [TestPlay.SubAreaId] });
        var run = bot.StartActivity(activity);
        var walk = Assert.IsType<MapMovementRequest>(await TestWalks.SentAsync(_play, connection, 1));
        var stood = MapGeometry.PointOf(walk.KeyMovements[0] & 0xFFF);

        connection.Server(new MapMovementRefusedEvent { X = stood.X, Y = stood.Y });
        await WaitForAsync(() => run.Steps >= 1);
        bot.Pause();
        await WaitForAsync(() => bot.IsPaused);
        TestWalks.Arrive(connection, TestPlay.EastMapId, 20);
        await bot.ProcessedAsync();
        _play.Time.Advance(TimeSpan.FromSeconds(5));
        bot.Resume();

        var report = await ReportedAdvancingAsync(activity, report => report.Focus is { MapId: TestPlay.EastMapId } && Say(report.Doing) == "Heading to the next map");

        Assert.Contains(report.Focus!.Zone, map => map.MapId == TestPlay.MapId && map.State is not ZoneMapState.Visited);

        run.Stop();

        Assert.Equal(ActivityOutcome.Stopped, await run.Completion);
    }

    [Fact]
    public void AProfileBanksAtTheGeneralShareOfPodsUnlessItAsksForItsOwn()
    {
        var general = new BankingPreferences { FullAt = 98 };
        var following = Activity(new HarvestSettings { FullAt = 60 }, banking: general);
        var own = Activity(new HarvestSettings { OwnBanking = true, FullAt = 60 }, banking: general);

        Assert.False(following.IsFull(Weighing(97, 100)));
        Assert.True(following.IsFull(Weighing(98, 100)));
        Assert.Equal(98, following.Watches[0].Threshold);
        Assert.True(own.IsFull(Weighing(60, 100)));
        Assert.Equal(60, own.Watches[0].Threshold);

        // The share changed while the bot plays applies at its next step.
        general.FullAt = 70;

        Assert.True(following.IsFull(Weighing(70, 100)));
    }

    // On the east map, full, with 500 kamas and a zaap known in the bank's inside, which saves a change on foot (D405).
    private async Task<TestConnection> FullAtTheEastMapAsync(BankingPreferences general, HarvestSettings settings)
    {
        var (connection, bot) = await _play.EnterAsync(300, TestPlay.EastMapId, TestPlay.SubscribedAccount);

        connection.Server(new ZaapKnownListEvent { MapIds = { TestPlay.InsideMapId } });
        connection.Server(new InventoryContentEvent { Kamas = 500 });
        connection.Server(new InventoryWeightEvent { Weight = 99, MaxWeight = 100 });
        await bot.ProcessedAsync();

        _ = bot.StartActivity(Activity(settings, banking: general));

        return connection;
    }

    [Fact]
    public async Task AFullCharacterTakesAZaapToTheBankWhenTheGeneralSettingsAllowIt()
    {
        var connection = await FullAtTheEastMapAsync(new BankingPreferences { FullAt = 98 }, new HarvestSettings { Resources = [TestPlay.Ash], Area = 1, ZaapSaving = 1 });

        Assert.Equal(new TeleportRequest { MapId = TestPlay.InsideMapId, Source = TeleporterType.Map }, await connection.SentAsync(1));
    }

    [Fact]
    public async Task AFullCharacterWalksToTheBankWhenTheGeneralSettingsTakeNoZaap()
    {
        var connection = await FullAtTheEastMapAsync(new BankingPreferences { FullAt = 98, UseZaaps = false }, new HarvestSettings { Resources = [TestPlay.Ash], Area = 1, ZaapSaving = 1 });

        Assert.IsType<MapMovementRequest>(await TestWalks.SentAsync(_play, connection, 1));
        Assert.DoesNotContain(connection.Sent, request => request is TeleportRequest);
    }

    [Fact]
    public async Task AProfileWithItsOwnBankingTakesNoZaapWhateverTheGeneralSettingsSay()
    {
        var connection = await FullAtTheEastMapAsync(new BankingPreferences { FullAt = 98 }, new HarvestSettings { Resources = [TestPlay.Ash], Area = 1, ZaapSaving = 1, OwnBanking = true, FullAt = 90, UseZaaps = false });

        Assert.IsType<MapMovementRequest>(await TestWalks.SentAsync(_play, connection, 1));
        Assert.DoesNotContain(connection.Sent, request => request is TeleportRequest);
    }

    [Fact]
    public async Task AProfileThatTakesNoZaapWalksToTheBankWhateverTheGeneralSettingsSay()
    {
        var connection = await FullAtTheEastMapAsync(new BankingPreferences { FullAt = 98 }, new HarvestSettings { Resources = [TestPlay.Ash], Area = 1, ZaapSaving = 1, UseZaaps = false });

        Assert.IsType<MapMovementRequest>(await TestWalks.SentAsync(_play, connection, 1));
        Assert.DoesNotContain(connection.Sent, request => request is TeleportRequest);
    }

    [Fact]
    public void AProfileThatTakesNoZaapTakesNoneOnAnyOfItsJourneys()
    {
        Assert.True(Activity(new HarvestSettings()).UsesTeleports);
        Assert.False(Activity(new HarvestSettings { UseZaaps = false }).UsesTeleports);
        Assert.False(Activity(new HarvestSettings { OwnBanking = true, UseZaaps = false }).UsesTeleports);
    }

    [Fact]
    public void AHarvestProfileChoosesTheDropsOfTheFightsItsAIPlaysUnlessItSaysOtherwise()
    {
        Assert.Equal(ChallengeReward.Drop, Activity(new HarvestSettings()).ChallengeReward);
        Assert.Equal(ChallengeReward.Client, Activity(new HarvestSettings { ChallengeReward = ChallengeReward.Client }).ChallengeReward);
    }

    [Fact]
    public void AHarvestProfilePlaysForTheEasyChallengesOfTheFightsItsAIPlaysUnlessItSaysOtherwise()
    {
        Assert.Equal(ChallengePlay.Easy, Activity(new HarvestSettings()).Challenges);
        Assert.Equal(ChallengePlay.None, Activity(new HarvestSettings { Challenges = ChallengePlay.None }).Challenges);
    }

    [Fact]
    public async Task ThePlaceTheActivityChoosesIsTheSubAreaRichestInWhatTheCharacterCanHarvestNamedFirst()
    {
        var (connection, bot) = await _play.EnterAsync(433);
        var activity = Activity(new HarvestSettings { Mode = HarvestMode.ByProfession, Jobs = [TestPlay.Lumberjack], Place = HarvestPlace.Automatic });
        var run = bot.StartActivity(activity);

        await TestWalks.WalkedAsync(_play, connection, 1);

        Assert.Equal(new InteractiveUseRequest { SkillInstanceId = TestPlay.TreeInstanceId, ElementId = TestPlay.TreeElementId }, await connection.SentAsync(2));
        // The interior with elements counts: the sub-area lists the chestnut, which no map showed, and no level weighs it yet (D444).
        Assert.Equal($"{TestPlay.SubAreaId}, tour 1, map 1 of 4", Say(activity.Report!.Progress!.Text));
        Assert.Equal(5, activity.TeleportChanges);

        run.Stop();

        Assert.Equal(ActivityOutcome.Stopped, await run.Completion);
    }

    [Fact]
    public async Task AResourceAboveTheCharactersProfessionIsWarnedOfAndLeftForTheOthers()
    {
        var (connection, bot) = await _play.EnterAsync(190);
        var activity = Activity(new HarvestSettings { Resources = [TestPlay.Chestnut, TestPlay.Ash], Area = 1 });
        var run = bot.StartActivity(activity);

        Assert.Equal(new InteractiveUseRequest { SkillInstanceId = TestPlay.TreeInstanceId, ElementId = TestPlay.TreeElementId }, await connection.SentAsync(1));

        var report = activity.Report!;

        Assert.Equal(["473 needs 2 20, the character is 1"], report.Warnings.Select(Say));
        Assert.Equal(["473 0", "303 0"], report.Counts.Select(count => Say(count.Text)));
        Assert.Equal([TestPlay.TreeElementId], report.Focus!.WantedElementIds);

        run.Stop();
        await run.Completion;
    }

    [Fact]
    public async Task AFullCharacterBanksWhatHarvestingBringsAndKeepsTheRest()
    {
        var (connection, bot) = await _play.EnterAsync(396, TestPlay.InsideMapId);

        connection.Server(new InventoryContentEvent
        {
            Kamas = 1_000,
            Objects =
            {
                new InventoryObject { Item = new ObjectItem { Uid = 30, ItemId = 2_400, Quantity = 1 }, Position = 1 },
                new InventoryObject { Item = new ObjectItem { Uid = 12, ItemId = TestPlay.Ash, Quantity = 40 }, Position = 63 },
                new InventoryObject { Item = new ObjectItem { Uid = 13, ItemId = 1_782, Quantity = 21 }, Position = 63 },
            },
        });
        connection.Server(new InventoryWeightEvent { Weight = 7_000, MaxWeight = 7_590 });
        await bot.ProcessedAsync();

        var activity = Activity(new HarvestSettings { Resources = [TestPlay.Ash], SubAreas = [TestPlay.SubAreaId] });
        var run = bot.StartActivity(activity);

        Assert.IsType<NpcActionRequest>(await TestWalks.SentAsync(_play, connection, 1));
        Assert.Equal("Going to the bank", Say(activity.Report!.Doing));

        connection.Server(new NpcDialogCreationEvent { MapId = TestPlay.InsideMapId, NpcActorId = TestPlay.BankerActorId });
        connection.Server(new NpcDialogQuestionEvent { MessageId = 48_366, Replies = { new NpcReply { ReplyId = TestPlay.ChestReplyId } } });

        Assert.Equal(new NpcDialogReplyRequest { ReplyId = TestPlay.ChestReplyId }, await TestWalks.SentAsync(_play, connection, 2));

        connection.Server(new DialogLeaveEvent { Type = DialogType.Npc });
        connection.Server(new ExchangeStartedWithStorageEvent { Type = ExchangeType.Storage, MaxSlots = int.MaxValue });
        connection.Server(new StorageContentEvent { Kamas = 5 });

        Assert.Equal(new ExchangeTransferFromInventoryRequest { Uids = { 12 } }, await TestWalks.SentAsync(_play, connection, 3));

        connection.Server(new ObjectsDeletedEvent { Uids = { 12 } });
        connection.Server(new InventoryWeightEvent { Weight = 700, MaxWeight = 7_590 });

        Assert.Equal(new DialogLeaveRequest(), await TestWalks.SentAsync(_play, connection, 4));

        connection.Server(new ExchangeLeaveEvent { Type = DialogType.Storage });

        var after = await ReportedAsync(activity, report => report.Counts.Any(count => Say(count.Text) == "1 bank"));

        Assert.Equal(["303 0", "1 bank"], after.Counts.Select(count => Say(count.Text)));
        Assert.Equal([13, 30], bot.State.Inventory.Keys);

        run.Stop();
        await run.Completion;
    }

    [Fact]
    public async Task ACharacterStillFullOnceBankedFailsTheActivitySayingWhatToChange()
    {
        var (connection, bot) = await _play.EnterAsync(396, TestPlay.InsideMapId);

        connection.Server(new InventoryContentEvent
        {
            Objects =
            {
                new InventoryObject { Item = new ObjectItem { Uid = 12, ItemId = TestPlay.Ash, Quantity = 40 }, Position = 63 },
                new InventoryObject { Item = new ObjectItem { Uid = 13, ItemId = 1_782, Quantity = 300 }, Position = 63 },
            },
        });
        connection.Server(new InventoryWeightEvent { Weight = 7_000, MaxWeight = 7_590 });
        await bot.ProcessedAsync();

        var run = bot.StartActivity(Activity(new HarvestSettings { Resources = [TestPlay.Ash], SubAreas = [TestPlay.SubAreaId] }));

        await TestWalks.SentAsync(_play, connection, 1);
        connection.Server(new NpcDialogCreationEvent { MapId = TestPlay.InsideMapId, NpcActorId = TestPlay.BankerActorId });
        connection.Server(new NpcDialogQuestionEvent { MessageId = 48_366, Replies = { new NpcReply { ReplyId = TestPlay.ChestReplyId } } });
        await TestWalks.SentAsync(_play, connection, 2);
        connection.Server(new DialogLeaveEvent { Type = DialogType.Npc });
        connection.Server(new ExchangeStartedWithStorageEvent { Type = ExchangeType.Storage, MaxSlots = int.MaxValue });
        connection.Server(new StorageContentEvent());
        await TestWalks.SentAsync(_play, connection, 3);

        // The ash goes; what is left still weighs more than the share the character banks at.
        connection.Server(new ObjectsDeletedEvent { Uids = { 12 } });
        connection.Server(new InventoryWeightEvent { Weight = 6_900, MaxWeight = 7_590 });
        await TestWalks.SentAsync(_play, connection, 4);
        connection.Server(new ExchangeLeaveEvent { Type = DialogType.Storage });

        Assert.Equal(ActivityOutcome.Failed, await run.Completion.WaitAsync(TimeSpan.FromSeconds(10), TestContext.Current.CancellationToken));

        var failure = Assert.IsType<ActivityException>(run.Failure);

        Assert.StartsWith("Still full once banked, 6900 of 7590 pods: what is left is not harvest.", Say(failure.Reason!), StringComparison.Ordinal);
        Assert.Contains("90%", Say(failure.Reason!), StringComparison.Ordinal);
    }

    [Fact]
    public async Task ACharacterStillFullOfTheEquipmentItKeepsFailsTheActivityRatherThanBankAgain()
    {
        // D592: the bank is asked for the ash alone, all but what is worn though the profile banks; the amulets stay, which the player
        // alone takes out.
        var (connection, bot) = await _play.EnterAsync(396, TestPlay.InsideMapId);

        connection.Server(new InventoryContentEvent
        {
            Objects =
            {
                new InventoryObject { Item = new ObjectItem { Uid = 12, ItemId = TestPlay.Ash, Quantity = 40 }, Position = 63 },
                new InventoryObject { Item = new ObjectItem { Uid = 13, ItemId = TestPlay.Amulet, Quantity = 690 }, Position = 63 },
            },
        });
        connection.Server(new InventoryWeightEvent { Weight = 7_100, MaxWeight = 7_590 });
        await bot.ProcessedAsync();

        var run = bot.StartActivity(Activity(new HarvestSettings { Resources = [TestPlay.Ash], SubAreas = [TestPlay.SubAreaId], Deposit = HarvestDeposit.AllButWorn }));

        await TestWalks.SentAsync(_play, connection, 1);
        connection.Server(new NpcDialogCreationEvent { MapId = TestPlay.InsideMapId, NpcActorId = TestPlay.BankerActorId });
        connection.Server(new NpcDialogQuestionEvent { MessageId = 48_366, Replies = { new NpcReply { ReplyId = TestPlay.ChestReplyId } } });
        await TestWalks.SentAsync(_play, connection, 2);
        connection.Server(new DialogLeaveEvent { Type = DialogType.Npc });
        connection.Server(new ExchangeStartedWithStorageEvent { Type = ExchangeType.Storage, MaxSlots = int.MaxValue });
        connection.Server(new StorageContentEvent());

        Assert.Equal([12], Assert.IsType<ExchangeTransferFromInventoryRequest>(await TestWalks.SentAsync(_play, connection, 3)).Uids);

        connection.Server(new ObjectsDeletedEvent { Uids = { 12 } });
        connection.Server(new InventoryWeightEvent { Weight = 6_900, MaxWeight = 7_590 });
        await TestWalks.SentAsync(_play, connection, 4);
        connection.Server(new ExchangeLeaveEvent { Type = DialogType.Storage });

        Assert.Equal(ActivityOutcome.Failed, await run.Completion.WaitAsync(TimeSpan.FromSeconds(10), TestContext.Current.CancellationToken));

        var failure = Assert.IsType<ActivityException>(run.Failure);

        Assert.True(failure.IsFinal);
        Assert.StartsWith("Still full once banked, 6900 of 7590 pods: the equipment the profile keeps fills the bags.", Say(failure.Reason!), StringComparison.Ordinal);
    }

    [Fact]
    public async Task AZoneWithoutAMapFailsTheActivitySayingWhy()
    {
        var (_, bot) = await _play.EnterAsync(300);
        var run = bot.StartActivity(Activity(new HarvestSettings { Resources = [TestPlay.Ash], SubAreas = [999] }));

        Assert.Equal(ActivityOutcome.Failed, await run.Completion);

        var failure = Assert.IsType<ActivityException>(run.Failure);

        Assert.Equal("The zone holds no map to harvest.", Say(failure.Reason!));
    }

    [Fact]
    public async Task AZoneOfTheProjectIsTheTourOfAProfileWhosePlaceIsOne()
    {
        var (_, bot) = await _play.EnterAsync(300, TestPlay.NorthMapId);
        var zones = new TestPlaceZones().Add("woods", TestPlay.NorthMapId, TestPlay.EastMapId);
        var activity = Activity(new HarvestSettings { Resources = [TestPlay.Ash], Place = HarvestPlace.Zone, Zone = "woods", SubAreas = [999] }, zones: zones);
        var run = bot.StartActivity(activity);
        var report = await ReportedAsync(activity, report => report.Focus is not null);

        Assert.Equal(new[] { TestPlay.NorthMapId, TestPlay.EastMapId }.Order(), report.Focus!.Zone.Select(map => map.MapId).Order());

        run.Stop();

        Assert.Equal(ActivityOutcome.Stopped, await run.Completion);
    }

    [Theory]
    [InlineData("gone")]
    [InlineData("")]
    public async Task AZoneNoLongerInTheProjectFailsTheActivitySayingSo(string zone)
    {
        var (_, bot) = await _play.EnterAsync(300);
        var run = bot.StartActivity(Activity(new HarvestSettings { Resources = [TestPlay.Ash], Place = HarvestPlace.Zone, Zone = zone }, zones: new TestPlaceZones().Add("woods", TestPlay.MapId)));

        Assert.Equal(ActivityOutcome.Failed, await run.Completion);
        Assert.Equal("The zone this profile names is not in the project.", Say(Assert.IsType<ActivityException>(run.Failure).Reason!));
    }

    [Fact]
    public async Task AZoneHoldingNoMapTheCharacterCanTravelToFailsTheActivityAsAnEmptyZoneDoes()
    {
        var (_, bot) = await _play.EnterAsync(300);
        var run = bot.StartActivity(Activity(new HarvestSettings { Resources = [TestPlay.Ash], Place = HarvestPlace.Zone, Zone = "empty" }, zones: new TestPlaceZones().Add("empty")));

        Assert.Equal(ActivityOutcome.Failed, await run.Completion);
        Assert.Equal("The zone holds no map to harvest.", Say(Assert.IsType<ActivityException>(run.Failure).Reason!));
    }

    [Fact]
    public async Task AFightResumesTheActivityWhichSaysItWaitsMeanwhile()
    {
        var (connection, bot) = await _play.EnterAsync(433);
        var activity = Activity(new HarvestSettings { Resources = [TestPlay.Ash], SubAreas = [TestPlay.SubAreaId] });
        var run = bot.StartActivity(activity);

        await connection.SentAsync(1);
        connection.Server(new ContextDestroyEvent());
        connection.Server(new ContextCreationEvent { Context = ContextCreationEvent.Types.GameContext.Fight });

        await ReportedAsync(activity, report => Say(report.Doing) == "Attacked: waiting for the fight's end");
        Assert.Equal(Interruption.Fight, run.LastInterruption);
        Assert.False(run.IsOver);

        run.Stop();

        Assert.Equal(ActivityOutcome.Stopped, await run.Completion);
    }

    [Fact]
    public void ACharacterIsFullAtTheSettingsShareOfItsPods()
    {
        var activity = Activity(new HarvestSettings { OwnBanking = true, FullAt = 80 });

        Assert.False(activity.IsFull(Weighing(6_071, 7_590)));
        Assert.True(activity.IsFull(Weighing(6_072, 7_590)));
        Assert.False(activity.IsFull(Weighing(0, 0)));
    }

    [Fact]
    public void AProfileGoingOnFullNeverBanksOnItsPods()
    {
        // The owner's choice (D578): neither the bank nor the chest, the character goes on over its pods.
        var activity = Activity(new HarvestSettings { DepositTo = HarvestDepositPlace.GoOnFull });

        Assert.False(activity.IsFull(Weighing(8_000, 7_590)));
        Assert.DoesNotContain(activity.Watches, watch => watch.Gauge is WatchedGauge.Pods);
    }

    private async Task<(TestConnection Connection, HarvestActivity Activity, ActivityRun Run)> HarvestingOverItsPodsAsync()
    {
        var (connection, bot) = await _play.EnterAsync(433);

        connection.Server(new InventoryWeightEvent { Weight = 7_600, MaxWeight = 7_590 });
        await bot.ProcessedAsync();

        var activity = Activity(new HarvestSettings { Resources = [TestPlay.Ash], SubAreas = [TestPlay.SubAreaId], DepositTo = HarvestDepositPlace.GoOnFull });
        var run = bot.StartActivity(activity);

        await TestWalks.WalkedAsync(_play, connection, 1);
        Assert.Equal(new InteractiveUseRequest { SkillInstanceId = TestPlay.TreeInstanceId, ElementId = TestPlay.TreeElementId }, await connection.SentAsync(2));

        return (connection, activity, run);
    }

    [Fact]
    public async Task AHarvestGoingOnFullHarvestsOverItsPodsAndItsCardSaysTheCharacterIsFull()
    {
        var (_, activity, run) = await HarvestingOverItsPodsAsync();

        var report = await ReportedAsync(activity, report => !report.Warnings.IsEmpty);

        Assert.Equal(["Full: 7600 of 7590 pods. The profile goes on without the bank."], report.Warnings.Select(Say));

        run.Stop();

        Assert.Equal(ActivityOutcome.Stopped, await run.Completion);
    }

    [Fact]
    public async Task AHarvestTheServerRefusesOnceOverThePodsIsLeftAndTheTourGoesOn()
    {
        // Another player may have taken the tree an instant before: one refusal says nothing of the pods (D578, FullRefusals).
        var (connection, _, run) = await HarvestingOverItsPodsAsync();

        connection.Server(new InteractiveUseErrorEvent { ElementId = TestPlay.TreeElementId });

        // The tree left, the tour walks on to its next map.
        await TestWalks.WalkedAsync(_play, connection, 3);
        Assert.False(run.IsOver);

        run.Stop();

        Assert.Equal(ActivityOutcome.Stopped, await run.Completion);
    }

    [Fact]
    public void TheHarvestEndedOverThePodsSaysWhyAndWhatToChange()
    {
        var reason = GameText.Of(HarvestTexts.Text("FailRefusedFull"), GameTextValue.Number(7_600), GameTextValue.Number(7_590));

        Assert.Equal("Full, 7600 of 7590 pods: the server refuses the harvests. Choose a chest to bank in, in the profile.", Say(reason));
    }

    [Fact]
    public void AProfileOfMulesHasItsCharacterFightAsAMule()
    {
        Assert.True(Activity(new HarvestSettings { Mule = true }).FightsAsMule);
        Assert.False(Activity(new HarvestSettings()).FightsAsMule);
    }

    [Fact]
    public async Task AFightAsAHarvestEndsIsAProtectorsAndPausesTheBotWhenTheProfileSaysSo()
    {
        var (connection, bot) = await _play.EnterAsync(433);
        var activity = Activity(new HarvestSettings { Resources = [TestPlay.Ash], SubAreas = [TestPlay.SubAreaId], AfterFight = HarvestAfterFight.Pause });
        var run = bot.StartActivity(activity);

        await TestWalks.WalkedAsync(_play, connection, 1);
        await connection.SentAsync(2);

        // Measured: the protector's fight comes 2 ms after the harvest's end, its objects between.
        connection.Server(new InteractiveUsedEvent { ActorId = TestPlay.CharacterId, ElementId = TestPlay.TreeElementId, SkillId = TestPlay.TreeSkillId, Duration = 30 });
        connection.Server(new InteractiveUseEndedEvent { ElementId = TestPlay.TreeElementId, SkillId = TestPlay.TreeSkillId });
        connection.Server(new ContextDestroyEvent());
        connection.Server(new ContextCreationEvent { Context = ContextCreationEvent.Types.GameContext.Fight });

        var fighting = await ReportedAsync(activity, report => Say(report.Doing) == "A protector attacked: waiting for the fight's end");

        Assert.Contains("1 fight, protectors 1", fighting.Counts.Select(count => Say(count.Text)));

        // The AI plays the fight first: the profile's answer comes once it is over (D198).
        await bot.ProcessedAsync();
        Assert.False(bot.IsPaused);

        connection.Server(Ended(FightOutcome.Won));
        connection.Server(new ContextDestroyEvent());
        connection.Server(new ContextCreationEvent { Context = ContextCreationEvent.Types.GameContext.Roleplay });
        await WaitForAsync(() => bot.IsPaused);

        var interrupted = bot.Journal.All().OfType<ActivityInterruptedEntry>().Single();

        Assert.Equal((Interruption.Fight, InterruptionResponse.Pause), (interrupted.Reason, interrupted.Response));
        Assert.Equal("a protector, as harvesting 303 ended", Say(interrupted.Note!));
        Assert.Contains(bot.Journal.All(), entry => entry is BotEventEntry { Event: BotEvent.PausedAfterFight });
        Assert.False(run.IsOver);

        run.Stop();

        Assert.Equal(ActivityOutcome.Stopped, await run.Completion);
    }

    [Fact]
    public async Task AFightOtherwiseIsAnAggressionAndEndsTheActivityWhenTheProfileSaysSo()
    {
        var (connection, bot) = await _play.EnterAsync(433);
        var activity = Activity(new HarvestSettings { Resources = [TestPlay.Ash], SubAreas = [TestPlay.SubAreaId], AfterFight = HarvestAfterFight.Stop });
        var run = bot.StartActivity(activity);

        await connection.SentAsync(1);
        connection.Server(new ContextDestroyEvent());
        connection.Server(new ContextCreationEvent { Context = ContextCreationEvent.Types.GameContext.Fight });
        await bot.ProcessedAsync();

        Assert.False(run.IsOver);

        connection.Server(new ContextDestroyEvent());
        connection.Server(new ContextCreationEvent { Context = ContextCreationEvent.Types.GameContext.Roleplay });

        Assert.Equal(ActivityOutcome.Stopped, await run.Completion);
        Assert.Equal("an aggression", Say(bot.Journal.All().OfType<ActivityInterruptedEntry>().Single().Note!));
        Assert.False(bot.IsPaused);
    }

    [Fact]
    public async Task ALostFightIsAnsweredAsTheProfileSaysHoweverManyCameInARow()
    {
        var (connection, bot) = await _play.EnterAsync(433);
        var activity = Activity(new HarvestSettings { Resources = [TestPlay.Ash], SubAreas = [TestPlay.SubAreaId], AfterLostFight = HarvestAfterFight.Pause });
        var run = bot.StartActivity(activity);

        await connection.SentAsync(1);
        connection.Server(new ContextDestroyEvent());
        connection.Server(new ContextCreationEvent { Context = ContextCreationEvent.Types.GameContext.Fight });
        connection.Server(Ended(FightOutcome.Lost));
        connection.Server(new ContextDestroyEvent());
        connection.Server(new ContextCreationEvent { Context = ContextCreationEvent.Types.GameContext.Roleplay });
        await WaitForAsync(() => bot.IsPaused);

        Assert.Equal(InterruptionResponse.Resume, bot.Journal.All().OfType<ActivityInterruptedEntry>().Single().Response);

        // The owner's choice (D481): losses in a row no longer end the harvest, the third as the first.
        Assert.Equal(InterruptionResponse.Pause, activity.OnFightOver(new FightEnd(FightOutcome.Lost, 0, 0, ImmutableSortedDictionary<int, int>.Empty), InterruptionResponse.Resume));
        Assert.Equal(InterruptionResponse.Pause, activity.OnFightOver(new FightEnd(FightOutcome.Lost, 0, 0, ImmutableSortedDictionary<int, int>.Empty), InterruptionResponse.Resume));
        Assert.Equal(InterruptionResponse.Pause, activity.OnFightOver(new FightEnd(FightOutcome.Lost, 0, 0, ImmutableSortedDictionary<int, int>.Empty), InterruptionResponse.Resume));
        Assert.Equal(InterruptionResponse.Resume, activity.OnFightOver(new FightEnd(FightOutcome.Won, 0, 0, ImmutableSortedDictionary<int, int>.Empty), InterruptionResponse.Resume));
        Assert.False(run.IsOver);

        run.Stop();

        Assert.Equal(ActivityOutcome.Stopped, await run.Completion);
    }

    [Fact]
    public async Task ProtectorsBeatingTheCharacterAgainAndAgainNeverEndTheHarvest()
    {
        var (connection, bot) = await _play.EnterAsync(433);
        var activity = Activity(new HarvestSettings { Resources = [TestPlay.Ash], SubAreas = [TestPlay.SubAreaId] });
        var run = bot.StartActivity(activity);

        await TestWalks.WalkedAsync(_play, connection, 1);
        await connection.SentAsync(2);

        // Measured on the owner's game of 2026-11-21: a scarecrow beat the farmer 11 times in 14, three in a row ending the
        // harvest until the server closed the idle connection 30 minutes later.
        for (var lost = 1; lost <= 4; lost++)
        {
            var sent = connection.Sent.Count;

            connection.Server(new InteractiveUsedEvent { ActorId = TestPlay.CharacterId, ElementId = TestPlay.TreeElementId, SkillId = TestPlay.TreeSkillId, Duration = 30 });
            connection.Server(new InteractiveUseEndedEvent { ElementId = TestPlay.TreeElementId, SkillId = TestPlay.TreeSkillId });
            connection.Server(new ContextDestroyEvent());
            connection.Server(new ContextCreationEvent { Context = ContextCreationEvent.Types.GameContext.Fight });
            connection.Server(Ended(FightOutcome.Lost));
            connection.Server(new ContextDestroyEvent());
            connection.Server(new ContextCreationEvent { Context = ContextCreationEvent.Types.GameContext.Roleplay });

            await connection.SentAsync(sent + 1);

            Assert.False(run.IsOver, $"The harvest ended after {lost} fights lost in a row.");
        }

        run.Stop();

        Assert.Equal(ActivityOutcome.Stopped, await run.Completion);
    }

    [Fact]
    public async Task TheMapAFightWasLostOnIsLeftForTheZonesOtherMaps()
    {
        // The owner's farmer lost 31 fights of 25 and 26 November on two maps of its zone, coming back to them after each (D582).
        var (connection, bot) = await _play.EnterAsync(433);
        var activity = Activity(new HarvestSettings { Resources = [TestPlay.Ash], SubAreas = [TestPlay.SubAreaId] });
        var run = bot.StartActivity(activity);

        await TestWalks.WalkedAsync(_play, connection, 1);
        Assert.IsType<InteractiveUseRequest>(await connection.SentAsync(2));

        connection.Server(new ContextDestroyEvent());
        connection.Server(new ContextCreationEvent { Context = ContextCreationEvent.Types.GameContext.Fight });
        connection.Server(Ended(FightOutcome.Lost));
        connection.Server(new ContextDestroyEvent());
        connection.Server(new ContextCreationEvent { Context = ContextCreationEvent.Types.GameContext.Roleplay });

        Assert.IsNotType<InteractiveUseRequest>(await TestWalks.SentAsync(_play, connection, 3));

        run.Stop();

        Assert.Equal(ActivityOutcome.Stopped, await run.Completion);
    }

    [Fact]
    public async Task AProtectorThatBeatTheCharacterLeavesItsMapInTheTours()
    {
        // The owner's ask (D582): a protector comes of the resource harvested, wherever it grows, so it shuts no map.
        var (connection, bot) = await _play.EnterAsync(433);
        var activity = Activity(new HarvestSettings { Resources = [TestPlay.Ash], SubAreas = [TestPlay.SubAreaId] });
        var run = bot.StartActivity(activity);

        await TestWalks.WalkedAsync(_play, connection, 1);
        await connection.SentAsync(2);

        connection.Server(new InteractiveUsedEvent { ActorId = TestPlay.CharacterId, ElementId = TestPlay.TreeElementId, SkillId = TestPlay.TreeSkillId, Duration = 30 });
        connection.Server(new InteractiveUseEndedEvent { ElementId = TestPlay.TreeElementId, SkillId = TestPlay.TreeSkillId });
        connection.Server(new ContextDestroyEvent());
        connection.Server(new ContextCreationEvent { Context = ContextCreationEvent.Types.GameContext.Fight });
        connection.Server(Ended(FightOutcome.Lost));
        connection.Server(new ContextDestroyEvent());
        connection.Server(new ContextCreationEvent { Context = ContextCreationEvent.Types.GameContext.Roleplay });
        Assert.IsType<InteractiveUseRequest>(await TestWalks.SentAsync(_play, connection, 3));
        Assert.StartsWith("a protector", Say(bot.Journal.All().OfType<ActivityInterruptedEntry>().Single().Note!), StringComparison.Ordinal);

        run.Stop();

        Assert.Equal(ActivityOutcome.Stopped, await run.Completion);
    }

    [Fact]
    public async Task AfterALostFightTheCharacterWaitsForItsWholeLifeBeforeItGoesOn()
    {
        var (connection, bot) = await _play.EnterAsync(433);
        var activity = Activity(new HarvestSettings { Resources = [TestPlay.Ash], SubAreas = [TestPlay.SubAreaId] });
        var run = bot.StartActivity(activity);

        await TestWalks.WalkedAsync(_play, connection, 1);
        await connection.SentAsync(2);

        // Measured on the owner's game of 2026-11-21: a lost fight leaves half the life, 105 of 209, never under the default
        // share of 50; the owner's choice (D481), the character waits for its whole life, a point each half second.
        connection.Server(new InteractiveUsedEvent { ActorId = TestPlay.CharacterId, ElementId = TestPlay.TreeElementId, SkillId = TestPlay.TreeSkillId, Duration = 30 });
        connection.Server(new InteractiveUseEndedEvent { ElementId = TestPlay.TreeElementId, SkillId = TestPlay.TreeSkillId });
        connection.Server(new ContextDestroyEvent());
        connection.Server(new ContextCreationEvent { Context = ContextCreationEvent.Types.GameContext.Fight });
        connection.Server(Ended(FightOutcome.Lost));
        connection.Server(new LifeRegenEndEvent { Life = 105, MaxLife = 209 });
        connection.Server(new ContextDestroyEvent());
        connection.Server(new ContextCreationEvent { Context = ContextCreationEvent.Types.GameContext.Roleplay });
        connection.Server(new LifeRegenStartEvent { Interval = 5 });

        await ReportedAsync(activity, report => Say(report.Doing) == "Regaining life after a lost fight: 105 of 209");

        // A point at a time, until the harvest goes on: the report comes before the wait's timer exists, which a clock moved at
        // once would leave waiting a whole delay that never comes. The 104 points lacking take 52 seconds.
        var regenerating = _play.Time.GetUtcNow();

        await _play.AdvanceUntilAsync(() => connection.Sent.Count >= 3, TimeSpan.FromMilliseconds(500));
        Assert.True(_play.Time.GetUtcNow() - regenerating >= TimeSpan.FromSeconds(52), "The harvest went on before the life was whole.");
        Assert.False(run.IsOver);

        run.Stop();

        Assert.Equal(ActivityOutcome.Stopped, await run.Completion);
    }

    [Fact]
    public async Task ADialogLeftOpenAMinuteIsLeftAndTheHarvestGoesOn()
    {
        var (connection, bot) = await _play.EnterAsync(433);

        connection.Server(new NpcDialogCreationEvent { MapId = TestPlay.MapId, NpcActorId = TestPlay.WayActorId });
        await bot.ProcessedAsync();

        var started = _play.Time.GetUtcNow();
        var run = bot.StartActivity(Activity(new HarvestSettings { Resources = [TestPlay.Ash], SubAreas = [TestPlay.SubAreaId] }));

        // The run leaves it before its first step (D573); the server keeping it, a minute busy at a step's start, the character
        // is put back in order as after an interruption (D484).
        Assert.Equal(new DialogLeaveRequest(), await TestWalks.SentAsync(_play, connection, 1));
        Assert.True(_play.Time.GetUtcNow() - started < BusyWait.Delay);
        Assert.Equal(new DialogLeaveRequest(), await TestWalks.SentAsync(_play, connection, 2));
        Assert.True(_play.Time.GetUtcNow() - started >= TimeSpan.FromMinutes(1));

        connection.Server(new DialogLeaveEvent());

        await TestWalks.WalkedAsync(_play, connection, 3);
        Assert.False(run.IsOver);

        run.Stop();

        Assert.Equal(ActivityOutcome.Stopped, await run.Completion);
    }

    [Fact]
    public async Task AUseThatNeverEndsFailsTheHarvestSayingWhyAMinuteAfterTheCharacterWasPutBackInOrder()
    {
        var (connection, bot) = await _play.EnterAsync(433);

        connection.Server(new InteractiveUsedEvent { ActorId = TestPlay.CharacterId, ElementId = TestPlay.TreeElementId, SkillId = TestPlay.TreeSkillId, Duration = 30 });
        await bot.ProcessedAsync();

        // The activity's own failure, which its run would restart otherwise (D519).
        var started = _play.Time.GetUtcNow();
        var run = bot.StartActivity(Activity(new HarvestSettings { Resources = [TestPlay.Ash], SubAreas = [TestPlay.SubAreaId], RestartAfterFailure = false }));
        var deadline = started + TimeSpan.FromMinutes(5);

        while (!run.IsOver)
        {
            Assert.True(_play.Time.GetUtcNow() < deadline, "The harvest still waits.");
            _play.Time.Advance(TimeSpan.FromSeconds(1));
            await Task.Delay(5, TestContext.Current.CancellationToken);
        }

        Assert.Equal(ActivityOutcome.Failed, await run.Completion);
        Assert.Equal("Still using an element after two minutes, even once put back in order.", Say(Assert.IsType<ActivityException>(run.Failure).Reason!));
        Assert.True(_play.Time.GetUtcNow() - started >= TimeSpan.FromMinutes(2));
        Assert.Empty(connection.Sent);
    }

    private static FightEndEvent Ended(FightOutcome outcome)
    {
        return new FightEndEvent { Results = { new FightResult { Fighter = new FightResultFighter { FighterId = TestPlay.CharacterId }, Outcome = outcome } } };
    }

    [Fact]
    public async Task UnderTheShareOfLifeTheCharacterEatsBeforeItHarvestsAndABagIsOpenedFirst()
    {
        var (connection, bot) = await _play.EnterAsync(433);

        connection.Server(new InventoryContentEvent
        {
            Objects =
            {
                new InventoryObject { Item = new ObjectItem { Uid = 50, ItemId = TestPlay.Bread, Quantity = 3 }, Position = InventoryItem.NotWorn },
                new InventoryObject { Item = new ObjectItem { Uid = 51, ItemId = TestPlay.WheatBag, Quantity = 1 }, Position = InventoryItem.NotWorn },
            },
        });
        connection.Server(new LifeRegenEndEvent { Life = 300, MaxLife = 1_000 });
        await bot.ProcessedAsync();

        var activity = Activity(new HarvestSettings
        {
            Resources = [TestPlay.Ash],
            SubAreas = [TestPlay.SubAreaId],
            OpenBags = true,
            Heal = true,
            HealBelow = 50,
            Food = [TestPlay.Bread],
        });
        var run = bot.StartActivity(activity);

        Assert.Equal(new ObjectUseRequest { Uid = 51 }, await connection.SentAsync(1));
        connection.Server(new ObjectDeletedEvent { Uid = 51 });
        connection.Server(new InventoryWeightEvent { Weight = 100, MaxWeight = 1_000 });

        // The whole stack asked for in one request: the server eats only what the life lacks (D156).
        Assert.Equal(new ObjectUseMultipleRequest { Uid = 50, Quantity = 3 }, await TestWalks.SentAsync(_play, connection, 2));
        connection.Server(new ObjectQuantityEvent { Object = new ObjectQuantity { Uid = 50, Quantity = 2 } });
        connection.Server(new LifeRegenEndEvent { Life = 1_000, MaxLife = 1_000 });
        connection.Server(new InventoryWeightEvent { Weight = 99, MaxWeight = 1_000 });

        // Whole again, the character goes on harvesting.
        await TestWalks.WalkedAsync(_play, connection, 3);

        var report = await ReportedAsync(activity, report => report.Counts.Any(count => Say(count.Text) == "1 food eaten"));

        Assert.Contains("1 bag opened", report.Counts.Select(count => Say(count.Text)));

        run.Stop();
        await run.Completion;
    }

    [Fact]
    public async Task WithNoFoodChosenTheCharacterEatsWhatOnlyHealsTheSmallestHealFirst()
    {
        var (connection, bot) = await _play.EnterAsync(433);

        connection.Server(new InventoryContentEvent
        {
            Objects =
            {
                new InventoryObject { Item = new ObjectItem { Uid = 52, ItemId = TestPlay.ClassPotion, Quantity = 1 }, Position = InventoryItem.NotWorn },
                new InventoryObject { Item = new ObjectItem { Uid = 53, ItemId = TestPlay.Loaf, Quantity = 2 }, Position = InventoryItem.NotWorn },
                new InventoryObject { Item = new ObjectItem { Uid = 50, ItemId = TestPlay.Bread, Quantity = 3 }, Position = InventoryItem.NotWorn },
            },
        });
        connection.Server(new LifeRegenEndEvent { Life = 300, MaxLife = 1_000 });
        await bot.ProcessedAsync();

        var activity = Activity(new HarvestSettings { Resources = [TestPlay.Ash], SubAreas = [TestPlay.SubAreaId], Heal = true, HealBelow = 50 });
        var run = bot.StartActivity(activity);

        // The bread heals less than the loaf; the potion, whose use does more than heal, is never eaten.
        Assert.Equal(new ObjectUseMultipleRequest { Uid = 50, Quantity = 3 }, await TestWalks.SentAsync(_play, connection, 1));
        connection.Server(new ObjectDeletedEvent { Uid = 50 });
        connection.Server(new LifeRegenEndEvent { Life = 336, MaxLife = 1_000 });

        Assert.Equal(new ObjectUseMultipleRequest { Uid = 53, Quantity = 2 }, await TestWalks.SentAsync(_play, connection, 2));
        connection.Server(new ObjectDeletedEvent { Uid = 53 });
        connection.Server(new LifeRegenEndEvent { Life = 416, MaxLife = 1_000 });

        // Nothing left that heals: the life regenerates, the potion left alone.
        var deadline = DateTime.UtcNow + Polling.Deadline;

        while (activity.Report is not { } report || !Say(report.Doing).StartsWith("Waiting for its life to regenerate", StringComparison.Ordinal))
        {
            Assert.True(DateTime.UtcNow < deadline, $"The activity still says {(activity.Report is { } last ? Say(last.Doing) : "nothing")}.");
            _play.Time.Advance(TimeSpan.FromMilliseconds(100));
            await Task.Delay(5, TestContext.Current.CancellationToken);
        }

        Assert.DoesNotContain(connection.Sent, message => message is ObjectUseRequest { Uid: 52 } or ObjectUseMultipleRequest { Uid: 52 });

        run.Stop();
        await run.Completion;
    }
}
