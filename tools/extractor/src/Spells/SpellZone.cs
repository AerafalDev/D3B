namespace D3B.Extractor.Spells;

/// <summary>The cells an effect of a level touches around the cell cast on, as an effect's <c>zoneDescr</c> holds it.</summary>
/// <remarks>How each shape covers the map is the fight workstream's (<c>main:docs/client.md</c>, "Zones", D187, D473).</remarks>
internal sealed class SpellZone
{
    /// <summary>Gets its shape, the name of its <c>SpellZoneShape</c> in camelCase, such as <c>point</c> or <c>cross</c>.</summary>
    public required string Shape { get; init; }

    /// <summary>Gets its size, the client's <c>param1</c>.</summary>
    public required int Size { get; init; }

    /// <summary>Gets its least size, the client's <c>param2</c>: a ring's hole, or a line from the caster's count.</summary>
    public required int MinSize { get; init; }

    /// <summary>Gets the cells of a custom zone or a whole map's, by their ids, or none.</summary>
    public required IReadOnlyList<int> Cells { get; init; }

    /// <summary>Gets how much the damage falls, in percent, a step from the centre.</summary>
    public required int DamageDecreaseStepPercent { get; init; }

    /// <summary>Gets over how many steps at most the damage falls.</summary>
    public required int MaxDamageDecreaseApplyCount { get; init; }

    public required bool StopAtTarget { get; init; }

    /// <summary>Gets the direction it is forced in, 0 to 7, or -1 for none.</summary>
    public required int ForcedDirection { get; init; }

    public required bool IncludeCarried { get; init; }

    public required bool OnlyInSightLine { get; init; }
}
