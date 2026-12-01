using System.Collections.Frozen;
using System.Collections.Immutable;
using D3B.Data.Jobs;

namespace D3B.Bot.Harvesting;

/// <summary>Each profession's current tier, when the settings harvest it alone and up (<see cref="HarvestSettings.CurrentTierOnly"/>, D599).</summary>
/// <remarks>
/// <para>
/// A profession's resources start at a few levels, its tiers: the farmer's every 20 levels, the fisherman's every 10. Its current
/// tier is the highest level among those of the resources asked for that its level reaches; a resource below it is outgrown, never
/// harvested again, since a profession's level only rises. One above the profession's level is not outgrown, but no character can
/// harvest it either, so that in practice each profession harvests its best tier.
/// </para>
/// <para>
/// The tiers are those of the resources asked for, those left out by the settings aside: a profession whose best tier is left
/// out harvests the one below. <c>Base</c>'s resources have no tier.
/// </para>
/// </remarks>
public sealed class HarvestTiers
{
    private readonly FrozenDictionary<int, ImmutableArray<int>> _levels;

    /// <summary>Gets tiers that outgrow nothing: what settings without <see cref="HarvestSettings.CurrentTierOnly"/> have.</summary>
    public static HarvestTiers None { get; } = new(FrozenDictionary<int, ImmutableArray<int>>.Empty);

    /// <summary>Gets whether a resource may be outgrown: whether the settings asked for the current tier alone.</summary>
    public bool IsOn => _levels.Count > 0;

    private HarvestTiers(FrozenDictionary<int, ImmutableArray<int>> levels)
    {
        _levels = levels;
    }

    /// <summary>Reckons the tiers of the skills settings use.</summary>
    /// <param name="targets">The skills (<see cref="HarvestZone.TargetsOf"/>).</param>
    /// <param name="currentTierOnly">Whether the settings harvest each profession's current tier alone and up; when not, <see cref="None"/>.</param>
    /// <returns>The tiers.</returns>
    public static HarvestTiers Of(IEnumerable<HarvestTarget> targets, bool currentTierOnly)
    {
        ArgumentNullException.ThrowIfNull(targets);

        if (!currentTierOnly)
            return None;

        var levels = targets
            .Where(target => target.JobId != Job.Base)
            .GroupBy(target => target.JobId)
            .ToFrozenDictionary(group => group.Key, group => group.Select(target => target.Level).Distinct().Order().ToImmutableArray());

        return levels.Count is 0 ? None : new HarvestTiers(levels);
    }

    /// <summary>Gets a profession's current tier at a level.</summary>
    /// <param name="jobId">The profession.</param>
    /// <param name="jobLevel">Its level.</param>
    /// <returns>The highest level of its resources that <paramref name="jobLevel"/> reaches; 0 when it reaches none, or the profession has no tier.</returns>
    public int TierOf(int jobId, int jobLevel)
    {
        if (!_levels.TryGetValue(jobId, out var levels))
            return 0;

        var tier = 0;

        foreach (var level in levels)
        {
            if (level > jobLevel)
                break;

            tier = level;
        }

        return tier;
    }

    /// <summary>Tells whether a resource is below its profession's current tier.</summary>
    /// <param name="target">The skill gathering it.</param>
    /// <param name="levelOf">The character's level in a profession.</param>
    /// <returns>Whether it is outgrown, never to be harvested again.</returns>
    public bool IsOutgrown(HarvestTarget target, Func<int, int> levelOf)
    {
        ArgumentNullException.ThrowIfNull(levelOf);

        return _levels.ContainsKey(target.JobId) && target.Level < TierOf(target.JobId, levelOf(target.JobId));
    }

    /// <summary>Leaves out the skills whose resources are outgrown.</summary>
    /// <param name="targets">The skills, by id.</param>
    /// <param name="levelOf">The character's level in a profession.</param>
    /// <returns>The skills of the current tiers and up; <paramref name="targets"/> itself when none is outgrown.</returns>
    public FrozenDictionary<int, HarvestTarget> Floor(FrozenDictionary<int, HarvestTarget> targets, Func<int, int> levelOf)
    {
        ArgumentNullException.ThrowIfNull(targets);
        ArgumentNullException.ThrowIfNull(levelOf);

        if (!IsOn || !targets.Values.Any(target => IsOutgrown(target, levelOf)))
            return targets;

        return targets.Where(pair => !IsOutgrown(pair.Value, levelOf)).ToFrozenDictionary();
    }
}
