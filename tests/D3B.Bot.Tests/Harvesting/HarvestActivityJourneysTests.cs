using D3B.Bot.Characters;
using D3B.Bot.Harvesting;
using D3B.Bot.Interactives;
using D3B.Bot.Tests.Movement;
using D3B.Bot.Tests.Runtime;
using D3B.Engine.Criteria;
using D3B.Engine.World;
using D3B.Protocol.Game;

namespace D3B.Bot.Tests.Harvesting;

/// <summary>
/// The harvest's safe journeys (D599): its journeys go round the sub-areas above the character's level, whose monsters the owner
/// would not have it meet, and the maps a group beat it on (D582), but for the place it harvests.
/// </summary>
public sealed class HarvestActivityJourneysTests : IAsyncDisposable
{
    private static readonly WorldPathRules _rules = new() { Facts = new CriterionFacts() };

    private readonly TestPlay _play = new();

    public ValueTask DisposeAsync()
    {
        return _play.DisposeAsync();
    }

    private static CharacterState Of(int? level)
    {
        return new CharacterState { Key = TestPlay.Key, Name = "Character", Level = level };
    }

    private static FightEndEvent Lost()
    {
        return new FightEndEvent { Results = { new FightResult { Fighter = new FightResultFighter { FighterId = TestPlay.CharacterId }, Outcome = FightOutcome.Lost } } };
    }

    private HarvestActivity Activity(HarvestSettings settings)
    {
        return new HarvestActivity(settings, _play.World, _play.Tables, _play.Maps, new HarvestSightings(), new GraphicSkills(), _play.Places, new Regrowths(), _play.Time);
    }

    [Fact]
    public void TheJourneysGoRoundTheSubAreasAboveTheCharactersLevelByDefault()
    {
        // The test world's one sub-area is of level 10.
        var activity = Activity(new HarvestSettings());

        Assert.True(new HarvestSettings().SafeJourneys);
        Assert.Equal([TestPlay.SubAreaId], activity.JourneyRules(_rules, Of(9)).AvoidedSubAreas);
        Assert.Empty(activity.JourneyRules(_rules, Of(10)).AvoidedSubAreas);
        Assert.Empty(activity.JourneyRules(_rules, Of(null)).AvoidedSubAreas);
    }

    [Fact]
    public void WithoutSafeJourneysTheJourneysGoRoundNothing()
    {
        var activity = Activity(new HarvestSettings { SafeJourneys = false });

        Assert.Same(_rules, activity.JourneyRules(_rules, Of(1)));
    }

    [Fact]
    public async Task TheSubAreasOfThePlaceHarvestedAreNotGoneRound()
    {
        // A place chosen above the character's level is the profile's own choice: only the ways to it go round the others.
        var (connection, bot) = await _play.EnterAsync(433);
        var activity = Activity(new HarvestSettings { Resources = [TestPlay.Ash], SubAreas = [TestPlay.SubAreaId] });
        var run = bot.StartActivity(activity);

        await TestWalks.WalkedAsync(_play, connection, 1);

        Assert.Empty(activity.JourneyRules(_rules, Of(1)).AvoidedSubAreas);

        run.Stop();
        await run.Completion;
    }

    [Theory]
    [InlineData(true)]
    [InlineData(false)]
    public async Task TheMapAGroupBeatTheCharacterOnIsGoneRoundWithSafeJourneys(bool safe)
    {
        var (connection, bot) = await _play.EnterAsync(433);
        var activity = Activity(new HarvestSettings { Resources = [TestPlay.Ash], SubAreas = [TestPlay.SubAreaId], SafeJourneys = safe });
        var run = bot.StartActivity(activity);

        await TestWalks.WalkedAsync(_play, connection, 1);
        Assert.IsType<InteractiveUseRequest>(await connection.SentAsync(2));

        connection.Server(new ContextDestroyEvent());
        connection.Server(new ContextCreationEvent { Context = ContextCreationEvent.Types.GameContext.Fight });
        connection.Server(Lost());
        connection.Server(new ContextDestroyEvent());
        connection.Server(new ContextCreationEvent { Context = ContextCreationEvent.Types.GameContext.Roleplay });
        await TestWalks.SentAsync(_play, connection, 3);

        Assert.Equal(safe, activity.JourneyRules(_rules, bot.State).AvoidedMaps.Contains(TestPlay.MapId));

        run.Stop();
        await run.Completion;
    }
}
