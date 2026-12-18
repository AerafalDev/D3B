using System.Text.Json.Nodes;
using D3B.Bot.Activities;
using D3B.Bot.Inventory;
using D3B.Bot.Runtime;
using D3B.Bot.Settings;
using D3B.Core.Modules;
using Microsoft.Extensions.DependencyInjection;

namespace D3B.Bot.Fighting;

/// <summary>Fighting monsters, the activity made as harvesting is (D236): the groups a profile chooses, found and attacked through a zone, each fight played by the AI (D244).</summary>
/// <remarks>Registers <see cref="FightActivity"/> as <c>fight</c>, with a preset, "Automatic fight", which D3B stores once as a profile (D168), and <see cref="FightPreviews"/>, which the app's profile editor asks (D245). Requires the bots module.</remarks>
public sealed class FightingModule : IModule
{
    /// <summary>The activity's id in the host's catalogue, which profiles name.</summary>
    public const string ActivityId = "fight";

    // As many as a character gathers in weeks of fights: a typo of a zero more is still caught.
    private const int MostOfAGoal = 100_000;

    /// <summary>Registers what the module brings, for a host that builds its services apart, such as a test's.</summary>
    /// <param name="services">The host's services, which hold the installed build's world and tables.</param>
    public static void Register(IServiceCollection services)
    {
        ArgumentNullException.ThrowIfNull(services);

        services.AddSingleton<FightPreviews>();
        services.AddActivity<FightActivity, FightSettings>(ActivityId, FightTexts.Text("Name"), Describe);
    }

    private static void Describe(ActivitySettingsBuilder<FightSettings> settings)
    {
        settings.Section(FightTexts.Text("SectionWhat"));
        settings.Choice(s => s.Mode, FightTexts.Text("Mode"), mode => FightTexts.Text($"Mode{mode}")).Help(FightTexts.Text("ModeHelp"));
        settings.Monsters(s => s.Monsters, FightTexts.Text("Monsters"))
            .Help(FightTexts.Text("MonstersHelp"))
            .VisibleWhen(s => s.Mode is FightMode.Chosen);
        settings.MonsterFamilies(s => s.Families, FightTexts.Text("Families"))
            .Help(FightTexts.Text("FamiliesHelp"))
            .VisibleWhen(s => s.Mode is FightMode.Chosen);
        settings.ItemAmounts(s => s.Goals, FightTexts.Text("Goals"), MostOfAGoal)
            .Help(FightTexts.Text("GoalsHelp"))
            .VisibleWhen(s => s.Mode is FightMode.Items);
        settings.Monsters(s => s.Excluded, FightTexts.Text("Excluded"))
            .Excluding()
            .Help(FightTexts.Text("ExcludedHelp"))
            .Advanced();
        settings.Number(s => s.LeastMonsters, FightTexts.Text("LeastMonsters"), 1, 8).Unit(FightTexts.Text("MonstersUnit")).Advanced();
        settings.Number(s => s.MostMonsters, FightTexts.Text("MostMonsters"), 1, 8).Unit(FightTexts.Text("MonstersUnit")).Advanced();

        settings.Section(FightTexts.Text("SectionWhere"));
        settings.Choice(s => s.Place, FightTexts.Text("Place"), place => FightTexts.Text($"Place{place}")).Help(FightTexts.Text("PlaceHelp"));
        settings.Number(s => s.Rotation, FightTexts.Text("Rotation"), 1, PlaceRotation.PoolSize)
            .Unit(FightTexts.Text("RotationUnit"))
            .Help(FightTexts.Text("RotationHelp"))
            .Advanced()
            .VisibleWhen(s => s.Place is FightPlace.Automatic);
        settings.Area(s => s.Area, FightTexts.Text("Area"))
            .Help(FightTexts.Text("AreaHelp"))
            .VisibleWhen(s => s.Place is FightPlace.Chosen);
        settings.SubAreas(s => s.SubAreas, FightTexts.Text("SubAreas"))
            .Within(s => s.Area)
            .SuggestedByMonsters(ChosenIn)
            .Help(FightTexts.Text("SubAreasHelp"))
            .VisibleWhen(s => s.Place is FightPlace.Chosen);
        settings.Zone(s => s.Zone, FightTexts.Text("Zone"))
            .Help(FightTexts.Text("ZoneHelp"))
            .VisibleWhen(s => s.Place is FightPlace.Zone);
        settings.Flag(s => s.IsolatedMaps, FightTexts.Text("IsolatedMaps")).Help(FightTexts.Text("IsolatedMapsHelp")).Advanced();
        settings.Flag(s => s.UseZaaps, FightTexts.Text("UseZaaps")).Help(FightTexts.Text("UseZaapsHelp")).Advanced();
        settings.Number(s => s.ZaapSaving, FightTexts.Text("ZaapSaving"), 1, 30).Unit(FightTexts.Text("ZaapSavingUnit")).Advanced().VisibleWhen(s => s.UseZaaps);

        // Going on full (D578) leaves the rest of the banking out.
        settings.Section(FightTexts.Text("SectionBank"));
        settings.Flag(s => s.GoOnFull, FightTexts.Text("GoOnFull")).Help(FightTexts.Text("GoOnFullHelp"));
        settings.Flag(s => s.OwnBanking, FightTexts.Text("OwnBanking")).Help(FightTexts.Text("OwnBankingHelp")).Advanced().VisibleWhen(s => !s.GoOnFull);
        settings.Number(s => s.FullAt, FightTexts.Text("FullAt"), 50, 100).Percent().Advanced().VisibleWhen(s => s.OwnBanking && !s.GoOnFull);
        settings.Choice(s => s.Deposit, FightTexts.Text("Deposit"), deposit => FightTexts.Text($"Deposit{deposit}")).VisibleWhen(s => !s.GoOnFull);
        settings.Flag(s => s.KeepEquipment, FightTexts.Text("KeepEquipment")).Help(FightTexts.Text("KeepEquipmentHelp")).VisibleWhen(s => !s.GoOnFull);
        settings.ItemTypes(s => s.KeptTypes, FightTexts.Text("KeptTypes")).Help(FightTexts.Text("KeptTypesHelp")).Advanced().VisibleWhen(s => !s.GoOnFull);
        settings.Items(s => s.KeptItems, FightTexts.Text("KeptItems")).Help(FightTexts.Text("KeptItemsHelp")).Advanced().VisibleWhen(s => !s.GoOnFull);

        settings.Section(FightTexts.Text("SectionCare"));
        settings.Flag(s => s.Heal, FightTexts.Text("Heal"));
        settings.Number(s => s.HealBelow, FightTexts.Text("HealBelow"), 10, 95)
            .Percent()
            .VisibleWhen(s => s.Heal);
        settings.Items(s => s.Food, FightTexts.Text("Food"))
            .Ordered()
            .OfItemTypes([.. Food.Types])
            .Help(FightTexts.Text("FoodHelp"))
            .Advanced()
            .VisibleWhen(s => s.Heal);

        settings.Flag(s => s.FarmAnomalyFragments, FightTexts.Text("FarmAnomalyFragments"))
            .Help(FightTexts.Text("FarmAnomalyFragmentsHelp"));

        settings.Flag(s => s.CaptureMounts, FightTexts.Text("CaptureMounts")).Help(FightTexts.Text("CaptureMountsHelp"));
        settings.Flag(s => s.CaptureDragodindes, FightTexts.Text("CaptureDragodindes")).VisibleWhen(s => s.CaptureMounts);
        settings.Flag(s => s.CaptureMuldos, FightTexts.Text("CaptureMuldos")).VisibleWhen(s => s.CaptureMounts);
        settings.Flag(s => s.CaptureVolkornes, FightTexts.Text("CaptureVolkornes")).VisibleWhen(s => s.CaptureMounts);
        settings.Flag(s => s.CaptureSouls, FightTexts.Text("CaptureSouls")).Help(FightTexts.Text("CaptureSoulsHelp"));

        settings.Choice(s => s.ChallengeReward, FightTexts.Text("ChallengeReward"), reward => FightTexts.Text($"ChallengeReward{reward}"))
            .Help(FightTexts.Text("ChallengeRewardHelp"));
        settings.Choice(s => s.Challenges, FightTexts.Text("Challenges"), play => FightTexts.Text($"Challenges{play}"))
            .Help(FightTexts.Text("ChallengesHelp"));
        settings.Flag(s => s.Mule, FightTexts.Text("Mule")).Help(FightTexts.Text("MuleHelp"));
        settings.Choice(s => s.AfterLostFight, FightTexts.Text("AfterLostFight"), after => FightTexts.Text($"AfterLostFight{after}"))
            .Help(FightTexts.Text("AfterLostFightHelp"))
            .Advanced();
        settings.Flag(s => s.RestartAfterFailure, FightTexts.Text("RestartAfterFailure")).Help(FightTexts.Text("RestartAfterFailureHelp")).Advanced();

        settings.Rule(s => s.Mode is not FightMode.Chosen || ChosenMonsters.Any(s), FightTexts.Text("RuleMonsters"));
        settings.Rule(s => s.Mode is not FightMode.Items || s.Goals.Count > 0, FightTexts.Text("RuleGoals"));
        settings.Rule(s => s.Place is not FightPlace.Chosen || s.Area is not null || s.SubAreas.Count > 0, FightTexts.Text("RuleWhere"));
        settings.Rule(s => s.Place is not FightPlace.Zone || s.Zone.Length > 0, FightTexts.Text("RuleZone"));
        settings.Rule(s => s.LeastMonsters <= s.MostMonsters, FightTexts.Text("RuleSize"));
        settings.Preview((s, services, players) => services.GetRequiredService<FightPreviews>().Of(s, players));

        settings.Preset("auto", FightTexts.Text("PresetAuto"), _ => { });
        settings.ReadsEarlier(KeepOwnBanking);
    }

    // Before D405 a profile's share of pods was its own: one that stored it keeps banking by it.
    private static void KeepOwnBanking(FightSettings settings, JsonObject stored)
    {
        if (!stored.ContainsKey(nameof(FightSettings.OwnBanking)) && stored.ContainsKey(nameof(FightSettings.FullAt)))
            settings.OwnBanking = true;
    }

    private static IReadOnlyList<int> ChosenIn(FightSettings settings, GameReferences game)
    {
        // The monsters chosen and those of the families chosen, whose sub-areas come first; none while the groups are the character's level's.
        if (settings.Mode is not FightMode.Chosen)
            return [];

        return [.. settings.Monsters.Concat(settings.Families.SelectMany(game.MonstersOfFamily)).Distinct()];
    }

    /// <inheritdoc/>
    public void Build(BotBuilder bot)
    {
        ArgumentNullException.ThrowIfNull(bot);

        bot.AddModule<BotsModule>();
        Register(bot.Services);
    }
}
