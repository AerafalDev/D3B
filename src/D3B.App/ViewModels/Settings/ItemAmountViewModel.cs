using CommunityToolkit.Mvvm.ComponentModel;
using CommunityToolkit.Mvvm.Input;

namespace D3B.App.ViewModels.Settings;

/// <summary>An item of a list with an amount each, at its place, its amount typed, or removed (D613).</summary>
internal sealed partial class ItemAmountViewModel : ObservableObject
{
    private readonly ItemAmountsFieldViewModel _list;
    private readonly bool _shown;

    /// <summary>Gets the item.</summary>
    public OptionViewModel Option { get; }

    /// <summary>Gets its place, from 0.</summary>
    public int Index { get; }

    /// <summary>Gets or sets how many of it; emptied, the amount written stays.</summary>
    [ObservableProperty]
    public partial decimal? Amount { get; set; }

    /// <summary>Gets the least amount it takes.</summary>
    public decimal Minimum => _list.Minimum;

    /// <summary>Gets the most amount it takes.</summary>
    public decimal Maximum => _list.Maximum;

    /// <summary>Gets what the list warns of it, such as an item no monster drops, if anything.</summary>
    public string? Warning { get; }

    /// <summary>Gets whether the list warns of it.</summary>
    public bool HasWarning => Warning is not null;

    /// <summary>Initializes a new instance of the <see cref="ItemAmountViewModel"/> class.</summary>
    /// <param name="list">The list it belongs to.</param>
    /// <param name="option">The item.</param>
    /// <param name="index">Its place.</param>
    /// <param name="amount">How many of it.</param>
    /// <param name="warning">What the list warns of it, if anything.</param>
    public ItemAmountViewModel(ItemAmountsFieldViewModel list, OptionViewModel option, int index, int amount, string? warning)
    {
        _list = list;
        Option = option;
        Index = index;
        Warning = warning;
        Amount = amount;
        _shown = true;
    }

    [RelayCommand]
    private void Remove()
    {
        _list.Remove(Index);
    }

    partial void OnAmountChanged(decimal? value)
    {
        // The amount the row is built with is the settings' own: only one typed since is written.
        if (_shown && value is { } amount)
            _list.SetAmount(Index, (int)Math.Round(Math.Clamp(amount, Minimum, Maximum)));
    }
}
