using CommunityToolkit.Mvvm.Input;

namespace D3B.App.ViewModels.AppSettings;

/// <summary>A spell the AI never casts, shown as a chip that takes it out of the list (D621).</summary>
internal sealed partial class ExcludedSpellViewModel
{
    private readonly Action<ExcludedSpellViewModel> _remove;

    /// <summary>Gets the spell's id.</summary>
    public int Id { get; }

    /// <summary>Gets the spell's name, with its breed once the host has the game's values.</summary>
    public string Name { get; }

    /// <summary>Initializes a new instance of the <see cref="ExcludedSpellViewModel"/> class.</summary>
    /// <param name="id">The spell's id.</param>
    /// <param name="name">The spell's name.</param>
    /// <param name="remove">What takes it out of the list.</param>
    public ExcludedSpellViewModel(int id, string name, Action<ExcludedSpellViewModel> remove)
    {
        Id = id;
        Name = name;
        _remove = remove;
    }

    [RelayCommand]
    private void Remove()
    {
        _remove(this);
    }
}
