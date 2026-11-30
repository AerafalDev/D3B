using D3B.Extractor.Texts;

namespace D3B.Extractor.Items;

/// <summary>A type of item, such as wood, as <c>ItemTypeData</c> holds it.</summary>
internal sealed class ItemType
{
    public required int Id { get; init; }

    public required Text Name { get; init; }

    /// <summary>Gets the inventory's tab its items are shown in, 0 to 5 on 3.7.13.17, guessed from its types' names only.</summary>
    public required int CategoryId { get; init; }

    /// <summary>Gets its super type, 2 for the 13 types of weapons.</summary>
    public required int SuperTypeId { get; init; }

    /// <summary>Gets the zone an item of the type hits, as the client writes it, such as <c>P</c> or <c>T1,10,1</c>, or <see langword="null"/> for none: the 13 weapons' types and the soul stones' and nets' (3.7.14.18).</summary>
    public required string? RawZone { get; init; }
}
