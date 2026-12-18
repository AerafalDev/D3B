using System.Collections.Immutable;
using D3B.Bot.Activities;
using D3B.Bot.Banks;
using D3B.Bot.Characters;
using D3B.Bot.Fighting;
using D3B.Bot.Fights;
using D3B.Bot.Tests.Activities;
using D3B.Bot.Tests.Groups;
using D3B.Bot.Tests.Movement;
using D3B.Bot.Tests.Runtime;
using D3B.Data.Breeds;
using D3B.Data.Monsters;
using D3B.Data.World;
using D3B.Engine.Fights;
using D3B.Engine.Tactics;
using D3B.Protocol.Game;
using Microsoft.Extensions.DependencyInjection;

namespace D3B.Bot.Tests.Fighting;

/// <summary>The fighting activity (D236): which groups it attacks, where it hunts, and the attack from the group's own cell, measured (9g).</summary>
public sealed class FightActivityTests : IAsyncDisposable
{
    private const int Larva = 489;
    private const int Bouftou = 101;
    private const long GroupId = -3;
    private const int GroupCell = 412;

    private readonly TestPlay _play = new();

    public ValueTask DisposeAsync()
    {
        return _play.DisposeAsync();
    }

    private static MapMonsterGroup Group(int? cell, params (int Monster, int Level)[] monsters)
    {
        return new MapMonsterGroup(GroupId, cell, [.. monsters.Select(monster => new MonsterInGroup(monster.Monster, 1, monster.Level))]);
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

    private static InventoryObject Carried(int uid, int itemId, int quantity, int position = InventoryItem.NotWorn)
    {
        return new InventoryObject { Item = new ObjectItem { Uid = uid, ItemId = itemId, Quantity = quantity }, Position = position };
    }

    private static void Drunk(TestConnection connection, int uid, int left)
    {
        // The server's answer to a use (D148), with the grant of the minor elixir's 15 fights (D501).
        connection.Server(new ObjectQuantityEvent { Object = new ObjectQuantity { Uid = uid, Quantity = left } });
        connection.Server(new AlterationAddedEvent { Alteration = new RoleplayAlteration { AlterationId = 50, Remaining = 15 } });
        connection.Server(new InventoryWeightEvent { Weight = 10, MaxWeight = 1_000 });
    }

    private static FightEnd Ended(FightOutcome outcome)
    {
        return new FightEnd(outcome, 0, 0, ImmutableSortedDictionary<int, int>.Empty);
    }

    private FightActivity Activity(FightSettings settings, BankingPreferences? banking = null, IPlaceZones? zones = null)
    {
        return new FightActivity(settings, _play.World, _play.Tables, banking: banking, zones: zones);
    }

    [Fact]
    public void AFightProfileThatStoredItsShareOfPodsKeepsBankingByIt()
    {
        var services = new ServiceCollection();

        FightingModule.Register(services);

        var settings = Assert.Single(services.Select(descriptor => descriptor.ImplementationInstance).OfType<ActivityDefinition>()).Settings;

        Assert.True(Assert.IsType<FightSettings>(settings.Read("""{"FullAt":80}""").Settings).OwnBanking);
        Assert.False(Assert.IsType<FightSettings>(settings.Read("""{"Heal":true}""").Settings).OwnBanking);
    }

    [Fact]
    public void AProfileBanksAtTheGeneralShareOfPodsUnlessItAsksForItsOwn()
    {
        var general = new BankingPreferences { FullAt = 98 };
        var following = Activity(new FightSettings { FullAt = 60 }, general);
        var own = Activity(new FightSettings { OwnBanking = true, FullAt = 60 }, general);
        var state = new CharacterState { Key = TestPlay.Key, Name = "Character", Weight = 80, MaxWeight = 100 };

        Assert.False(following.IsFull(state));
        Assert.Equal(98, following.Watches[0].Threshold);
        Assert.True(own.IsFull(state));
        Assert.Equal(60, own.Watches[0].Threshold);
    }

    [Fact]
    public void AFightProfileThatTakesNoZaapTakesNoneOnAnyOfItsJourneys()
    {
        Assert.True(Activity(new FightSettings()).UsesTeleports);
        Assert.False(Activity(new FightSettings { UseZaaps = false }).UsesTeleports);
        Assert.False(Activity(new FightSettings { OwnBanking = true, UseZaaps = false }).UsesTeleports);
    }

    [Fact]
    public void AFightProfileChoosesTheDropsUnlessItSaysOtherwise()
    {
        // The owner's default (D438), a profile stored before it included.
        Assert.Equal(ChallengeReward.Drop, Activity(new FightSettings()).ChallengeReward);
        Assert.Equal(ChallengeReward.Experience, Activity(new FightSettings { ChallengeReward = ChallengeReward.Experience }).ChallengeReward);
        Assert.Equal(ChallengeReward.Client, Activity(new FightSettings { ChallengeReward = ChallengeReward.Client }).ChallengeReward);
    }

    [Fact]
    public void AFightProfilePlaysForTheEasyChallengesUnlessItSaysOtherwise()
    {
        // The owner's default (D466), a profile stored before it included.
        Assert.Equal(ChallengePlay.Easy, Activity(new FightSettings()).Challenges);
        Assert.Equal(ChallengePlay.None, Activity(new FightSettings { Challenges = ChallengePlay.None }).Challenges);
    }

    [Fact]
    public void AGroupIsAttackedWithinItsSizeNoMonsterLeftOutAndAsTheModeSaysWhateverItsLevels()
    {
        var automatic = new FightSettings { LeastMonsters = 2, MostMonsters = 3, Excluded = [Bouftou] };
        var chosen = new FightSettings { Mode = FightMode.Chosen, Monsters = [Larva] };

        Assert.True(GroupJudge.Allows(automatic, Group(GroupCell, (Larva, 20), (Larva, 30)), _play.Tables.Monsters));
        Assert.True(GroupJudge.Allows(automatic, Group(GroupCell, (Larva, 20), (Larva, 31)), _play.Tables.Monsters));
        Assert.False(GroupJudge.Allows(automatic, Group(GroupCell, (Larva, 20)), _play.Tables.Monsters));
        Assert.False(GroupJudge.Allows(automatic, Group(GroupCell, (Larva, 20), (Bouftou, 10)), _play.Tables.Monsters));
        Assert.False(GroupJudge.Allows(automatic, Group(null, (Larva, 20), (Larva, 20)), _play.Tables.Monsters));
        Assert.True(GroupJudge.Allows(chosen, Group(GroupCell, (Bouftou, 90), (Larva, 90)), _play.Tables.Monsters));
        Assert.False(GroupJudge.Allows(chosen, Group(GroupCell, (Bouftou, 10)), _play.Tables.Monsters));
    }

    [Fact]
    public void AfterALostFightAGroupNoLessRiskyIsTurnedAway()
    {
        // The group lost to was to take the character's life in 4 turns of the 10 it needed: a share of 0.4.
        var lost = GroupJudge.Share(new FightOdds(TurnsToWin: 10, TurnsToLose: 4));

        Assert.Equal(0.4, lost, 3);
        Assert.True(GroupJudge.Winnable(new FightOdds(10, 3)));
        Assert.False(GroupJudge.Winnable(new FightOdds(10, 2)));
        Assert.False(GroupJudge.Winnable(new FightOdds(10, 4), lost));
        Assert.False(GroupJudge.Winnable(new FightOdds(10, 3), lost));
        Assert.True(GroupJudge.Winnable(new FightOdds(10, 5), lost));
        Assert.Equal(double.PositiveInfinity, GroupJudge.Share(new FightOdds(0, 3)));
    }

    [Fact]
    public void TheCharacterIsImaginedFromTheCharacteristicsTheServerGaveItOutOfFights()
    {
        // Breed 3's spells are those the server listed.
        int[] spells = [13_286, 13_290, 99];
        var breeds = new BreedCatalog(
            new Breed[] { new() { Id = 3, FirstSpell = 0, SpellCount = 2 }, new() { Id = 4, FirstSpell = 2, SpellCount = 1 } },
            spells,
            Array.Empty<BreedRole>(),
            Array.Empty<BreedRoleValue>(),
            Array.Empty<BreedStatCost>(),
            Array.Empty<BreedLineage>(),
            Array.Empty<BreedLineageSpell>());
        var state = CharacterState.Chosen(TestPlay.Key, TestPlay.Chosen().Success.Character) with
        {
            Life = 400,
            MaxLife = 500,
            Characteristics = ImmutableSortedDictionary.CreateRange(new Dictionary<int, int> { [1] = 7, [23] = 4, [10] = 120 }),
            Spells = ImmutableSortedDictionary.CreateRange(new Dictionary<int, int> { [0] = 1, [13_286] = 2, [13_290] = 1 }),
        };

        var fighter = GroupJudge.Character(state, breeds);

        Assert.NotNull(fighter);
        Assert.Equal((400, 500, 7, 4, 200, 3), (fighter.Life, fighter.MaxLife, fighter.ActionPoints, fighter.MovementPoints, fighter.Level, fighter.BreedId));
        Assert.Equal(state.Characteristics, fighter.Characteristics);
        Assert.Null(GroupJudge.Character(state with { Characteristics = ImmutableSortedDictionary<int, int>.Empty }, breeds));
    }

    [Fact]
    public void BeforeAnyFightAGroupIsJudgedByTheOddsOnceTheServerGaveTheCharacteristics()
    {
        Assert.True(_play.Maps.TryGet(TestPlay.MapId, out var data));

        var map = FightMap.Of(data);
        var tactics = new FightTactics(_play.Tables);

        // The pack's larva at its first grade holds no life: the odds beat it, where its level in the group is above the character's.
        var group = new MapMonsterGroup(GroupId, GroupCell, [new MonsterInGroup(TestPlay.LarvaId, 1, 250)]);
        var unknown = CharacterState.Chosen(TestPlay.Key, TestPlay.Chosen().Success.Character) with { Life = 400, MaxLife = 500 };
        var known = unknown with { Characteristics = ImmutableSortedDictionary.CreateRange(new Dictionary<int, int> { [1] = 6, [23] = 3 }) };

        Assert.Null(GroupJudge.OddsOf(group, unknown, map, _play.Tables, tactics));
        Assert.False(GroupJudge.Beats(group, unknown, map, _play.Tables, tactics));
        Assert.NotNull(GroupJudge.OddsOf(group, known, map, _play.Tables, tactics));
        Assert.True(GroupJudge.Beats(group, known, map, _play.Tables, tactics));
    }

    [Fact]
    public void AGroupHoldingAMonsterOfAFamilyChosenIsAttackedAsOneHoldingAMonsterChosen()
    {
        // The bouftou is of family 10, the larva of family 20: their races, which super races 1 and 2 group.
        var monsters = new MonsterCatalog(
            new Monster[] { new() { Id = Bouftou, Race = 10, FirstGrade = 0, GradeCount = 1 }, new() { Id = Larva, Race = 20, FirstGrade = 1, GradeCount = 1 } },
            new MonsterGrade[] { new() { Grade = 1, Level = 10 }, new() { Grade = 1, Level = 10 } },
            Array.Empty<MonsterSpell>(),
            Array.Empty<byte>(),
            Array.Empty<MonsterRatio>(),
            new[] { new MonsterRace(10, 1, 0), new MonsterRace(20, 2, 0) },
            new[] { new MonsterRace(1, MonsterRace.NoSuperRace, 0), new MonsterRace(2, MonsterRace.NoSuperRace, 0) });
        var family = new FightSettings { Mode = FightMode.Chosen, Families = [20] };

        Assert.Equal(20, ChosenMonsters.FamilyOf(monsters, Larva));
        Assert.Null(ChosenMonsters.FamilyOf(monsters, 7));
        Assert.True(ChosenMonsters.Any(family));
        Assert.False(ChosenMonsters.Any(new FightSettings { Mode = FightMode.Chosen }));
        Assert.True(GroupJudge.Allows(family, Group(GroupCell, (Bouftou, 10), (Larva, 10)), monsters));
        Assert.False(GroupJudge.Allows(family, Group(GroupCell, (Bouftou, 10)), monsters));
    }

    [Fact]
    public void AMonsterIsWorthWholeAtTheCharactersLevelHalvedEachTwentyLevelsBelowAndNothingAbove()
    {
        MonsterGrade[] grades =
        [
            new() { Grade = 1, Level = 60 },
            new() { Grade = 1, Level = 10 },
            new() { Grade = 2, Level = 14 },
        ];
        var monsters = new MonsterCatalog(
            new Monster[] { new() { Id = Bouftou, FirstGrade = 0, GradeCount = 1 }, new() { Id = Larva, FirstGrade = 1, GradeCount = 2 } },
            grades,
            Array.Empty<MonsterSpell>(),
            Array.Empty<byte>(),
            Array.Empty<MonsterRatio>(),
            Array.Empty<MonsterRace>(),
            Array.Empty<MonsterRace>());

        Assert.Equal(1, HuntingGround.WorthOf(monsters, Larva, 12));
        Assert.Equal(0.5, HuntingGround.WorthOf(monsters, Larva, 34), 6);
        Assert.Equal(0, HuntingGround.WorthOf(monsters, Bouftou, 59));
        Assert.Equal(0, HuntingGround.WorthOf(monsters, 7, 100));
    }

    [Fact]
    public void TheAutomaticPlaceHoldsTenMapsOnAWorldMapElseItIsTheRichestOfTheOthers()
    {
        const int den = 30;
        const int plain = 31;
        const int tofu = 98;
        MonsterGrade[] grades = [new() { Grade = 1, Level = 5 }, new() { Grade = 1, Level = 10 }];
        var monsters = new MonsterCatalog(
            new Monster[] { new() { Id = tofu, FirstGrade = 0, GradeCount = 1 }, new() { Id = Larva, FirstGrade = 1, GradeCount = 1 } },
            grades,
            Array.Empty<MonsterSpell>(),
            Array.Empty<byte>(),
            Array.Empty<MonsterRatio>(),
            Array.Empty<MonsterRace>(),
            Array.Empty<MonsterRace>());

        HuntingGround GroundOf(int plainMaps)
        {
            // The den, one map on no world map, holds both monsters, worth the most; the plain its larvae alone.
            MapPosition[] positions = [new(1, 0, 0, den, -1, 0, 0), .. Enumerable.Range(0, plainMaps).Select(index => new MapPosition(10 + index, (short)index, 0, plain, 1, 0, 0))];
            var graph = new WorldGraph(positions.Select(position => new WorldVertex(position.MapId, 1)).ToArray(), Array.Empty<WorldEdge>(), Array.Empty<WorldTransition>(), Array.Empty<string>());
            var atlas = new WorldAtlas(
                positions,
                new[] { new SubArea(den, 0, 1, 1, SubArea.NoZaap, true, 0, 0, 0, 2), new SubArea(plain, 0, 1, 1, SubArea.NoZaap, true, 0, 0, 2, 1) },
                new[] { new Area(1, 0, 0) },
                Array.Empty<Waypoint>(),
                Array.Empty<int>(),
                new[] { Larva, tofu, Larva });

            return HuntingGround.Of(new FightSettings(), atlas, graph, monsters, 12, subscribed: true);
        }

        Assert.Equal([plain], GroundOf(HuntingGround.LeastMapsShown).SubAreas);
        Assert.Equal([den], GroundOf(HuntingGround.LeastMapsShown - 1).SubAreas);
    }

    [Fact]
    public void TheRankHoldsEveryPlaceWorthHuntingTheOnesWithTenMapsFirstEachByItsWorth()
    {
        const int den = 30;
        const int plain = 31;
        const int meadow = 32;
        const int tofu = 98;
        MonsterGrade[] grades = [new() { Grade = 1, Level = 5 }, new() { Grade = 1, Level = 10 }];
        var monsters = new MonsterCatalog(
            new Monster[] { new() { Id = tofu, FirstGrade = 0, GradeCount = 1 }, new() { Id = Larva, FirstGrade = 1, GradeCount = 1 } },
            grades,
            Array.Empty<MonsterSpell>(),
            Array.Empty<byte>(),
            Array.Empty<MonsterRatio>(),
            Array.Empty<MonsterRace>(),
            Array.Empty<MonsterRace>());
        MapPosition[] positions =
        [
            new(1, 0, 0, den, -1, 0, 0),
            .. Enumerable.Range(0, HuntingGround.LeastMapsShown).Select(index => new MapPosition(10 + index, (short)index, 0, plain, 1, 0, 0)),
            .. Enumerable.Range(0, HuntingGround.LeastMapsShown).Select(index => new MapPosition(30 + index, (short)index, 1, meadow, 1, 0, 0)),
        ];
        var graph = new WorldGraph(positions.Select(position => new WorldVertex(position.MapId, 1)).ToArray(), Array.Empty<WorldEdge>(), Array.Empty<WorldTransition>(), Array.Empty<string>());
        var atlas = new WorldAtlas(
            positions,
            new[]
            {
                new SubArea(den, 0, 1, 1, SubArea.NoZaap, true, 0, 0, 0, 2),
                new SubArea(plain, 0, 1, 1, SubArea.NoZaap, true, 0, 0, 2, 1),
                new SubArea(meadow, 0, 1, 1, SubArea.NoZaap, true, 0, 0, 3, 1),
            },
            new[] { new Area(1, 0, 0) },
            Array.Empty<Waypoint>(),
            Array.Empty<int>(),
            new[] { Larva, tofu, Larva, Larva });

        var ranked = HuntingGround.Rank(new FightSettings(), atlas, graph, monsters, 12, subscribed: true);

        // The plain and the meadow hold one larva each, worth the same: the lower id first; the den's two monsters are worth more but it holds one map.
        Assert.Equal([plain, meadow, den], ranked.Select(candidate => candidate.SubAreaId));
        Assert.Equal(ranked[0].Score, ranked[1].Score);
        Assert.True(ranked[2].Score > ranked[0].Score);
        Assert.Equal([plain], HuntingGround.Of(new FightSettings(), atlas, graph, monsters, 12, subscribed: true).SubAreas);
        Assert.Equal([meadow], HuntingGround.In(new FightSettings(), atlas, graph, [meadow]).SubAreas);
    }

    [Fact]
    public void AMapOfTheGroundReachedOnlyFarRoundIsLeftOutUnlessTheSettingsTakeIt()
    {
        // Maps 1 to 3 hold together; map 5 is two changes from 3, through 4 of another sub-area, and map 9 five, through 4 and 6 to 8.
        const int forest = 10;
        const int other = 20;
        long[] ids = [1, 2, 3, 4, 5, 6, 7, 8, 9];
        int[] subAreaOf = [forest, forest, forest, other, forest, other, other, other, forest];
        (int From, int To)[] links = [(0, 1), (1, 0), (1, 2), (2, 1), (2, 3), (3, 4), (3, 5), (5, 6), (6, 7), (7, 8)];
        var graph = new WorldGraph(
            ids.Select(id => new WorldVertex(id, 1)).ToArray(),
            links.Select((link, index) => new WorldEdge(link.From, link.To, index, 1)).ToArray(),
            links.Select(link => new WorldTransition(WorldTransitionType.Scroll, 0, 0, WorldTransition.None, ids[link.To], WorldTransition.None, WorldTransition.None)).ToArray(),
            Array.Empty<string>());
        var atlas = new WorldAtlas(
            ids.Select((id, index) => new MapPosition(id, (short)index, 0, subAreaOf[index], 1, 0, 0)).ToArray(),
            new[] { new SubArea(forest, 0, 1, 1, SubArea.NoZaap, true, 0, 0, 0, 1), new SubArea(other, 0, 1, 1, SubArea.NoZaap, true, 0, 0, 1, 0) },
            new[] { new Area(1, 0, 0) },
            Array.Empty<Waypoint>(),
            Array.Empty<int>(),
            new[] { Larva });
        var settings = new FightSettings { Place = FightPlace.Chosen, SubAreas = [forest] };
        var ground = HuntingGround.Of(settings, atlas, graph, _play.Tables.Monsters, 50, subscribed: true);

        Assert.Equal([9L], ground.Isolated);
        Assert.Equal([1L, 2L, 3L, 5L], ground.Maps.Keys.Order());

        settings.IsolatedMaps = true;
        ground = HuntingGround.Of(settings, atlas, graph, _play.Tables.Monsters, 50, subscribed: true);

        // Taken, it is hunted on, the activity travelling to it last (D149).
        Assert.Equal([9L], ground.Isolated);
        Assert.Equal([1L, 2L, 3L, 5L, 9L], ground.Maps.Keys.Order());
    }

    [Fact]
    public void AZoneNamedIsHuntedOnWhateverItsMapsAreInteriorsOfItsSubAreasIncluded()
    {
        // Map 1 and 2 are on a world map, 3 is an interior of the same sub-area, 4 lies in another sub-area, and 5 is out of the zone.
        const int forest = 10;
        const int other = 20;
        long[] ids = [1, 2, 3, 4, 5];
        int[] subAreaOf = [forest, forest, forest, other, forest];
        sbyte[] worldMapOf = [1, 1, -1, 1, 1];
        (int From, int To)[] links = [(0, 1), (0, 2), (1, 0), (2, 0), (2, 3), (3, 2), (3, 4), (4, 3)];
        var graph = new WorldGraph(
            ids.Select(id => new WorldVertex(id, 1)).ToArray(),
            links.Select((link, index) => new WorldEdge(link.From, link.To, index, 1)).ToArray(),
            links.Select(link => new WorldTransition(WorldTransitionType.Scroll, 0, 0, WorldTransition.None, ids[link.To], WorldTransition.None, WorldTransition.None)).ToArray(),
            Array.Empty<string>());
        var atlas = new WorldAtlas(
            ids.Select((id, index) => new MapPosition(id, (short)index, 0, subAreaOf[index], worldMapOf[index], 0, 0)).ToArray(),
            new[] { new SubArea(forest, 0, 1, 1, SubArea.NoZaap, true, 0, 0, 0, 1), new SubArea(other, 0, 1, 1, SubArea.NoZaap, true, 0, 0, 1, 0) },
            new[] { new Area(1, 0, 0) },
            Array.Empty<Waypoint>(),
            Array.Empty<int>(),
            new[] { Larva });
        var settings = new FightSettings { Place = FightPlace.Zone, Area = 9, SubAreas = [99] };
        var ground = HuntingGround.Of(settings, atlas, graph, _play.Tables.Monsters, 50, subscribed: true, within: new HashSet<long> { 1, 3, 4, 777 });

        Assert.Equal([forest, other], ground.SubAreas);
        Assert.Equal([1L, 3L, 4L], ground.Maps.Keys.Order());
        Assert.Equal([forest, forest, other], ground.Maps.OrderBy(pair => pair.Key).Select(pair => pair.Value));
    }

    [Fact]
    public void AZoneNamedKeepsTheMapsReachedOnlyFarRoundForTheOwnerPaintedThem()
    {
        // The isolated test's world: map 9 is five changes from the main part of its sub-area.
        const int forest = 10;
        const int other = 20;
        long[] ids = [1, 2, 3, 4, 5, 6, 7, 8, 9];
        int[] subAreaOf = [forest, forest, forest, other, forest, other, other, other, forest];
        (int From, int To)[] links = [(0, 1), (1, 0), (1, 2), (2, 1), (2, 3), (3, 4), (3, 5), (5, 6), (6, 7), (7, 8)];
        var graph = new WorldGraph(
            ids.Select(id => new WorldVertex(id, 1)).ToArray(),
            links.Select((link, index) => new WorldEdge(link.From, link.To, index, 1)).ToArray(),
            links.Select(link => new WorldTransition(WorldTransitionType.Scroll, 0, 0, WorldTransition.None, ids[link.To], WorldTransition.None, WorldTransition.None)).ToArray(),
            Array.Empty<string>());
        var atlas = new WorldAtlas(
            ids.Select((id, index) => new MapPosition(id, (short)index, 0, subAreaOf[index], 1, 0, 0)).ToArray(),
            new[] { new SubArea(forest, 0, 1, 1, SubArea.NoZaap, true, 0, 0, 0, 1), new SubArea(other, 0, 1, 1, SubArea.NoZaap, true, 0, 0, 1, 0) },
            new[] { new Area(1, 0, 0) },
            Array.Empty<Waypoint>(),
            Array.Empty<int>(),
            new[] { Larva });
        var ground = HuntingGround.Of(new FightSettings { Place = FightPlace.Zone }, atlas, graph, _play.Tables.Monsters, 50, subscribed: true, within: new HashSet<long> { 1, 2, 3, 5, 9 });

        Assert.Equal([1L, 2L, 3L, 5L, 9L], ground.Maps.Keys.Order());
        Assert.Empty(ground.Isolated);
    }

    [Fact]
    public void ASubAreaHoldingMapsOnAWorldMapLeavesItsInteriorsOutAndADungeonKeepsItsOwn()
    {
        // The fields have two maps on a world map and a building on none; the dungeon's maps are all on none.
        const int fields = 10;
        const int dungeon = 20;
        MapPosition[] positions =
        [
            new(1, 0, 0, fields, 1, 0, 0),
            new(2, 1, 0, fields, 1, 0, 0),
            new(3, 2, 0, fields, -1, 0, 0),
            new(4, 3, 0, dungeon, -1, 0, 0),
            new(5, 4, 0, dungeon, -1, 0, 0),
        ];
        var graph = new WorldGraph(positions.Select(position => new WorldVertex(position.MapId, 1)).ToArray(), Array.Empty<WorldEdge>(), Array.Empty<WorldTransition>(), Array.Empty<string>());
        var atlas = new WorldAtlas(
            positions,
            new[] { new SubArea(fields, 0, 1, 1, SubArea.NoZaap, true, 0, 0, 0, 1), new SubArea(dungeon, 0, 1, 1, SubArea.NoZaap, true, 0, 0, 1, 1) },
            new[] { new Area(1, 0, 0) },
            Array.Empty<Waypoint>(),
            Array.Empty<int>(),
            new[] { Larva, Larva });
        var settings = new FightSettings { Place = FightPlace.Chosen, SubAreas = [fields, dungeon], IsolatedMaps = true };
        var ground = HuntingGround.Of(settings, atlas, graph, _play.Tables.Monsters, 50, subscribed: true);

        Assert.Equal([1L, 2L, 4L, 5L], ground.Maps.Keys.Order());
    }

    [Fact]
    public void AGroundChosenIsTheMapsOfItsSubAreasTheWorldReaches()
    {
        var ground = HuntingGround.Of(new FightSettings { Place = FightPlace.Chosen, SubAreas = [TestPlay.SubAreaId] }, _play.World.Atlas, _play.World.Graph, _play.Tables.Monsters, 50, subscribed: true);

        Assert.Equal([TestPlay.SubAreaId], ground.SubAreas);
        Assert.Contains(TestPlay.MapId, ground.Maps.Keys);
        Assert.All(ground.Maps.Values, subArea => Assert.Equal(TestPlay.SubAreaId, subArea));
    }

    [Fact]
    public async Task TheCharacterWalksOntoTheGroupsCellThenAttacksIt()
    {
        var (connection, bot) = await _play.EnterAsync(433);

        connection.Server(new MapActorShownEvent { Actors = { GroupActor(GroupId, GroupCell, (Larva, 20)) } });
        await bot.ProcessedAsync();

        var activity = Activity(new FightSettings
        {
            Mode = FightMode.Chosen,
            Monsters = [Larva],
            Place = FightPlace.Chosen,
            SubAreas = [TestPlay.SubAreaId],
            Heal = false,
        });
        var run = bot.StartActivity(activity);

        Assert.Equal(GroupCell, await TestWalks.WalkedAsync(_play, connection, 1));
        Assert.Equal(new AttackMonsterRequest { MonsterGroupId = GroupId }, await connection.SentAsync(2));
        Assert.Equal(GroupCell, bot.State.Cell);

        run.Stop();

        Assert.Equal(ActivityOutcome.Stopped, await run.Completion);
    }

    [Fact]
    public async Task AGroupOnAMapOfTheZoneTheProfileNamesIsAttacked()
    {
        var (connection, bot) = await _play.EnterAsync(GroupCell);

        connection.Server(new MapActorShownEvent { Actors = { GroupActor(GroupId, GroupCell, (Larva, 20)) } });
        await bot.ProcessedAsync();

        var zones = new TestPlaceZones().Add("woods", TestPlay.MapId);
        var run = bot.StartActivity(Activity(new FightSettings { Place = FightPlace.Zone, Zone = "woods", SubAreas = [999], Heal = false }, zones: zones));

        Assert.Equal(new AttackMonsterRequest { MonsterGroupId = GroupId }, await connection.SentAsync(1));

        run.Stop();

        Assert.Equal(ActivityOutcome.Stopped, await run.Completion);
    }

    [Theory]
    [InlineData("gone", "The zone this profile names is not in the project.")]
    [InlineData("empty", "The zone holds no map to hunt on.")]
    public async Task AZoneThatIsGoneOrHoldsNoMapFailsTheActivitySayingSo(string zone, string said)
    {
        var (_, bot) = await _play.EnterAsync(GroupCell);
        var run = bot.StartActivity(Activity(new FightSettings { Place = FightPlace.Zone, Zone = zone, Heal = false }, zones: new TestPlaceZones().Add("empty")));

        // No restart would bring the zone back: the run ends at once, its profile's restart on (D519).
        Assert.Equal(ActivityOutcome.Failed, await run.Completion);
        Assert.Equal(0, run.Restarts);

        var reason = Assert.IsType<ActivityException>(run.Failure).Reason!;

        Assert.Equal(said, string.Format(System.Globalization.CultureInfo.GetCultureInfo("en"), reason.Format.In(System.Globalization.CultureInfo.GetCultureInfo("en"))));
    }

    [Fact]
    public async Task ADialogTheServerNeverLetsGoFailsTheHuntSayingWhyOnceTheCharacterWasPutBackInOrder()
    {
        var (connection, bot) = await _play.EnterAsync(GroupCell);

        connection.Server(new NpcDialogCreationEvent { MapId = TestPlay.MapId, NpcActorId = TestPlay.WayActorId });
        await bot.ProcessedAsync();

        // The activity's own failure, which its run would restart otherwise (D519).
        var started = _play.Time.GetUtcNow();
        var run = bot.StartActivity(Activity(new FightSettings { Place = FightPlace.Chosen, SubAreas = [TestPlay.SubAreaId], Heal = false, RestartAfterFailure = false }));

        // Left before the run's first step (D573), then the owner's choice (D484): busy a minute, the character is put back in
        // order; still busy a minute later, the hunt fails.
        Assert.Equal(new DialogLeaveRequest(), await TestWalks.SentAsync(_play, connection, 1));
        Assert.True(_play.Time.GetUtcNow() - started < BusyWait.Delay);
        Assert.Equal(new DialogLeaveRequest(), await TestWalks.SentAsync(_play, connection, 2));
        Assert.True(_play.Time.GetUtcNow() - started >= TimeSpan.FromMinutes(1));

        while (!run.IsOver)
        {
            Assert.True(_play.Time.GetUtcNow() - started < TimeSpan.FromMinutes(5), "The hunt still waits.");
            _play.Time.Advance(TimeSpan.FromSeconds(1));
            await Task.Delay(5, TestContext.Current.CancellationToken);
        }

        Assert.Equal(ActivityOutcome.Failed, await run.Completion);

        var reason = Assert.IsType<ActivityException>(run.Failure).Reason!;

        Assert.Equal("Still in a dialog or an exchange after two minutes, even once put back in order.", reason.Format.In(System.Globalization.CultureInfo.GetCultureInfo("en")));
        Assert.True(_play.Time.GetUtcNow() - started >= TimeSpan.FromMinutes(2));
        Assert.Equal(2, connection.Sent.Count);
    }

    [Fact]
    public async Task AGroupTheServerAnswersNothingForIsLeftAndTheTourGoesOn()
    {
        var (connection, bot) = await _play.EnterAsync(GroupCell);

        connection.Server(new MapActorShownEvent { Actors = { GroupActor(GroupId, GroupCell, (Larva, 20)) } });
        await bot.ProcessedAsync();

        var activity = Activity(new FightSettings { Place = FightPlace.Chosen, SubAreas = [TestPlay.SubAreaId], Heal = false });
        var run = bot.StartActivity(activity);

        // Standing on the group's cell already, as measured after a fight: the attack is sent without a walk.
        Assert.Equal(new AttackMonsterRequest { MonsterGroupId = GroupId }, await connection.SentAsync(1));

        // No answer: the group is left for the visit, and the map gone through.
        Assert.IsType<MapMovementRequest>(await TestWalks.SentAsync(_play, connection, 2));

        run.Stop();

        Assert.Equal(ActivityOutcome.Stopped, await run.Completion);
    }

    [Fact]
    public async Task AMasterWaitsForItsFollowerBeforeItWalksToAGroupNotOnItsCell()
    {
        // The owner's choice (D447): its walks no longer held, a master waits for its group before the walk to the group of
        // monsters, which would leave its cell while the master waited on it (9g).
        var (connection, bot) = await _play.EnterAsync(433);
        var (followerConnection, follower) = await TestGroup.FollowerAsync(_play, 301, TestPlay.NorthMapId);

        connection.Server(TestGroup.Party(TestGroup.PartyId, TestGroup.MasterId, TestGroup.MasterId));
        connection.Server(new PartyNewMemberEvent { PartyId = TestGroup.PartyId, Member = new Character { Id = TestGroup.FollowerId } });
        followerConnection.Server(TestGroup.Party(TestGroup.PartyId, TestGroup.MasterId, TestGroup.MasterId, TestGroup.FollowerId));
        connection.Server(new MapActorShownEvent { Actors = { GroupActor(GroupId, GroupCell, (Larva, 20)) } });
        await bot.ProcessedAsync();

        using var membership = _play.Bots.Groups.Follow(follower, TestGroup.Master, out _);
        var run = bot.StartActivity(Activity(new FightSettings { Place = FightPlace.Chosen, SubAreas = [TestPlay.SubAreaId], Heal = false }));

        await TestGroup.UntilAsync(_play, () => bot.WaitingFor.Count > 0, "the master waiting");
        await TestGroup.SettleAsync(bot, follower);

        Assert.Empty(connection.Sent);

        TestGroup.Arrive(followerConnection, TestGroup.FollowerId, TestPlay.MapId, 301);

        Assert.Equal(GroupCell, await TestWalks.WalkedAsync(_play, connection, 1));
        run.Stop();
    }

    [Fact]
    public async Task WithNothingToEatTheCharacterRegeneratesBackToTheShareAloneBeforeItAttacks()
    {
        var (connection, bot) = await _play.EnterAsync(433);

        // Two points a second, as measured (D153): back to 95 % in 40 s, whole in 65 s.
        connection.Server(new LifeRegenEndEvent { Life = 870, MaxLife = 1_000 });
        connection.Server(new LifeRegenStartEvent { Interval = 5 });
        connection.Server(new MapActorShownEvent { Actors = { GroupActor(GroupId, GroupCell, (Larva, 20)) } });
        await bot.ProcessedAsync();

        var started = _play.Time.GetUtcNow();
        var activity = Activity(new FightSettings { Place = FightPlace.Chosen, SubAreas = [TestPlay.SubAreaId], HealBelow = 95 });
        var run = bot.StartActivity(activity);

        Assert.Equal(GroupCell, await TestWalks.WalkedAsync(_play, connection, 1));

        var waited = _play.Time.GetUtcNow() - started;

        Assert.InRange(waited, TimeSpan.FromSeconds(40), TimeSpan.FromSeconds(55));

        run.Stop();

        Assert.Equal(ActivityOutcome.Stopped, await run.Completion);
    }

    [Fact]
    public async Task WithNoFoodChosenTheCharacterEatsWhatOnlyHealsBeforeItAttacks()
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
        connection.Server(new MapActorShownEvent { Actors = { GroupActor(GroupId, GroupCell, (Larva, 20)) } });
        await bot.ProcessedAsync();

        var activity = Activity(new FightSettings { Place = FightPlace.Chosen, SubAreas = [TestPlay.SubAreaId], HealBelow = 70 });
        var run = bot.StartActivity(activity);

        // The bread heals less than the loaf; the potion, whose use does more than heal, is never eaten.
        Assert.Equal(new ObjectUseMultipleRequest { Uid = 50, Quantity = 3 }, await TestWalks.SentAsync(_play, connection, 1));
        connection.Server(new ObjectQuantityEvent { Object = new ObjectQuantity { Uid = 50, Quantity = 1 } });
        connection.Server(new LifeRegenEndEvent { Life = 1_000, MaxLife = 1_000 });

        // Whole again, the character walks onto the group.
        Assert.Equal(GroupCell, await TestWalks.WalkedAsync(_play, connection, 2));
        Assert.DoesNotContain(connection.Sent, message => message is ObjectUseRequest { Uid: 52 } or ObjectUseMultipleRequest { Uid: 52 });

        run.Stop();

        Assert.Equal(ActivityOutcome.Stopped, await run.Completion);
    }

    [Theory]
    [InlineData(true, true, 1665, "50", true)]
    [InlineData(true, true, 1665, "51", false)]
    [InlineData(true, true, 1664, "50", false)]
    [InlineData(true, false, 1665, "50", false)]
    [InlineData(false, true, 1665, "50", false)]
    public async Task OnlyTheMinorElixirsLossWhileFarmingRenewsItBeforeAttacking(bool enabled, bool carried, int textId, string alteration, bool drinks)
    {
        var (connection, bot) = await _play.EnterAsync(433);
        var activity = Activity(new FightSettings
        {
            FarmAnomalyFragments = enabled,
            Place = FightPlace.Chosen,
            SubAreas = [TestPlay.SubAreaId],
            Heal = false,
        });

        connection.Server(new AlterationsSnapshotEvent { Alterations = { new RoleplayAlteration { AlterationId = 50, Remaining = 1 } } });
        if (carried)
        {
            connection.Server(new InventoryContentEvent
            {
                Objects = { new InventoryObject { Item = new ObjectItem { Uid = 52, ItemId = 20_962, Quantity = 3 }, Position = InventoryItem.NotWorn } },
            });
        }

        connection.Server(new MapActorShownEvent { Actors = { GroupActor(GroupId, GroupCell, (Larva, 20)) } });
        await bot.ProcessedAsync();
        var run = bot.StartActivity(activity);

        Assert.IsType<MapMovementRequest>(await TestWalks.SentAsync(_play, connection, 1));
        connection.Server(new TextInformationEvent { TextId = textId, Parameters = { alteration } });
        await bot.ProcessedAsync();
        Assert.Equal(GroupCell, await TestWalks.WalkedAsync(_play, connection, 1));

        if (drinks)
        {
            Assert.Equal(new ObjectUseRequest { Uid = 52 }, await TestWalks.SentAsync(_play, connection, 2));
            Drunk(connection, 52, 2);
        }

        Assert.IsType<AttackMonsterRequest>(await TestWalks.SentAsync(_play, connection, drinks ? 3 : 2));
        Assert.Equal(drinks ? 1 : 0, connection.Sent.Count(message => message is ObjectUseRequest));
        run.Stop();
        Assert.Equal(ActivityOutcome.Stopped, await run.Completion);
    }

    [Theory]
    [InlineData(50, 0, true, true)]
    [InlineData(50, 1, true, false)]
    [InlineData(51, 15, true, true)]
    [InlineData(51, 15, false, false)]
    public async Task FragmentFarmingChecksTheElixirBeforeItsFirstFight(int alteration, int remaining, bool enabled, bool drinks)
    {
        var (connection, bot) = await _play.EnterAsync(433);
        connection.Server(new InventoryContentEvent
        {
            Objects = { new InventoryObject { Item = new ObjectItem { Uid = 52, ItemId = 20_962, Quantity = 2 }, Position = InventoryItem.NotWorn } },
        });
        connection.Server(new MapActorShownEvent { Actors = { GroupActor(GroupId, GroupCell, (Larva, 20)) } });
        await bot.ProcessedAsync();
        var run = bot.StartActivity(Activity(new FightSettings
        {
            FarmAnomalyFragments = enabled,
            Place = FightPlace.Chosen,
            SubAreas = [TestPlay.SubAreaId],
            Heal = false,
        }));
        connection.Server(new AlterationsSnapshotEvent { Alterations = { new RoleplayAlteration { AlterationId = alteration, Remaining = remaining } } });
        if (drinks)
        {
            Assert.Equal(new ObjectUseRequest { Uid = 52 }, await TestWalks.SentAsync(_play, connection, 1));
            Drunk(connection, 52, 1);
        }

        Assert.Equal(GroupCell, await TestWalks.WalkedAsync(_play, connection, drinks ? 2 : 1));
        Assert.IsType<AttackMonsterRequest>(await TestWalks.SentAsync(_play, connection, drinks ? 3 : 2));
        Assert.Equal(drinks ? 1 : 0, connection.Sent.Count(message => message is ObjectUseRequest));
        run.Stop();
        Assert.Equal(ActivityOutcome.Stopped, await run.Completion);
    }

    [Fact]
    public async Task AnElixirTheServerDoesNotGrantIsTriedAgainBeforeTheAttack()
    {
        // Reviewed (D501): the use answered but no alteration granted, the effect still reads missing, so the hunt tries
        // once more before it attacks rather than going on without the elixir for the rest of the run.
        var (connection, bot) = await _play.EnterAsync(433);
        connection.Server(new InventoryContentEvent
        {
            Objects = { new InventoryObject { Item = new ObjectItem { Uid = 52, ItemId = 20_962, Quantity = 4 }, Position = InventoryItem.NotWorn } },
        });
        connection.Server(new AlterationsSnapshotEvent { Alterations = { new RoleplayAlteration { AlterationId = 50, Remaining = 0 } } });
        connection.Server(new MapActorShownEvent { Actors = { GroupActor(GroupId, GroupCell, (Larva, 20)) } });
        await bot.ProcessedAsync();
        var run = bot.StartActivity(Activity(new FightSettings
        {
            FarmAnomalyFragments = true,
            Place = FightPlace.Chosen,
            SubAreas = [TestPlay.SubAreaId],
            Heal = false,
        }));

        Assert.Equal(new ObjectUseRequest { Uid = 52 }, await TestWalks.SentAsync(_play, connection, 1));
        connection.Server(new ObjectQuantityEvent { Object = new ObjectQuantity { Uid = 52, Quantity = 3 } });
        connection.Server(new InventoryWeightEvent { Weight = 10, MaxWeight = 1_000 });

        Assert.Equal(GroupCell, await TestWalks.WalkedAsync(_play, connection, 2));
        Assert.Equal(new ObjectUseRequest { Uid = 52 }, await TestWalks.SentAsync(_play, connection, 3));
        Drunk(connection, 52, 2);

        Assert.IsType<AttackMonsterRequest>(await TestWalks.SentAsync(_play, connection, 4));
        run.Stop();
        Assert.Equal(ActivityOutcome.Stopped, await run.Completion);
    }

    [Fact]
    public void TheActivityFightsItsOwnFightsAndCountsWonAndLost()
    {
        var activity = Activity(new FightSettings());

        Assert.True(activity.FightsItsFights);
        Assert.Equal(InterruptionResponse.Resume, activity.OnFightOver(Ended(FightOutcome.Won), InterruptionResponse.Resume));
        Assert.Equal(InterruptionResponse.Resume, activity.OnFightOver(Ended(FightOutcome.Lost), InterruptionResponse.Resume));
        Assert.Equal(InterruptionResponse.Resume, activity.OnFightOver(Ended(FightOutcome.Lost), InterruptionResponse.Resume));

        // Three lost in a row stop it (D198); harvesting goes on (D481).
        Assert.Equal(InterruptionResponse.Stop, activity.OnFightOver(Ended(FightOutcome.Lost), InterruptionResponse.Resume));
        // Counted: one fight won, three lost.
        Assert.Equal(["1 fight won", "3 fights lost"], activity.Report!.Counts.Select(count => string.Format(System.Globalization.CultureInfo.InvariantCulture, (count.Text.Many is { } many && count.Text.Count != 1 ? many : count.Text.Format).In(System.Globalization.CultureInfo.InvariantCulture), [.. count.Text.Values.Select(value => value.Text ?? value.Id.ToString(System.Globalization.CultureInfo.InvariantCulture))])));
    }

    [Fact]
    public async Task AnUnloadingThatNeverReachesABankIsTriedUpTheLadderThenRestartsTheHunt()
    {
        // As the harvest's (D518, D519): full in an inside whose only way out the server never walks, the banking is tried again
        // rung after rung, then the run begins the hunt anew rather than leave the character idle.
        var (connection, bot) = await _play.EnterAsync(300, TestPlay.OtherInsideMapId);

        connection.Server(new InventoryWeightEvent { Weight = 990, MaxWeight = 1_000 });
        await bot.ProcessedAsync();

        var run = bot.StartActivity(Activity(new FightSettings { Place = FightPlace.Chosen, SubAreas = [TestPlay.SubAreaId], Heal = false }));

        await _play.AdvanceUntilAsync(() => run.LastRestart is not null, TimeSpan.FromMilliseconds(500));

        Assert.True(connection.Sent.Count > RecoveryLadder.Height);
        Assert.Contains(_play.Log.GetSnapshot(), record => record.Message.Contains("the bank failed; before the next try, rung 5 of 5", StringComparison.Ordinal));
        Assert.False(run.IsOver);

        run.Stop();

        Assert.Equal(ActivityOutcome.Stopped, await run.Completion);
    }

    [Fact]
    public async Task BeforeAttackingAGroupWithAWildMountTheCharacterWearsTheBestNetItCarries()
    {
        // D565: the owner's ask, every net weighed; a species' multiplying net needs Éleveur above 99, which the character lacks.
        var (connection, bot) = await _play.EnterAsync(433);
        connection.Server(new InventoryContentEvent { Objects = { Carried(60, 32_521, 3), Carried(61, 32_527, 1), Carried(62, 9_686, 1) } });
        connection.Server(new MapActorShownEvent { Actors = { GroupActor(GroupId, GroupCell, (TestPlay.MuldoId, 62)) } });
        await bot.ProcessedAsync();
        var run = bot.StartActivity(Activity(new FightSettings { CaptureMounts = true, CaptureSouls = true, Place = FightPlace.Chosen, SubAreas = [TestPlay.SubAreaId], Heal = false }));

        Assert.Equal(new ObjectSetPositionRequest { Quantity = 3, Uid = 60, Position = InventoryItem.FightConsumable }, await TestWalks.SentAsync(_play, connection, 1));
        connection.Server(new ObjectMovementEvent { Uid = 60, Position = InventoryItem.FightConsumable });

        Assert.Equal(GroupCell, await TestWalks.WalkedAsync(_play, connection, 2));
        Assert.IsType<AttackMonsterRequest>(await TestWalks.SentAsync(_play, connection, 3));
        run.Stop();
        Assert.Equal(ActivityOutcome.Stopped, await run.Completion);
    }

    [Fact]
    public async Task BeforeAttackingAGroupWithAnArchmonsterTheCharacterWearsTheSmallestStoneThatCapturesItsHighestLevel()
    {
        // D565: the owner's choice, the smallest stone that suffices; a capture net worn goes back to the bag as the stone comes.
        var (connection, bot) = await _play.EnterAsync(433);
        connection.Server(new InventoryContentEvent
        {
            Objects = { Carried(60, 32_521, 3, InventoryItem.FightConsumable), Carried(61, 9_686, 4), Carried(62, 9_688, 2), Carried(63, 9_690, 1) },
        });
        connection.Server(new MapActorShownEvent { Actors = { GroupActor(GroupId, GroupCell, (Larva, 140), (TestPlay.ArchmonsterId, 120)) } });
        await bot.ProcessedAsync();
        var run = bot.StartActivity(Activity(new FightSettings { CaptureMounts = true, CaptureSouls = true, Place = FightPlace.Chosen, SubAreas = [TestPlay.SubAreaId], Heal = false }));

        Assert.Equal(new ObjectSetPositionRequest { Quantity = 2, Uid = 62, Position = InventoryItem.FightConsumable }, await TestWalks.SentAsync(_play, connection, 1));
        connection.Server(new ObjectMovementEvent { Uid = 60, Position = InventoryItem.NotWorn });
        connection.Server(new ObjectMovementEvent { Uid = 62, Position = InventoryItem.FightConsumable });

        Assert.Equal(GroupCell, await TestWalks.WalkedAsync(_play, connection, 2));
        Assert.IsType<AttackMonsterRequest>(await TestWalks.SentAsync(_play, connection, 3));
        run.Stop();
        Assert.Equal(ActivityOutcome.Stopped, await run.Completion);
    }

    [Theory]
    [InlineData(true, -4L, 118)]
    [InlineData(false, GroupId, GroupCell)]
    public async Task AProfileCapturingSoulsAttacksTheGroupHoldingAnArchmonsterBeforeANearerOne(bool capture, long attacked, int walked)
    {
        // D622: the owner's ask, the archmonster before every other group of the map; without the option, the nearest.
        var (connection, bot) = await _play.EnterAsync(433);
        connection.Server(new MapActorShownEvent { Actors = { GroupActor(GroupId, GroupCell, (Larva, 20)), GroupActor(-4, 118, (Larva, 20), (TestPlay.ArchmonsterId, 20)) } });
        await bot.ProcessedAsync();
        var run = bot.StartActivity(Activity(new FightSettings { CaptureSouls = capture, Place = FightPlace.Chosen, SubAreas = [TestPlay.SubAreaId], Heal = false }));

        Assert.Equal(walked, await TestWalks.WalkedAsync(_play, connection, 1));
        Assert.Equal(new AttackMonsterRequest { MonsterGroupId = attacked }, await TestWalks.SentAsync(_play, connection, 2));
        run.Stop();
        Assert.Equal(ActivityOutcome.Stopped, await run.Completion);
    }

    [Fact]
    public async Task AGroupWithAWildMountAndAnArchmonsterGetsTheStoneWhenNoNetFits()
    {
        // Reviewed (D565): a mount's net comes first, and the stone when none fits, rather than nothing.
        var (connection, bot) = await _play.EnterAsync(433);
        connection.Server(new InventoryContentEvent { Objects = { Carried(60, 32_524, 3), Carried(61, 9_690, 1) } });
        connection.Server(new MapActorShownEvent { Actors = { GroupActor(GroupId, GroupCell, (TestPlay.MuldoId, 62), (TestPlay.ArchmonsterId, 60)) } });
        await bot.ProcessedAsync();
        var run = bot.StartActivity(Activity(new FightSettings { CaptureMounts = true, CaptureSouls = true, Place = FightPlace.Chosen, SubAreas = [TestPlay.SubAreaId], Heal = false }));

        Assert.Equal(new ObjectSetPositionRequest { Quantity = 1, Uid = 61, Position = InventoryItem.FightConsumable }, await TestWalks.SentAsync(_play, connection, 1));
        connection.Server(new ObjectMovementEvent { Uid = 61, Position = InventoryItem.FightConsumable });

        Assert.Equal(GroupCell, await TestWalks.WalkedAsync(_play, connection, 2));
        Assert.Contains(_play.Log.GetSnapshot(), record => record.Message.Contains("carries no capture net that fits", StringComparison.Ordinal));
        run.Stop();
        Assert.Equal(ActivityOutcome.Stopped, await run.Completion);
    }

    [Theory]
    [InlineData(true, false, "carries no capture net that fits")]
    [InlineData(false, true, "carries no soul stone that captures level 140")]
    public async Task WithNothingThatFitsTheHuntAttacksWithoutCapturingAndSaysSo(bool mount, bool soul, string said)
    {
        var (connection, bot) = await _play.EnterAsync(433);
        connection.Server(new InventoryContentEvent { Objects = { Carried(60, 32_524, 3), Carried(61, 9_687, 1) } });
        connection.Server(new MapActorShownEvent
        {
            Actors = { mount ? GroupActor(GroupId, GroupCell, (TestPlay.MuldoId, 62)) : GroupActor(GroupId, GroupCell, (Larva, 140), (TestPlay.ArchmonsterId, 120)) },
        });
        await bot.ProcessedAsync();
        var run = bot.StartActivity(Activity(new FightSettings { CaptureMounts = mount, CaptureSouls = soul, Place = FightPlace.Chosen, SubAreas = [TestPlay.SubAreaId], Heal = false }));

        Assert.Equal(GroupCell, await TestWalks.WalkedAsync(_play, connection, 1));
        Assert.IsType<AttackMonsterRequest>(await TestWalks.SentAsync(_play, connection, 2));
        Assert.DoesNotContain(connection.Sent, message => message is ObjectSetPositionRequest);
        Assert.Contains(_play.Log.GetSnapshot(), record => record.Message.Contains(said, StringComparison.Ordinal));
        run.Stop();
        Assert.Equal(ActivityOutcome.Stopped, await run.Completion);
    }

    [Theory]
    [InlineData(false, false)]
    [InlineData(true, true)]
    public async Task NothingIsWornWithoutTheOptionOrWhenTheBestIsWornAlready(bool options, bool worn)
    {
        var (connection, bot) = await _play.EnterAsync(433);
        connection.Server(new InventoryContentEvent { Objects = { Carried(60, 32_521, 3, worn ? InventoryItem.FightConsumable : InventoryItem.NotWorn) } });
        connection.Server(new MapActorShownEvent { Actors = { GroupActor(GroupId, GroupCell, (TestPlay.MuldoId, 62)) } });
        await bot.ProcessedAsync();
        var run = bot.StartActivity(Activity(new FightSettings { CaptureMounts = options, CaptureSouls = options, Place = FightPlace.Chosen, SubAreas = [TestPlay.SubAreaId], Heal = false }));

        Assert.Equal(GroupCell, await TestWalks.WalkedAsync(_play, connection, 1));
        Assert.IsType<AttackMonsterRequest>(await TestWalks.SentAsync(_play, connection, 2));
        Assert.DoesNotContain(connection.Sent, message => message is ObjectSetPositionRequest);
        run.Stop();
        Assert.Equal(ActivityOutcome.Stopped, await run.Completion);
    }

    [Fact]
    public void AProfileCapturingSoulsSaysSo()
    {
        Assert.True(Activity(new FightSettings { CaptureSouls = true }).CapturesSouls);
        Assert.False(Activity(new FightSettings()).CapturesSouls);
    }

    [Fact]
    public void AProfileCapturingMountsNamesTheFamiliesTicked()
    {
        // D533: the Dragodindes, Muldos and Volkornes are races 21, 155 and 183 of the client 3.7.14.18.
        var activity = Activity(new FightSettings { CaptureMounts = true, CaptureMuldos = false });

        Assert.Equal([21, 183], activity.MountRaces);
    }

    [Fact]
    public void AProfileGoingOnFullNeverBanksOnItsPods()
    {
        // The owner's choice (D578): a character over its pods still gets the fights' drops.
        var activity = Activity(new FightSettings { GoOnFull = true });

        Assert.False(activity.IsFull(new CharacterState { Key = TestPlay.Key, Name = "Character", Weight = 1_200, MaxWeight = 1_000 }));
        Assert.DoesNotContain(activity.Watches, watch => watch.Gauge is WatchedGauge.Pods);
    }

    [Fact]
    public async Task AHuntGoingOnFullAttacksOverItsPodsAndItsCardSaysTheCharacterIsFull()
    {
        var (connection, bot) = await _play.EnterAsync(433);

        connection.Server(new InventoryWeightEvent { Weight = 1_200, MaxWeight = 1_000 });
        connection.Server(new MapActorShownEvent { Actors = { GroupActor(GroupId, GroupCell, (Larva, 20)) } });
        await bot.ProcessedAsync();

        var activity = Activity(new FightSettings { Place = FightPlace.Chosen, SubAreas = [TestPlay.SubAreaId], Heal = false, GoOnFull = true });
        var run = bot.StartActivity(activity);

        Assert.Equal(GroupCell, await TestWalks.WalkedAsync(_play, connection, 1));
        Assert.Equal(["Full: 1200 of 1000 pods. The profile goes on without the bank."], activity.Report!.Warnings.Select(TestGroup.Say));

        run.Stop();
    }

    [Fact]
    public void AProfileOfMulesHasItsCharacterFightAsAMule()
    {
        Assert.True(Activity(new FightSettings { Mule = true }).FightsAsMule);
        Assert.False(Activity(new FightSettings()).FightsAsMule);
    }

    [Fact]
    public void AProfileThatCapturesNoMountNamesNoFamily()
    {
        Assert.Empty(Activity(new FightSettings()).MountRaces);
    }

    [Fact]
    public void AHuntBankingAllButWhatIsWornLeavesOutAQuestsObjectsAndWhatWeighsNothing()
    {
        // Measured on the owner's captures of 25 November (D568): neither the bank nor the guild's chest takes a quest's objects; what
        // weighs nothing leaves the pods as they are, the owner's choice.
        var activity = Activity(new FightSettings { Place = FightPlace.Chosen, SubAreas = [TestPlay.SubAreaId], Deposit = FightDeposit.AllButWorn });

        Assert.True(activity.Deposits(new InventoryItem(20, TestPlay.Ash, 3, InventoryItem.NotWorn)));
        Assert.False(activity.Deposits(new InventoryItem(21, TestPlay.QuestObject, 1, InventoryItem.NotWorn)));
        Assert.False(activity.Deposits(new InventoryItem(22, TestPlay.Weightless, 4, InventoryItem.NotWorn)));
    }

    [Fact]
    public void AHuntKeepsTheEquipmentItDoesNotWearWhateverItBanksUnlessItsProfileSaysOtherwise()
    {
        // The owner's ask of 30 November (D592): the hunt's loot goes to the bank, but not the gear the monsters dropped, nor the gear
        // "All but what is worn" would bank; on by default, a profile stored before included.
        var where = new FightSettings { Place = FightPlace.Chosen, SubAreas = [TestPlay.SubAreaId] };
        var loot = Activity(where);
        var all = Activity(new FightSettings { Place = FightPlace.Chosen, SubAreas = [TestPlay.SubAreaId], Deposit = FightDeposit.AllButWorn });
        var banked = Activity(new FightSettings { Place = FightPlace.Chosen, SubAreas = [TestPlay.SubAreaId], Deposit = FightDeposit.AllButWorn, KeepEquipment = false });
        var ash = new InventoryItem(20, TestPlay.Ash, 3, InventoryItem.NotWorn);
        var amulet = new InventoryItem(23, TestPlay.Amulet, 1, InventoryItem.NotWorn);

        loot.OnFightOver(new FightEnd(FightOutcome.Won, 0, 0, ImmutableSortedDictionary<int, int>.Empty.Add(TestPlay.Ash, 3).Add(TestPlay.Amulet, 1)), InterruptionResponse.Resume);

        Assert.True(where.KeepEquipment);
        Assert.Equal((true, false, true), (loot.Deposits(ash), loot.Deposits(amulet), loot.Keeps(amulet)));
        Assert.Equal((true, false, false), (all.Deposits(ash), all.Deposits(amulet), all.Keeps(ash)));
        Assert.Equal((true, false), (banked.Deposits(amulet), banked.Keeps(amulet)));
    }

    [Fact]
    public void AHuntKeepsTheItemsAndTheTypesOfItemsItsProfileKeepsWhateverItBanks()
    {
        // The owner's ask of 18 December (D635): everything goes to the bank but the bounty maps' fragments and the captured souls,
        // named by their types, here the woods' type and one item.
        var activity = Activity(new FightSettings { Place = FightPlace.Chosen, SubAreas = [TestPlay.SubAreaId], Deposit = FightDeposit.AllButWorn, KeptTypes = [TestPlay.WoodType], KeptItems = [TestPlay.Bread] });
        var ash = new InventoryItem(20, TestPlay.Ash, 3, InventoryItem.NotWorn);
        var chestnut = new InventoryItem(21, TestPlay.Chestnut, 2, InventoryItem.NotWorn);
        var bread = new InventoryItem(22, TestPlay.Bread, 4, InventoryItem.NotWorn);
        var wheat = new InventoryItem(24, TestPlay.WheatBag, 1, InventoryItem.NotWorn);

        Assert.Equal((false, true), (activity.Deposits(ash), activity.Keeps(ash)));
        Assert.Equal((false, true), (activity.Deposits(chestnut), activity.Keeps(chestnut)));
        Assert.Equal((false, true), (activity.Deposits(bread), activity.Keeps(bread)));
        Assert.Equal((true, false), (activity.Deposits(wheat), activity.Keeps(wheat)));
        Assert.Empty(new FightSettings().KeptTypes);
        Assert.Empty(new FightSettings().KeptItems);
    }
}
