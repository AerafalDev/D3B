using System.Collections.ObjectModel;
using CommunityToolkit.Mvvm.ComponentModel;
using D3B.Bot.Fighting;
using D3B.Bot.Settings;

namespace D3B.App.ViewModels.Settings;

/// <summary>Items, each with how many of it, such as a fight for items' goals (D613): added from a box that searches them by name, each amount typed, removed; an item no monster drops, or drops only under a condition, marked (D615).</summary>
internal sealed partial class ItemAmountsFieldViewModel : SettingFieldViewModel
{
    private IReadOnlyList<OptionViewModel> _options;

    /// <summary>Gets the items, in order, each with its amount.</summary>
    public ObservableCollection<ItemAmountViewModel> Items { get; } = [];

    /// <summary>Gets whether the list holds no item.</summary>
    [ObservableProperty]
    public partial bool IsEmpty { get; private set; } = true;

    /// <summary>Gets the items offered and not chosen yet.</summary>
    [ObservableProperty]
    public partial IReadOnlyList<OptionViewModel> Available { get; private set; } = [];

    /// <summary>Gets or sets the item to add: chosen, it is added at the end at the least amount, and the box empties again.</summary>
    [ObservableProperty]
    public partial OptionViewModel? ToAdd { get; set; }

    /// <summary>Gets or sets what is typed in the box.</summary>
    [ObservableProperty]
    public partial string? Search { get; set; }

    /// <summary>Gets whether the host has the game's values to offer.</summary>
    public bool HasGame => Editor.Game is not null;

    /// <inheritdoc/>
    public override bool IsWide => true;

    /// <summary>Gets the least amount an item takes.</summary>
    public decimal Minimum => Definition.Minimum ?? 1;

    /// <summary>Gets the most amount an item takes.</summary>
    public decimal Maximum => Definition.Maximum ?? int.MaxValue;

    /// <summary>Initializes a new instance of the <see cref="ItemAmountsFieldViewModel"/> class.</summary>
    /// <param name="definition">The setting.</param>
    /// <param name="editor">The editor it belongs to.</param>
    public ItemAmountsFieldViewModel(SettingDefinition definition, SettingsEditor editor)
        : base(definition, editor)
    {
        _options = editor.OptionsOf(definition, null);
        ReadItems();
    }

    /// <inheritdoc/>
    public override void Relabel()
    {
        base.Relabel();
        _options = Editor.OptionsOf(Definition, null);
        ReadItems();
    }

    /// <summary>Removes an item.</summary>
    /// <param name="index">Its place.</param>
    public void Remove(int index)
    {
        var values = Values();

        if (index < 0 || index >= values.Count)
            return;

        values.RemoveAt(index);
        Write(values);
        ReadItems();
    }

    /// <summary>Gives an item another amount, the row staying as it is while it is typed.</summary>
    /// <param name="index">Its place.</param>
    /// <param name="amount">How many of it.</param>
    public void SetAmount(int index, int amount)
    {
        var values = Values();

        if (index < 0 || index >= values.Count || values[index].Amount == amount)
            return;

        values[index] = values[index] with { Amount = amount };
        Write(values);
    }

    private List<ItemAmount> Values()
    {
        return [.. Definition.GetValues(Draft).Cast<ItemAmount>()];
    }

    private OptionViewModel OptionOf(int itemId)
    {
        return _options.FirstOrDefault(option => (int)option.Value == itemId) ?? Editor.OptionOf(Definition, itemId);
    }

    // What the editor says of a goal whose item no monster living in the world drops, or drops only under a condition (D615).
    private string? WarningOf(int itemId)
    {
        return Editor.Game?.ReachOf(itemId) switch
        {
            DropReach.None => Editor.Localizer["GoalNotDropped"],
            DropReach.Conditional => Editor.Localizer["GoalDroppedUnderCondition"],
            _ => null,
        };
    }

    private void ReadItems()
    {
        var values = Values();

        Items.Clear();

        for (var index = 0; index < values.Count; index++)
            Items.Add(new ItemAmountViewModel(this, OptionOf(values[index].ItemId), index, values[index].Amount, WarningOf(values[index].ItemId)));

        var chosen = values.Select(value => value.ItemId).ToHashSet();

        Available = [.. _options.Where(option => !chosen.Contains((int)option.Value))];
        IsEmpty = Items.Count == 0;
    }

    partial void OnToAddChanged(OptionViewModel? value)
    {
        if (value is null)
            return;

        Write((List<ItemAmount>)[.. Values(), new ItemAmount((int)value.Value, (int)Minimum)]);
        ReadItems();
        Quiet(() =>
        {
            ToAdd = null;
            Search = "";
        });
    }
}
