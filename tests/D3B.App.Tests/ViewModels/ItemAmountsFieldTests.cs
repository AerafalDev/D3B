using D3B.App.Localization;
using D3B.App.ViewModels.Settings;
using D3B.Bot.Activities;
using D3B.Bot.Localization;
using D3B.Bot.Settings;
using D3B.Bot.Tests.Settings;
using D3B.Data.Monsters;
using Microsoft.Extensions.DependencyInjection;

namespace D3B.App.Tests.ViewModels;

/// <summary>The field of a fight for items' goals (D605): each item with its amount, and a mark on one no monster drops plainly (D607).</summary>
[UiThread]
public sealed class ItemAmountsFieldTests
{
    private static readonly string[] _criteria = ["", "Qa=10"];

    private static (SettingsEditor Editor, ItemAmountsFieldViewModel Field, TestSettings Draft) Edit(TestSettings draft)
    {
        var services = new ServiceCollection();

        services.AddActivity<SettingsActivity, TestSettings>("test", LocalizedText.Invariant("Test"), settings =>
        {
            settings.ItemAmounts(s => s.Goals, LocalizedText.Invariant("Goals"), 1_000);
        });

        var definition = Assert.Single(services.Select(descriptor => descriptor.ImplementationInstance).OfType<ActivityDefinition>());

        // The larva drops ashes plainly, the tofu chestnuts only under a quest's condition; no monster drops iron.
        var monsters = new MonsterCatalog(
            new Monster[] { new() { Id = TestReferences.Tofu, FirstGrade = 0, GradeCount = 1 }, new() { Id = TestReferences.Larva, FirstGrade = 1, GradeCount = 1 } },
            new MonsterGrade[] { new() { Grade = 1, Level = 1 }, new() { Grade = 1, Level = 10 } },
            Array.Empty<MonsterSpell>(),
            Array.Empty<byte>(),
            Array.Empty<MonsterRatio>(),
            Array.Empty<MonsterRace>(),
            Array.Empty<MonsterRace>());
        var drops = new DropCatalog(
            new MonsterDrop[] { new() { MonsterId = TestReferences.Tofu, ItemId = TestReferences.Chestnut, Grade1 = 5, Criterion = 1 }, new() { MonsterId = TestReferences.Larva, ItemId = TestReferences.Ash, Grade1 = 30 } },
            _criteria);
        var game = new GameReferences(TestReferences.Atlas(), TestReferences.Jobs(), TestReferences.Items(), monsters: monsters, drops: () => drops);
        var localizer = new Localizer(Localizer.English);
        var editor = new SettingsEditor(definition.Settings, draft, game, new GameNames(null, localizer), localizer);

        return (editor, Assert.IsType<ItemAmountsFieldViewModel>(Assert.Single(editor.Sections.SelectMany(section => section.Fields))), draft);
    }

    [Fact]
    public void AnItemAddedComesAtTheLeastAmountWhichIsTypedThenRemoved()
    {
        var (editor, field, draft) = Edit(new TestSettings());

        Assert.True(field.IsEmpty);
        Assert.True(field.IsWide);

        field.ToAdd = field.Available.Single(option => (int)option.Value == TestReferences.Ash);

        Assert.Equal([new ItemAmount(TestReferences.Ash, 1)], draft.Goals);
        Assert.DoesNotContain(field.Available, option => (int)option.Value == TestReferences.Ash);
        Assert.Null(field.ToAdd);

        field.Items[0].Amount = 750;

        Assert.Equal([new ItemAmount(TestReferences.Ash, 750)], draft.Goals);
        Assert.False(editor.HasProblems);

        field.Items[0].RemoveCommand.Execute(null);

        Assert.Empty(draft.Goals);
        Assert.True(field.IsEmpty);
    }

    [Fact]
    public void AnItemNoMonsterDropsOrDropsOnlyUnderAConditionIsMarked()
    {
        var (_, field, _) = Edit(new TestSettings { Goals = [new(TestReferences.Ash, 50), new(TestReferences.Chestnut, 750), new(TestReferences.Iron, 1_225)] });

        Assert.Equal([50m, 750m, 1_225m], field.Items.Select(item => item.Amount));
        Assert.Null(field.Items[0].Warning);
        Assert.Equal("It drops only under a condition the bot cannot check, such as a quest's: counted at its chance.", field.Items[1].Warning);
        Assert.Equal("No monster that lives in the world drops it: the hunt will set it aside.", field.Items[2].Warning);
    }
}
