namespace D3B.Extractor.Items;

/// <summary>What a weapon adds to its item to strike, as <c>WeaponData</c> holds it: the blow's rules, its effects being the item's.</summary>
/// <remarks>The zone a blow hits is its type's <see cref="ItemType.RawZone"/> (<c>main:docs/client.md</c>, "Items"; D219, D220).</remarks>
internal sealed class Weapon
{
    public required int ApCost { get; init; }

    public required int MinRange { get; init; }

    public required int Range { get; init; }

    public required bool CastInLine { get; init; }

    public required bool CastInDiagonal { get; init; }

    public required bool CastTestLos { get; init; }

    public required int CriticalHitProbability { get; init; }

    /// <summary>Gets the damage a critical blow adds.</summary>
    public required int CriticalHitBonus { get; init; }

    public required int MaxCastPerTurn { get; init; }
}
