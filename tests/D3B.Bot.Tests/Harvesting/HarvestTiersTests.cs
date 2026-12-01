using System.Collections.Frozen;
using D3B.Bot.Harvesting;
using D3B.Data.Jobs;

namespace D3B.Bot.Tests.Harvesting;

public sealed class HarvestTiersTests
{
    private const int Farmer = 28;
    private const int Fisherman = 36;
    private const int Miner = 24;

    // The tiers of the pack of 3.7.14.18: the farmer's every 20 levels from 1, the fisherman's every 10, the miner's 1 then 20.
    private static readonly HarvestTarget[] _targets =
    [
        .. new[] { 1, 20, 40, 60, 80, 100, 120, 140, 160, 180, 200 }.Select((level, index) => new HarvestTarget(100 + index, 1_000 + index, Farmer, level, 0)),
        .. new[] { 1, 10, 20, 30, 40, 50, 60, 70, 80, 90, 100 }.Select((level, index) => new HarvestTarget(200 + index, 2_000 + index, Fisherman, level, 0)),
        .. new[] { 1, 20, 40 }.Select((level, index) => new HarvestTarget(300 + index, 3_000 + index, Miner, level, 0)),
        new HarvestTarget(400, 4_000, Job.Base, 1, 0),
    ];

    private static Func<int, int> Levels(int farmer = 1, int fisherman = 1, int miner = 1)
    {
        return job => job switch
        {
            Farmer => farmer,
            Fisherman => fisherman,
            Miner => miner,
            _ => 1,
        };
    }

    [Theory]
    [InlineData(Farmer, 1, 1)]
    [InlineData(Farmer, 19, 1)]
    [InlineData(Farmer, 40, 40)]
    [InlineData(Farmer, 59, 40)]
    [InlineData(Farmer, 200, 200)]
    [InlineData(Fisherman, 30, 30)]
    [InlineData(Fisherman, 39, 30)]
    [InlineData(Miner, 15, 1)]
    [InlineData(Miner, 20, 20)]
    [InlineData(Miner, 150, 40)]
    public void AProfessionsTierIsTheHighestLevelOfItsResourcesItsLevelReaches(int job, int level, int tier)
    {
        Assert.Equal(tier, HarvestTiers.Of(_targets, currentTierOnly: true).TierOf(job, level));
    }

    [Fact]
    public void AResourceBelowItsProfessionsTierIsOutgrownAndOneAtItOrAboveIsNot()
    {
        var tiers = HarvestTiers.Of(_targets, currentTierOnly: true);
        var levels = Levels(farmer: 40, fisherman: 30, miner: 15);

        Assert.Equal(
            [40, 60, 80, 100, 120, 140, 160, 180, 200],
            _targets.Where(target => target.JobId == Farmer && !tiers.IsOutgrown(target, levels)).Select(target => target.Level));
        Assert.Equal(
            [30, 40, 50, 60, 70, 80, 90, 100],
            _targets.Where(target => target.JobId == Fisherman && !tiers.IsOutgrown(target, levels)).Select(target => target.Level));

        // The miner of 15 reaches its first ore alone: nothing is outgrown.
        Assert.DoesNotContain(_targets, target => target.JobId == Miner && tiers.IsOutgrown(target, levels));
    }

    [Fact]
    public void BasesResourcesHaveNoTier()
    {
        var tiers = HarvestTiers.Of(_targets, currentTierOnly: true);

        Assert.Equal(0, tiers.TierOf(Job.Base, 200));
        Assert.False(tiers.IsOutgrown(_targets[^1], _ => 200));
    }

    [Fact]
    public void TheTiersAreThoseOfTheResourcesAskedForSoThatAProfessionWhoseBestOneIsLeftOutHarvestsTheOneBelow()
    {
        var tiers = HarvestTiers.Of(_targets.Where(target => !(target.JobId == Farmer && target.Level == 40)), currentTierOnly: true);

        Assert.Equal(20, tiers.TierOf(Farmer, 50));
    }

    [Fact]
    public void SettingsWithoutTheCurrentTierAloneOutgrowNothing()
    {
        var tiers = HarvestTiers.Of(_targets, currentTierOnly: false);

        Assert.Same(HarvestTiers.None, tiers);
        Assert.False(tiers.IsOn);
        Assert.DoesNotContain(_targets, target => tiers.IsOutgrown(target, _ => 200));
    }

    [Fact]
    public void FlooringLeavesOutTheOutgrownSkillsAndKeepsTheSameTargetsWhenNoneIs()
    {
        var targets = _targets.ToFrozenDictionary(target => target.SkillId);
        var tiers = HarvestTiers.Of(_targets, currentTierOnly: true);

        Assert.Same(targets, tiers.Floor(targets, Levels()));

        var floored = tiers.Floor(targets, Levels(farmer: 40));

        Assert.Equal(targets.Count - 2, floored.Count);
        Assert.DoesNotContain(floored.Values, target => target.JobId == Farmer && target.Level < 40);
        Assert.Contains(floored.Values, target => target.JobId == Job.Base);
    }

    [Fact]
    public void ALevelGainedThatReachesTheNextTierOutgrowsTheOneBelowFromThenOn()
    {
        var tiers = HarvestTiers.Of(_targets, currentTierOnly: true);
        var thirty = _targets.Single(target => target.JobId == Fisherman && target.Level == 30);
        var fisherman = 39;

        int LevelOf(int job)
        {
            return job == Fisherman ? fisherman : 1;
        }

        Assert.False(tiers.IsOutgrown(thirty, LevelOf));

        fisherman = 40;

        Assert.True(tiers.IsOutgrown(thirty, LevelOf));
    }
}
