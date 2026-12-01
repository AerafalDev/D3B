using D3B.Bot.Fights;
using Microsoft.Extensions.Configuration;

namespace D3B.Bot.Tests.Fights;

public sealed class FightConductTests
{
    private static IConfiguration Of(params (string Key, string? Value)[] values)
    {
        return new ConfigurationBuilder().AddInMemoryCollection(values.Select(pair => new KeyValuePair<string, string?>(pair.Key, pair.Value))).Build();
    }

    [Fact]
    public void TheAIRefusesSpectatorsAndPacesItsReadinessUntilTheSettingsSayOtherwise()
    {
        var conduct = FightConduct.Read(Of());

        Assert.False(conduct.AllowsSpectators);
        Assert.False(conduct.ReadiesAtOnce);
        Assert.Equal(FightConduct.Default, conduct);
    }

    [Fact]
    public void TheSettingsLetSpectatorsInAndTheReadinessGoAtOnce()
    {
        var conduct = FightConduct.Read(Of((FightConduct.SpectatorsKey, "true"), (FightConduct.ReadyAtOnceKey, "True")));

        Assert.True(conduct.AllowsSpectators);
        Assert.True(conduct.ReadiesAtOnce);
    }

    [Fact]
    public void AnEmptyValueKeepsTheDefault()
    {
        var conduct = FightConduct.Read(Of((FightConduct.SpectatorsKey, ""), (FightConduct.ReadyAtOnceKey, null)));

        Assert.Equal(FightConduct.Default, conduct);
    }

    [Theory]
    [InlineData(FightConduct.SpectatorsKey)]
    [InlineData(FightConduct.ReadyAtOnceKey)]
    public void AValueThatIsNotABooleanStopsTheHost(string key)
    {
        Assert.Throws<InvalidOperationException>(() => FightConduct.Read(Of((key, "maybe"))));
    }

    [Fact]
    public void TheConductReadsBackFromTheConfigurationItWritesADefaultLeftUnset()
    {
        var conduct = new FightConduct { AllowsSpectators = true, ReadiesAtOnce = true };
        var written = conduct.ToConfiguration();

        Assert.Equal("True", written[FightConduct.SpectatorsKey]);
        Assert.Equal("True", written[FightConduct.ReadyAtOnceKey]);
        Assert.Equal(conduct, FightConduct.Read(new ConfigurationBuilder().AddInMemoryCollection(written).Build()));
        Assert.All(FightConduct.Default.ToConfiguration().Values, Assert.Null);
        Assert.Equal(2, FightConduct.Default.ToConfiguration().Count);
    }
}
