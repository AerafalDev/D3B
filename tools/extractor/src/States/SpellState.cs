using D3B.Extractor.Texts;

namespace D3B.Extractor.States;

/// <summary>A state a fighter is in, such as Pesanteur or a Pandawa's Saoul, as <c>SpellStateData</c> holds it.</summary>
internal sealed class SpellState
{
    public required int Id { get; init; }

    public required Text Name { get; init; }

    /// <summary>Gets its description, or <see langword="null"/> for none (4,317 states on 3.7.14.18).</summary>
    public required Text? Description { get; init; }

    /// <summary>Gets the names of its flags it sets, the client's own field names, in the order of <see cref="StateTables.Flags"/>.</summary>
    public required IReadOnlyList<string> Flags { get; init; }

    /// <summary>Gets the kinds of what it does, as the client lists them for its tooltip.</summary>
    public required IReadOnlyList<StateEffect> Effects { get; init; }

    /// <summary>Gets the name of its icon as the client writes it, such as <c>stateImmobilization</c>, or <see langword="null"/> for none.</summary>
    public required string? Icon { get; init; }

    /// <summary>Gets the spell level it names, or <see langword="null"/> for none.</summary>
    public required int? SpellLevelId { get; init; }
}
