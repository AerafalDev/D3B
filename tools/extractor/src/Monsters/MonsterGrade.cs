namespace D3B.Extractor.Monsters;

/// <summary>What a grade of a monster is in a fight, as its <c>grades</c> list it: what a hunt and the fight's AI weigh before engaging.</summary>
/// <remarks>The server gives a fighter its own values in a fight; these are the grade's own (<c>main:docs/client.md</c>, "Lua formulas").</remarks>
internal sealed class MonsterGrade
{
    public required int LifePoints { get; init; }

    public required int ActionPoints { get; init; }

    public required int MovementPoints { get; init; }

    /// <summary>Gets its resistances in percent, neutral, earth, fire, water and air: the client's <c>reductionNeutral</c> to <c>reductionAir</c>.</summary>
    public required IReadOnlyList<int> Resistances { get; init; }

    /// <summary>Gets its flat resistances, neutral, earth, fire, water and air: the client's <c>reductionNeutralFlat</c> to <c>reductionAirFlat</c>.</summary>
    public required IReadOnlyList<int> FlatResistances { get; init; }

    /// <summary>Gets the spell level it casts as the fight starts, or <see langword="null"/> for none.</summary>
    public required int? StartingSpellLevelId { get; init; }
}
