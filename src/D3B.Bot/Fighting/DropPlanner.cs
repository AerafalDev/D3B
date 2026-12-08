using D3B.Bot.Activities;
using D3B.Data.Monsters;
using D3B.Data.World;
using D3B.Engine.Criteria;

namespace D3B.Bot.Fighting;

/// <summary>Where a fight for items hunts: the sub-areas whose monsters bring the most progress per fight towards the goals still unmet (D616).</summary>
/// <remarks>
/// <para>
/// A monster met in a sub-area is any of those it lists, as often as each other: how often each is met is not in the
/// client's data. What it drops of an item is the mean of its chances over its grades. A monster above the character's level,
/// left out by the profile, or never met in a map's groups (<see cref="HuntingGround.Hunted"/>) counts for nothing; the
/// sub-area's mean is over the others. A sub-area's score is, for each goal still unmet, what a monster met there drops of it
/// over what the goal lacks, summed: a place serving several goals, or the goal closest to its end, comes first.
/// </para>
/// <para>
/// A drop's condition (D617) is answered on what the bot knows of the character and of the sub-area: one that fails leaves
/// the drop out; one that holds, or asks what the bot cannot know, such as a quest, counts it at its chance. The character's
/// prospecting and the challenges' bonus scale every place alike, and are left out.
/// </para>
/// </remarks>
public static class DropPlanner
{
    /// <summary>Ranks the sub-areas a character may hunt in for its goals, the most progress per fight first.</summary>
    /// <param name="settings">The activity's settings: the monsters it leaves out.</param>
    /// <param name="atlas">The world's sub-areas and maps.</param>
    /// <param name="graph">The world graph, which says the maps a character travels to.</param>
    /// <param name="monsters">The pack's monsters, at their grades' levels.</param>
    /// <param name="drops">The pack's drops.</param>
    /// <param name="facts">What the bot knows of the character, which its drops' conditions ask: its level among it.</param>
    /// <param name="subscribed">Whether the character's account is subscribed, which opens the sub-areas a basic account cannot enter.</param>
    /// <param name="lacking">How many of each goal's item the character still lacks; a goal lacking none is met and counts for nothing.</param>
    /// <returns>The sub-areas where a monster drops something a goal lacks, as <see cref="HuntingGround.Rank"/> orders them.</returns>
    public static IReadOnlyList<RotationCandidate> Rank(FightSettings settings, WorldAtlas atlas, WorldGraph graph, MonsterCatalog monsters, DropCatalog drops, CriterionFacts facts, bool subscribed, IReadOnlyDictionary<int, int> lacking)
    {
        ArgumentNullException.ThrowIfNull(settings);
        ArgumentNullException.ThrowIfNull(atlas);
        ArgumentNullException.ThrowIfNull(graph);
        ArgumentNullException.ThrowIfNull(monsters);
        ArgumentNullException.ThrowIfNull(drops);
        ArgumentNullException.ThrowIfNull(facts);
        ArgumentNullException.ThrowIfNull(lacking);

        var level = facts.Level ?? 1;
        var unmet = lacking.Where(pair => pair.Value > 0).ToArray();
        var excluded = settings.Excluded.ToHashSet();
        var criteria = new Dictionary<int, Criterion>();

        if (unmet.Length is 0)
            return [];

        return HuntingGround.RankBy(atlas, graph, level, subscribed, subArea =>
        {
            var here = facts with { SubAreaId = subArea.Id, AreaId = subArea.AreaId, MapId = null, Cell = null };
            var met = Faced(atlas.MonstersOf(subArea), monsters, excluded, level);
            var score = 0.0;

            if (met.Count is 0)
                return 0;

            foreach (var (item, count) in unmet)
                score += Expected(met, monsters, drops, item, here, criteria) / count;

            return score;
        });
    }

    /// <summary>Gets the goals no monster the character may face drops, which the activity sets aside (D617).</summary>
    /// <param name="settings">The activity's settings: the monsters it leaves out.</param>
    /// <param name="atlas">The world's sub-areas and maps.</param>
    /// <param name="graph">The world graph, which says the maps a character travels to.</param>
    /// <param name="monsters">The pack's monsters, at their grades' levels.</param>
    /// <param name="drops">The pack's drops.</param>
    /// <param name="facts">What the bot knows of the character.</param>
    /// <param name="subscribed">Whether the character's account is subscribed.</param>
    /// <param name="items">The goals' items.</param>
    /// <returns>Those of the items no sub-area the character may hunt in brings, in their order.</returns>
    public static IReadOnlyList<int> Unplanned(FightSettings settings, WorldAtlas atlas, WorldGraph graph, MonsterCatalog monsters, DropCatalog drops, CriterionFacts facts, bool subscribed, IReadOnlyList<int> items)
    {
        ArgumentNullException.ThrowIfNull(items);

        return [.. items.Where(item => Rank(settings, atlas, graph, monsters, drops, facts, subscribed, new Dictionary<int, int> { [item] = 1 }).Count is 0)];
    }

    /// <summary>Tells how the monsters that live in the world drop an item, whoever the character is: what the profile editor says of a goal.</summary>
    /// <param name="drops">The pack's drops.</param>
    /// <param name="atlas">The world's sub-areas, which list the monsters that live in them.</param>
    /// <param name="monsters">The pack's monsters.</param>
    /// <param name="itemId">The item.</param>
    /// <returns>Whether some drop of it is plain, only under a condition a bot cannot answer, or none.</returns>
    public static DropReach ReachOf(DropCatalog drops, WorldAtlas atlas, MonsterCatalog monsters, int itemId)
    {
        ArgumentNullException.ThrowIfNull(drops);
        ArgumentNullException.ThrowIfNull(atlas);
        ArgumentNullException.ThrowIfNull(monsters);

        var reach = DropReach.None;

        foreach (var drop in drops.DropsOfItem(itemId))
        {
            if (!HuntingGround.Hunted(monsters, drop.MonsterId) || !monsters.TryGetMonster(drop.MonsterId, out var monster) || drops.MeanChance(drop, monster.GradeCount) <= 0 || !LivesInTheWorld(atlas, drop.MonsterId))
                continue;

            if (drops.CriterionOf(drop) is not { } text || Criterion.Parse(text).IsAnswerable)
                return DropReach.Plain;

            reach = DropReach.Conditional;
        }

        return reach;
    }

    private static bool LivesInTheWorld(WorldAtlas atlas, int monsterId)
    {
        foreach (var subArea in atlas.SubAreas.Span)
        {
            if (atlas.MonstersOf(subArea).Contains(monsterId))
                return true;
        }

        return false;
    }

    private static List<int> Faced(ReadOnlySpan<int> listed, MonsterCatalog monsters, HashSet<int> excluded, int level)
    {
        var faced = new List<int>();

        foreach (var monster in listed)
        {
            if (!excluded.Contains(monster) && HuntingGround.Hunted(monsters, monster) && HuntingGround.WorthOf(monsters, monster, level) > 0 && !faced.Contains(monster))
                faced.Add(monster);
        }

        return faced;
    }

    // What a monster met among those drops of an item, at the mean of its grades' chances, its conditions answered.
    private static double Expected(List<int> met, MonsterCatalog monsters, DropCatalog drops, int item, CriterionFacts facts, Dictionary<int, Criterion> criteria)
    {
        var sum = 0.0;

        foreach (var monsterId in met)
        {
            if (!monsters.TryGetMonster(monsterId, out var monster))
                continue;

            foreach (var drop in drops.DropsOf(monsterId))
            {
                if (drop.ItemId != item || (drop.Criterion is not MonsterDrop.NoCriterion && CriterionOf(drops, drop, criteria).Evaluate(facts) is CriterionAnswer.False))
                    continue;

                sum += drops.MeanChance(drop, monster.GradeCount) / 100.0;
            }
        }

        return sum / met.Count;
    }

    private static Criterion CriterionOf(DropCatalog drops, in MonsterDrop drop, Dictionary<int, Criterion> criteria)
    {
        if (!criteria.TryGetValue(drop.Criterion, out var criterion))
            criteria[drop.Criterion] = criterion = Criterion.Parse(drops.CriterionOf(drop)!);

        return criterion;
    }
}
