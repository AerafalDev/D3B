namespace D3B.Extractor.Breeds;

/// <summary>A wall two bombs draw between them, as <c>SpellBombWallData</c> holds it.</summary>
internal sealed class SpellBombWall
{
    public required int Id { get; init; }

    /// <summary>Gets the spell the wall casts on who crosses it.</summary>
    public required int SpellId { get; init; }

    /// <summary>Gets its colour, as the client's RGB number.</summary>
    public required int Color { get; init; }

    /// <summary>Gets whether it is drawn only in line.</summary>
    public required bool Linear { get; init; }

    /// <summary>Gets the least cells between the two bombs.</summary>
    public required int MinHop { get; init; }

    /// <summary>Gets the most cells between the two bombs.</summary>
    public required int MaxHop { get; init; }
}
