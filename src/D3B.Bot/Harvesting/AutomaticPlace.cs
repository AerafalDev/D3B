using System.Collections.Frozen;
using D3B.Bot.Interactives;
using D3B.Bot.Movement;
using D3B.Data.World;

namespace D3B.Bot.Harvesting;

/// <summary>Where the harvesting activity harvests for a character when it chooses the place: the sub-area richest in what the character can harvest at its levels (D166).</summary>
/// <remarks>
/// <para>
/// A sub-area counts, for each resource the character can harvest at its profession's level, the maps the host's learned
/// graphics place it on (D138), but the isolated maps a tour leaves out (D149, D264), each as much as the resource is
/// worth: a resource counts half as much every <see cref="HalvingLevels"/> levels below its profession's, so that the zone
/// follows the character as it rises. A resource no learned graphic places anywhere, which no bot saw, counts on each map
/// of the sub-areas listing it <see cref="UnseenShare"/> of its worth, until a bot sees it (D586).
/// </para>
/// <para>
/// When the settings harvest each profession's current tier alone and up, a resource below it counts for nothing, nor makes the
/// profession's top (<see cref="HarvestTiers"/>, D599).
/// </para>
/// <para>
/// A sub-area above the character's level is left out when the settings ask it, its monsters attacking (D144). Measured on
/// the pack of 3.7.12.12 with the owner's 109 graphics learned, about 10 ms a ranking once the graphics' index is built: a
/// lumberjack of 20 of a character of 60 goes to the Forêt d'Astrub, 69 maps; one of 80 of a character of 200 to the Bois
/// de Litneg, 62; an alchemist of 80 to the Dédale du Dark Vlad; a farmer of 40 to the Champs de Cania. With 222 graphics,
/// a miner of 4 to the Carrière d'Astrub, where the Souterrains, 12 undergrounds apart, came first by maps all isolated.
/// </para>
/// </remarks>
public static class AutomaticPlace
{
    /// <summary>The levels below its profession's for which a resource counts half as much.</summary>
    public const int HalvingLevels = 20;

    /// <summary>The share of a sub-area's maps a resource no learned graphic places is reckoned to grow on, in each sub-area listing it (D586).</summary>
    /// <remarks>Measured on the pack of 3.7.14.18 with the owner's 947 graphics learned: the median learned resource grows on 17 % of the maps of the sub-areas listing it, and in every one of them.</remarks>
    public const double UnseenShare = 0.17;

    /// <summary>The most resources a sub-area lists for its list to be reckoned on (D586).</summary>
    /// <remarks>Measured on the pack of 3.7.14.18: the sub-area « Test conventionné », of ten maps in the world graph, lists 85; every other one 23 at most.</remarks>
    public const int MostListed = 40;

    /// <summary>Ranks the sub-areas where a character may harvest, the richest first.</summary>
    /// <param name="targets">The skills the settings use (<see cref="HarvestZone.TargetsOf"/>).</param>
    /// <param name="level">The character's level; 0 when unknown, which leaves no sub-area out for its level.</param>
    /// <param name="jobLevels">Its professions' levels, by profession; one not given counts as the first level.</param>
    /// <param name="safeLevel">Whether to leave out the sub-areas above the character's level.</param>
    /// <param name="isolatedMaps">Whether the tour goes through the maps reached from their sub-area's main part only far round (D149): when not, they count for nothing.</param>
    /// <param name="atlas">The atlas, placing the maps in their sub-areas.</param>
    /// <param name="graph">The world graph, holding the maps a character may travel to.</param>
    /// <param name="places">Where each graphic is drawn.</param>
    /// <param name="graphics">What the host learned of the graphics.</param>
    /// <param name="currentTierOnly">Whether each profession's resources below its current tier count for nothing, nor make its top (D599).</param>
    /// <returns>The sub-areas holding something the character can harvest, the richest first, then the lowest, then by id.</returns>
    public static IReadOnlyList<PlaceCandidate> Rank(
        IEnumerable<HarvestTarget> targets,
        int level,
        IReadOnlyDictionary<int, int> jobLevels,
        bool safeLevel,
        bool isolatedMaps,
        WorldAtlas atlas,
        WorldGraph graph,
        GraphicPlaces places,
        GraphicSkills graphics,
        bool currentTierOnly = false)
    {
        return Reckon(targets, level, jobLevels, safeLevel, isolatedMaps, atlas, graph, places, graphics, currentTierOnly).Candidates;
    }

    /// <summary>Ranks the sub-areas where a character may harvest, and finds where each profession's highest-level resource grows most (D391).</summary>
    /// <param name="targets">The skills the settings use (<see cref="HarvestZone.TargetsOf"/>).</param>
    /// <param name="level">The character's level; 0 when unknown, which leaves no sub-area out for its level.</param>
    /// <param name="jobLevels">Its professions' levels, by profession; one not given counts as the first level.</param>
    /// <param name="safeLevel">Whether to leave out the sub-areas above the character's level.</param>
    /// <param name="isolatedMaps">Whether the tour goes through the maps reached from their sub-area's main part only far round (D149): when not, they count for nothing.</param>
    /// <param name="atlas">The atlas, placing the maps in their sub-areas.</param>
    /// <param name="graph">The world graph, holding the maps a character may travel to.</param>
    /// <param name="places">Where each graphic is drawn.</param>
    /// <param name="graphics">What the host learned of the graphics.</param>
    /// <param name="currentTierOnly">Whether each profession's resources below its current tier count for nothing, nor make its top (D599).</param>
    /// <returns>The ranking, <see cref="Rank"/>'s sub-areas and each profession's top sub-area.</returns>
    /// <remarks>
    /// The sum of the resources' worth favours the most advanced profession, so that the richest sub-areas alone would all be its:
    /// the tops let an activity keep the zone of each profession's best resource in its rotation (D391).
    /// </remarks>
    public static PlaceRanking Reckon(
        IEnumerable<HarvestTarget> targets,
        int level,
        IReadOnlyDictionary<int, int> jobLevels,
        bool safeLevel,
        bool isolatedMaps,
        WorldAtlas atlas,
        WorldGraph graph,
        GraphicPlaces places,
        GraphicSkills graphics,
        bool currentTierOnly = false)
    {
        ArgumentNullException.ThrowIfNull(targets);
        ArgumentNullException.ThrowIfNull(jobLevels);
        ArgumentNullException.ThrowIfNull(atlas);
        ArgumentNullException.ThrowIfNull(graph);
        ArgumentNullException.ThrowIfNull(places);
        ArgumentNullException.ThrowIfNull(graphics);

        // What the character can harvest now, by resource: its skills, and its worth at the profession's level.
        var worths = new Dictionary<int, double>();
        var skills = new Dictionary<int, HashSet<int>>();
        var jobItems = new Dictionary<int, List<(int Level, int ItemId)>>();
        var asked = targets.ToList();
        var tiers = HarvestTiers.Of(asked, currentTierOnly);

        int LevelOf(int job)
        {
            return jobLevels.TryGetValue(job, out var known) && known > 0 ? known : 1;
        }

        foreach (var target in asked)
        {
            var jobLevel = LevelOf(target.JobId);

            if (target.Level > jobLevel || tiers.IsOutgrown(target, LevelOf))
                continue;

            var worth = Math.Pow(2, (double)(target.Level - jobLevel) / HalvingLevels);

            worths[target.ItemId] = Math.Max(worths.GetValueOrDefault(target.ItemId), worth);

            if (!skills.TryGetValue(target.ItemId, out var gathering))
                skills[target.ItemId] = gathering = [];

            gathering.Add(target.SkillId);

            if (!jobItems.TryGetValue(target.JobId, out var items))
                jobItems[target.JobId] = items = [];

            items.Add((target.Level, target.ItemId));
        }

        var allowed = new HashSet<int>();

        foreach (var subArea in atlas.SubAreas.Span)
        {
            if (subArea.HarvestableCount <= MostListed && (!safeLevel || level <= 0 || subArea.Level <= level))
                allowed.Add(subArea.Id);
        }

        var mapsOf = new Dictionary<int, List<long>>();

        foreach (var position in atlas.Positions.Span)
        {
            if (!allowed.Contains(position.SubAreaId) || !graph.Contains(position.MapId))
                continue;

            if (!mapsOf.TryGetValue(position.SubAreaId, out var listed))
                mapsOf[position.SubAreaId] = listed = [];

            listed.Add(position.MapId);
        }

        var offered = new List<(long MapId, int SubAreaId, double Share, double Worth, int ItemId)>();

        foreach (var (item, gathering) in skills)
        {
            var drawn = places.MapsOffering(gathering, graphics);

            foreach (var map in drawn)
            {
                if (atlas.TryGetPosition(map, out var position) && mapsOf.ContainsKey(position.SubAreaId))
                    offered.Add((map, position.SubAreaId, 1, worths[item], item));
            }

            // Measured (D586): a resource no bot saw has no graphic learned, so it counted nowhere and no tour went to find it, the
            // miner's silicate and the farmer's frostiz among them; the sub-areas' lists, which a learned resource always grows in,
            // stand for it until a bot sees it.
            if (drawn.Count is 0)
                offered.AddRange(EstimatedOf(item, worths[item], atlas, mapsOf));
        }

        // Measured (D264): the Souterrains, 12 undergrounds apart, ranked first for a miner of 4 by the 22 maps its iron
        // is drawn on, every one isolated, which the tour left out; it went through 6 maps without ore.
        var isolated = isolatedMaps || offered.Count is 0 ? FrozenSet<long>.Empty : IsolatedOf(offered.Select(map => map.SubAreaId).ToHashSet(), atlas, graph);
        var scores = new Dictionary<int, double>();
        var placed = new Dictionary<int, Dictionary<int, double>>();

        foreach (var (map, subAreaId, share, worth, item) in offered)
        {
            if (isolated.Contains(map))
                continue;

            scores[subAreaId] = scores.GetValueOrDefault(subAreaId) + (share * worth);

            if (!placed.TryGetValue(item, out var where))
                placed[item] = where = [];

            where[subAreaId] = where.GetValueOrDefault(subAreaId) + share;
        }

        // A resource drawn only where the filters leave nothing, isolated maps or sub-areas above the character's level, made no
        // estimate: the sub-areas listing what the character can harvest stand for it, as before D586, still leaving test ones out.
        if (scores.Count is 0)
        {
            foreach (var subArea in atlas.SubAreas.Span)
            {
                if (subArea.HarvestableCount > MostListed || !mapsOf.ContainsKey(subArea.Id))
                    continue;

                foreach (var item in atlas.HarvestablesOf(subArea))
                {
                    if (worths.TryGetValue(item, out var worth))
                        scores[subArea.Id] = scores.GetValueOrDefault(subArea.Id) + worth;
                }
            }
        }

        var candidates = scores
            .Select(score => new PlaceCandidate(score.Key, score.Value, mapsOf[score.Key].Count))
            .OrderByDescending(candidate => candidate.Score)
            .ThenBy(candidate => atlas.TryGetSubArea(candidate.SubAreaId, out var subArea) ? subArea.Level : 0)
            .ThenBy(candidate => candidate.SubAreaId)
            .ToArray();

        return new PlaceRanking(candidates, TopsOf(jobItems, placed));
    }

    // Every map of the sub-areas listing a resource, each counting the share of them a resource is reckoned to grow on; a sub-area
    // listing more than any played one does is a test one, left out.
    private static IEnumerable<(long MapId, int SubAreaId, double Share, double Worth, int ItemId)> EstimatedOf(int item, double worth, WorldAtlas atlas, Dictionary<int, List<long>> mapsOf)
    {
        foreach (var subArea in atlas.SubAreas.ToArray())
        {
            if (subArea.HarvestableCount > MostListed || !mapsOf.TryGetValue(subArea.Id, out var listed) || !atlas.HarvestablesOf(subArea).Contains(item))
                continue;

            foreach (var map in listed)
                yield return (map, subArea.Id, UnseenShare, worth, item);
        }
    }

    // The highest-level resource of a profession that grows anywhere the tour goes, and the sub-area drawing it on the most maps.
    private static Dictionary<int, int> TopsOf(Dictionary<int, List<(int Level, int ItemId)>> jobItems, Dictionary<int, Dictionary<int, double>> placed)
    {
        var tops = new Dictionary<int, int>();

        foreach (var (job, items) in jobItems)
        {
            foreach (var (_, item) in items.OrderByDescending(pair => pair.Level).ThenBy(pair => pair.ItemId))
            {
                if (!placed.TryGetValue(item, out var where) || where.Count is 0)
                    continue;

                tops[job] = where.OrderByDescending(pair => pair.Value).ThenBy(pair => pair.Key).First().Key;

                break;
            }
        }

        return tops;
    }

    private static FrozenSet<long> IsolatedOf(HashSet<int> subAreas, WorldAtlas atlas, WorldGraph graph)
    {
        var maps = new Dictionary<long, int>();

        foreach (var position in atlas.Positions.Span)
        {
            if (subAreas.Contains(position.SubAreaId) && graph.Contains(position.MapId))
                maps[position.MapId] = position.SubAreaId;
        }

        return IsolatedMaps.Of(graph, maps);
    }
}
