namespace D3B.Extractor.Spells;

/// <summary>A level of a spell, its grade's rules of casting, as <c>SpellLevelData</c> holds it.</summary>
/// <remarks>Its preview zones and <c>spellBreed</c>, of no meaning measured, are left out.</remarks>
internal sealed class SpellLevel
{
    /// <summary>Gets its id, which the server and the states name.</summary>
    public required int Id { get; init; }

    public required int ApCost { get; init; }

    public required int MinRange { get; init; }

    public required int Range { get; init; }

    /// <summary>Gets its chance of a critical hit in percent, 0 for none, -1 on one level.</summary>
    public required int CriticalHitProbability { get; init; }

    /// <summary>Gets how many of its effects a target may hold at once, 0 or -1 for no limit.</summary>
    public required int MaxStack { get; init; }

    public required int MaxCastPerTurn { get; init; }

    public required int MaxCastPerTarget { get; init; }

    public required int MaxGlobalCastPerTurn { get; init; }

    public required int MaxGlobalCastPerTarget { get; init; }

    /// <summary>Gets the turns between two casts.</summary>
    public required int MinCastInterval { get; init; }

    public required int InitialCooldown { get; init; }

    public required int GlobalCooldown { get; init; }

    /// <summary>Gets the least level of a character to cast it.</summary>
    public required int MinPlayerLevel { get; init; }

    /// <summary>Gets the client's criterion on the caster's states, such as <c>HS=7105|HS=7106</c>, or <see langword="null"/> for none.</summary>
    public required string? StatesCriterion { get; init; }

    public required bool IgnorePrisonGlyph { get; init; }

    /// <summary>Gets the names of the bits of <c>SpellLevelFlags</c> it sets, such as <c>castInLine</c> (ADR 0010).</summary>
    public required IReadOnlyList<string> Flags { get; init; }

    /// <summary>Gets its effects, in the client's order.</summary>
    public required IReadOnlyList<SpellEffect> Effects { get; init; }

    /// <summary>Gets its effects on a critical hit, in the client's order: none on most levels.</summary>
    public required IReadOnlyList<SpellEffect> CriticalEffects { get; init; }
}
