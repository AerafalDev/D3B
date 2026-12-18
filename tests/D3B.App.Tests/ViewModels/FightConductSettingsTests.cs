using D3B.App.Hosting;
using D3B.App.Localization;
using D3B.App.ViewModels;
using D3B.App.ViewModels.AppSettings;
using D3B.App.ViewModels.Settings;
using D3B.Bot.Fights;
using D3B.Bot.Hosting;
using D3B.Bot.Runtime;
using D3B.Bot.Tests.Runtime;
using D3B.Data.Tests;
using D3B.Engine.Tactics;
using Microsoft.Extensions.Hosting;

namespace D3B.App.Tests.ViewModels;

[UiThread]
public sealed class FightConductSettingsTests : IAsyncDisposable
{
    private static readonly string[] _texts = ["GroupFights", "SettingFightSpectatorsRow", "SettingFightSpectatorsRowDetail", "SettingFightReadyAtOnceRow", "SettingFightReadyAtOnceRowDetail", "SettingFightPlacementRow", "SettingFightPlacementRowDetail", "FightPlacementJudged", "FightPlacementNearest", "FightPlacementFurthest", "SettingFightSpellsRow", "SettingFightSpellsRowDetail", "ExcludeSpell", "NoExcludedSpell", "SpellNamesLater", "CommonSpells"];

    private readonly TestPlay _play = new();
    private readonly TemporaryDirectory _directory = new();
    private readonly Localizer _localizer = new(Localizer.English);
    private readonly List<IHost> _hosts = [];

    private string PreferencesPath => _directory.Combine("app.json");

    public async ValueTask DisposeAsync()
    {
        foreach (var host in _hosts)
            host.Dispose();

        await _play.DisposeAsync();
        _directory.Dispose();
    }

    private async Task<(SettingsViewModel Settings, Bots Bots)> RunningAsync(AppPreferences preferences)
    {
        var host = TestHosts.Of(_play);

        _hosts.Add(host);

        var main = new MainViewModel(await TestHosts.RunningAsync(host), _localizer, preferences);

        main.Refresh();

        return (main.Settings, _play.Bots);
    }

    [Fact]
    public async Task TheAILetsSpectatorsInFromTheNextFightOnceTheBoxIsCheckedAndTheAppRemembersItForTheHost()
    {
        var (settings, bots) = await RunningAsync(AppPreferences.Load(PreferencesPath));

        Assert.False(settings.FightSpectators);
        Assert.False(settings.Bots.HasChanges);

        settings.FightSpectators = true;

        Assert.True(bots.Conduct.AllowsSpectators);
        Assert.False(bots.Conduct.ReadiesAtOnce);
        Assert.True(settings.Bots.HasChanges);
        Assert.Equal("True", AppPreferences.Load(PreferencesPath).Host[FightConduct.SpectatorsKey]);

        settings.ResetFightSpectatorsCommand.Execute(null);

        Assert.False(bots.Conduct.AllowsSpectators);
        Assert.False(settings.Bots.HasChanges);
        Assert.DoesNotContain(FightConduct.SpectatorsKey, AppPreferences.Load(PreferencesPath).Host.Keys);
    }

    [Fact]
    public async Task TheAISaysItIsReadyAtOnceFromTheNextFightOnceTheBoxIsChecked()
    {
        var (settings, bots) = await RunningAsync(AppPreferences.Load(PreferencesPath));

        Assert.False(settings.FightReadyAtOnce);
        Assert.False(settings.ResetFightReadyAtOnceCommand.CanExecute(null));

        settings.FightReadyAtOnce = true;

        Assert.True(bots.Conduct.ReadiesAtOnce);
        Assert.False(bots.Conduct.AllowsSpectators);
        Assert.True(settings.ResetFightReadyAtOnceCommand.CanExecute(null));
        Assert.Equal("True", AppPreferences.Load(PreferencesPath).Host[FightConduct.ReadyAtOnceKey]);

        settings.ResetFightReadyAtOnceCommand.Execute(null);

        Assert.False(bots.Conduct.ReadiesAtOnce);
        Assert.DoesNotContain(FightConduct.ReadyAtOnceKey, AppPreferences.Load(PreferencesPath).Host.Keys);
    }

    [Fact]
    public async Task TheAIPlacesItselfByTheEnemiesFromTheNextFightOnceASegmentIsChosen()
    {
        var (settings, bots) = await RunningAsync(AppPreferences.Load(PreferencesPath));

        Assert.True(settings.IsFightPlacementJudged);
        Assert.False(settings.ResetFightPlacementCommand.CanExecute(null));

        settings.UseFightPlacementNearestCommand.Execute(null);

        Assert.Equal(PlacementRule.NearestEnemies, bots.Conduct.Placement);
        Assert.True(settings.IsFightPlacementNearest);
        Assert.False(settings.IsFightPlacementJudged);
        Assert.True(settings.Bots.HasChanges);
        Assert.Equal("NearestEnemies", AppPreferences.Load(PreferencesPath).Host[FightConduct.PlacementKey]);

        settings.UseFightPlacementFurthestCommand.Execute(null);

        Assert.Equal(PlacementRule.FurthestFromEnemies, bots.Conduct.Placement);
        Assert.True(settings.IsFightPlacementFurthest);
        Assert.True(settings.ResetFightPlacementCommand.CanExecute(null));

        settings.ResetFightPlacementCommand.Execute(null);

        Assert.Equal(PlacementRule.Judged, bots.Conduct.Placement);
        Assert.False(settings.Bots.HasChanges);
        Assert.DoesNotContain(FightConduct.PlacementKey, AppPreferences.Load(PreferencesPath).Host.Keys);
    }

    [Fact]
    public async Task ABoxCheckedRemembersItsOwnSettingAloneNotTheOneTheHostsCommandLineGave()
    {
        // As the host's command line would have set it.
        _play.Bots.Conduct = new FightConduct { ReadiesAtOnce = true };

        var (settings, bots) = await RunningAsync(AppPreferences.Load(PreferencesPath));

        settings.FightSpectators = true;

        Assert.True(bots.Conduct.ReadiesAtOnce);
        Assert.Equal("True", AppPreferences.Load(PreferencesPath).Host[FightConduct.SpectatorsKey]);
        Assert.DoesNotContain(FightConduct.ReadyAtOnceKey, AppPreferences.Load(PreferencesPath).Host.Keys);
    }

    [Fact]
    public async Task ThePageShowsTheConductTheHostRunsWith()
    {
        // As the host's command line would have set it.
        _play.Bots.Conduct = new FightConduct { AllowsSpectators = true, ReadiesAtOnce = true };

        var (settings, _) = await RunningAsync(AppPreferences.Load(PreferencesPath));

        Assert.True(settings.FightSpectators);
        Assert.True(settings.FightReadyAtOnce);
        Assert.True(settings.Bots.HasChanges);
    }

    [Fact]
    public void AConductChangedBeforeTheHostRanIsGivenToItsBots()
    {
        var main = new MainViewModel(new HostRunner(_ => new TaskCompletionSource<BotHostStart>().Task), _localizer, AppPreferences.Load(PreferencesPath));
        var settings = main.Settings;
        var host = TestHosts.Of(_play);

        _hosts.Add(host);
        main.Refresh();
        settings.FightSpectators = true;
        settings.Refresh(host.Services);

        Assert.True(_play.Bots.Conduct.AllowsSpectators);
        Assert.True(settings.FightSpectators);
    }

    [Fact]
    public void ThePageReadsTheConductTheAppRemembered()
    {
        var preferences = AppPreferences.Load(PreferencesPath);

        preferences.RememberHost(new FightConduct { ReadiesAtOnce = true, Placement = PlacementRule.FurthestFromEnemies }.ToConfiguration());

        var settings = new SettingsViewModel(_localizer, AppPreferences.Load(PreferencesPath), _ => { }, new Toasts());

        Assert.False(settings.FightSpectators);
        Assert.True(settings.FightReadyAtOnce);
        Assert.Equal(PlacementRule.FurthestFromEnemies, settings.FightPlacement);
    }

    [Fact]
    public async Task TheSearchFindsTheFightRowsAndTheirTextsAreInEachLanguage()
    {
        var (settings, _) = await RunningAsync(AppPreferences.Load(PreferencesPath));

        settings.Filter = "spectat";

        Assert.True(settings.IsFightsShown);
        Assert.True(settings.FightSpectatorsRow.IsShown);
        Assert.False(settings.FightReadyAtOnceRow.IsShown);
        Assert.False(settings.IsBankingShown);

        Assert.All(_texts, key =>
        {
            var english = new Localizer(Localizer.English)[key];
            var french = new Localizer(Localizer.French)[key];
            var spanish = new Localizer(Localizer.Spanish)[key];

            Assert.DoesNotContain(english, (string[])[$"[{key}]", french, spanish]);
            Assert.NotEqual($"[{key}]", french);
            Assert.NotEqual($"[{key}]", spanish);
        });
    }

    [Fact]
    public async Task ASpellChosenInTheBoxIsLeftOutOfTheAIsCastsAndTheAppRemembersItForTheHost()
    {
        var (settings, bots) = await RunningAsync(AppPreferences.Load(PreferencesPath));

        Assert.False(settings.HasExcludedSpells);
        Assert.False(settings.ResetExcludedSpellsCommand.CanExecute(null));

        settings.SpellToExclude = new OptionViewModel(TestGameData.Berserk, "Berserk (Sacrier)");
        settings.SpellToExclude = new OptionViewModel(TestPlay.BlowSpellId, "Blow");

        Assert.Null(settings.SpellToExclude);
        Assert.Equal([TestPlay.BlowSpellId, TestGameData.Berserk], settings.ExcludedSpells.Select(spell => spell.Id));
        Assert.Equal([TestPlay.BlowSpellId, TestGameData.Berserk], bots.Conduct.ExcludedSpells);
        Assert.True(settings.Bots.HasChanges);
        Assert.Equal($"{TestPlay.BlowSpellId},{TestGameData.Berserk}", AppPreferences.Load(PreferencesPath).Host[FightConduct.ExcludedSpellsKey]);

        settings.ExcludedSpells[0].RemoveCommand.Execute(null);

        Assert.Equal([TestGameData.Berserk], bots.Conduct.ExcludedSpells);
        Assert.Equal($"{TestGameData.Berserk}", AppPreferences.Load(PreferencesPath).Host[FightConduct.ExcludedSpellsKey]);

        settings.ResetExcludedSpellsCommand.Execute(null);

        Assert.Empty(bots.Conduct.ExcludedSpells);
        Assert.False(settings.Bots.HasChanges);
        Assert.DoesNotContain(FightConduct.ExcludedSpellsKey, AppPreferences.Load(PreferencesPath).Host.Keys);
    }

    [Fact]
    public void ThePageReadsTheSpellsTheAppRememberedNamedByTheirIdsBeforeTheHostRuns()
    {
        var preferences = AppPreferences.Load(PreferencesPath);

        preferences.RememberHost(new FightConduct { ExcludedSpells = [TestGameData.Berserk] }.ToConfiguration());

        var settings = new SettingsViewModel(_localizer, AppPreferences.Load(PreferencesPath), _ => { }, new Toasts());

        Assert.Equal([TestGameData.Berserk], settings.ExcludedSpells.Select(spell => spell.Id));
        Assert.Equal($"Spell {TestGameData.Berserk}", settings.ExcludedSpells[0].Name);
        Assert.False(settings.HasSpellChoices);
        Assert.True(settings.Bots.HasChanges);
    }

    [Fact]
    public void TheBoxOffersEachBreedsSpellsAndTheirPairsNamedWithTheirBreedAndTheCommonSpellsAsCommon()
    {
        using var game = new TestGameData();

        var choices = SpellChoices.Of(game.Tables, game.Texts, _localizer);

        // D634: the common spells, such as the Summoning of Chaferfu, are no breed's, and offered too.
        Assert.Equal([TestGameData.Chaferfu, TestGameData.ChaferfuLancer, TestGameData.Berserk, TestGameData.Punishment], choices.Select(choice => (int)choice.Value));
        Assert.Equal(["Summoning of Chaferfu (Common)", "Summoning of Chaferfu Lancer (Common)", "Berserk (Sacrier)", "Punishment (Sacrier)"], choices.Select(choice => choice.Name));
        Assert.Contains("Invocación de Chaferfu (Común)", SpellChoices.Of(game.Tables, game.Texts, new Localizer(Localizer.Spanish)).Select(choice => choice.Name));
        Assert.Equal("Castigo", SpellChoices.NameOf(TestGameData.Punishment, game.Tables, game.Texts, new Localizer(Localizer.Spanish)));
        Assert.Equal("Spell 1", SpellChoices.NameOf(1, game.Tables, game.Texts, _localizer));
    }
}
