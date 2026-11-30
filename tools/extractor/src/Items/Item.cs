using D3B.Extractor.Texts;

namespace D3B.Extractor.Items;

/// <summary>An item, anything a character can carry, as <c>ItemData</c> and <c>WeaponData</c> hold it.</summary>
internal sealed class Item
{
    public required int Id { get; init; }

    public required Text Name { get; init; }

    public required int TypeId { get; init; }

    public required int Level { get; init; }

    public required int IconId { get; init; }

    /// <summary>Gets the client's criterion to use or wear it, its <c>criterions</c> as written, such as a net's <c>PJ&gt;79,99</c>, or <see langword="null"/> for none: the bot's to read.</summary>
    public required string? Criterion { get; init; }

    /// <summary>Gets its effects, in the client's order.</summary>
    public required IReadOnlyList<ItemEffect> Effects { get; init; }

    /// <summary>Gets a weapon's blow, or <see langword="null"/> for an item that is no weapon.</summary>
    public required Weapon? Weapon { get; init; }
}
