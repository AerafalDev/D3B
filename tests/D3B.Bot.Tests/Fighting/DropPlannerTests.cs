using D3B.Bot.Activities;
using D3B.Bot.Fighting;
using D3B.Data.Monsters;
using D3B.Data.World;
using D3B.Engine.Criteria;

namespace D3B.Bot.Tests.Fighting;

/// <summary>The place of a fight for items (D614) and what its conditions leave of a drop (D615).</summary>
public sealed class DropPlannerTests
{
    private const int Larva = 489;
    private const int Tofu = 98;
    private const int Boss = 147;
    private const int Hidden = 3_112;
    private const int Plain = 31;
    private const int Meadow = 32;
    private const int Cave = 33;
    private const int Field = 34;
    private const int Hide = 2_000;
    private const int Feather = 2_001;
    private const int Paw = 2_002;
    private const int Shell = 2_003;

    private static readonly CriterionFacts _level12 = new() { Level = 12 };

    private static MonsterCatalog Monsters()
    {
        return new MonsterCatalog(
            new Monster[]
            {
                new() { Id = Tofu, FirstGrade = 0, GradeCount = 1 },
                new() { Id = Boss, FirstGrade = 1, GradeCount = 1 },
                new() { Id = Larva, FirstGrade = 2, GradeCount = 2 },
                new() { Id = Hidden, Properties = MonsterProperties.HideInBestiary, FirstGrade = 4, GradeCount = 1 },
            },
            new MonsterGrade[] { new() { Grade = 1, Level = 5 }, new() { Grade = 1, Level = 100 }, new() { Grade = 1, Level = 10 }, new() { Grade = 2, Level = 14 }, new() { Grade = 1, Level = 1 } },
            Array.Empty<MonsterSpell>(),
            Array.Empty<byte>(),
            Array.Empty<MonsterRatio>(),
            Array.Empty<MonsterRace>(),
            Array.Empty<MonsterRace>());
    }

    // The larva drops hides at 40 % then 60 % by grade; the tofu feathers and hides at 10 %; the boss, above level 12,
    // feathers always; the hidden monster shells.
    private static DropCatalog Drops(string larvaHide = "")
    {
        return new DropCatalog(
            new MonsterDrop[]
            {
                new() { MonsterId = Tofu, ItemId = Hide, Grade1 = 10 },
                new() { MonsterId = Tofu, ItemId = Feather, Grade1 = 10 },
                new() { MonsterId = Tofu, ItemId = Paw, Grade1 = 100, Criterion = 2 },
                new() { MonsterId = Boss, ItemId = Feather, Grade1 = 100 },
                new() { MonsterId = Larva, ItemId = Hide, Grade1 = 40, Grade2 = 60, Criterion = larvaHide.Length is 0 ? 0 : 1 },
                new() { MonsterId = Hidden, ItemId = Shell, Grade1 = 100 },
            },
            new[] { "", larvaHide.Length is 0 ? "PL>0" : larvaHide, "Qa=10" });
    }

    // Each sub-area holds ten maps on a world map: the plain its larvae, the meadow its tofus, the cave its boss, the field
    // its larvae and tofus.
    private static (WorldAtlas Atlas, WorldGraph Graph) World()
    {
        int[] subAreas = [Plain, Meadow, Cave, Field];
        MapPosition[] positions = [.. subAreas.SelectMany((subArea, area) => Enumerable.Range(0, 10).Select(index => new MapPosition((area * 100) + index, (short)index, (short)area, subArea, 1, 0, 0)))];
        var graph = new WorldGraph(positions.Select(position => new WorldVertex(position.MapId, 1)).ToArray(), Array.Empty<WorldEdge>(), Array.Empty<WorldTransition>(), Array.Empty<string>());
        var atlas = new WorldAtlas(
            positions,
            new[]
            {
                new SubArea(Plain, 0, 1, 1, SubArea.NoZaap, true, 0, 0, 0, 1),
                new SubArea(Meadow, 0, 1, 1, SubArea.NoZaap, true, 0, 0, 1, 1),
                new SubArea(Cave, 0, 1, 1, SubArea.NoZaap, true, 0, 0, 2, 1),
                new SubArea(Field, 0, 1, 1, SubArea.NoZaap, true, 0, 0, 3, 2),
            },
            new[] { new Area(1, 0, 0) },
            Array.Empty<Waypoint>(),
            Array.Empty<int>(),
            new[] { Larva, Tofu, Boss, Larva, Tofu });

        return (atlas, graph);
    }

    private static IReadOnlyList<RotationCandidate> Rank(Dictionary<int, int> lacking, DropCatalog? drops = null, FightSettings? settings = null, CriterionFacts? facts = null)
    {
        var (atlas, graph) = World();

        return DropPlanner.Rank(settings ?? new FightSettings { Mode = FightMode.Items }, atlas, graph, Monsters(), drops ?? Drops(), facts ?? _level12, subscribed: true, lacking);
    }

    [Fact]
    public void ThePlaceIsTheOneWhoseMonstersDropTheMostOfWhatAGoalLacks()
    {
        // A monster met on the plain drops half a hide (the larva's two grades), one met in the field a quarter and a twentieth.
        var ranking = Rank(new() { [Hide] = 100 });

        Assert.Equal([Plain, Field, Meadow], ranking.Select(candidate => candidate.SubAreaId));
        Assert.Equal(0.5 / 100, ranking[0].Score, 9);
        Assert.Equal((0.5 + 0.1) / 2 / 100, ranking[1].Score, 9);
    }

    [Fact]
    public void EachGoalWeighsByWhatItStillLacksSoThatAPlaceServingSeveralComesFirst()
    {
        // Five feathers lacking weigh more than a hundred hides: the meadow's tofus drop both.
        var ranking = Rank(new() { [Hide] = 100, [Feather] = 5 });

        Assert.Equal(Meadow, ranking[0].SubAreaId);
        Assert.Equal((0.1 / 100) + (0.1 / 5), ranking[0].Score, 9);

        // Once the feathers are met, the hides alone choose again.
        Assert.Equal(Plain, Rank(new() { [Hide] = 100, [Feather] = 0 })[0].SubAreaId);
    }

    [Fact]
    public void AMonsterAboveTheCharactersLevelOrLeftOutDropsNothingForIt()
    {
        // The boss's feathers are out of reach at level 12, within it at 100.
        Assert.DoesNotContain(Cave, Rank(new() { [Feather] = 5 }).Select(candidate => candidate.SubAreaId));
        Assert.Equal(Cave, Rank(new() { [Feather] = 5 }, facts: new CriterionFacts { Level = 100 })[0].SubAreaId);

        // The larvae left out, the field's tofus alone drop its hides.
        var ranking = Rank(new() { [Hide] = 100 }, settings: new FightSettings { Mode = FightMode.Items, Excluded = [Larva] });

        Assert.Equal([Meadow, Field], ranking.Select(candidate => candidate.SubAreaId).Order());
        Assert.All(ranking, candidate => Assert.Equal(0.1 / 100, candidate.Score, 9));
    }

    [Fact]
    public void ADropWhoseConditionFailsIsLeftOutAndOneTheBotCannotAnswerCounts()
    {
        Assert.DoesNotContain(Plain, Rank(new() { [Hide] = 100 }, Drops("PL>50")).Select(candidate => candidate.SubAreaId));
        Assert.Equal(Plain, Rank(new() { [Hide] = 100 }, Drops("PL<50"))[0].SubAreaId);
        Assert.Equal(Plain, Rank(new() { [Hide] = 100 }, Drops("Ms=0&Mt=1"))[0].SubAreaId);
    }

    [Fact]
    public void AnItemIsDroppedPlainlyOnlyUnderAConditionOrByNoMonsterThatLivesInTheWorld()
    {
        var (atlas, _) = World();

        Assert.Equal(DropReach.Plain, DropPlanner.ReachOf(Drops(), atlas, Monsters(), Hide));
        Assert.Equal(DropReach.Plain, DropPlanner.ReachOf(Drops("PL>50"), atlas, Monsters(), Hide));
        Assert.Equal(DropReach.Conditional, DropPlanner.ReachOf(Drops(), atlas, Monsters(), Paw));
        Assert.Equal(DropReach.None, DropPlanner.ReachOf(Drops(), atlas, Monsters(), Shell));
        Assert.Equal(DropReach.None, DropPlanner.ReachOf(Drops(), atlas, Monsters(), 1));
    }

    [Fact]
    public void AGoalNoMonsterTheCharacterMayFaceDropsIsOneItCannotPlan()
    {
        var (atlas, graph) = World();

        Assert.Equal(
            [Shell, Feather],
            DropPlanner.Unplanned(new FightSettings { Mode = FightMode.Items, Excluded = [Tofu] }, atlas, graph, Monsters(), Drops(), _level12, subscribed: true, [Hide, Shell, Feather]));
    }
}
