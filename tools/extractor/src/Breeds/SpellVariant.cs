namespace D3B.Extractor.Breeds;

/// <summary>A pair of a breed's spells, of which a character uses one at a time, as <c>SpellVariantData</c> holds it.</summary>
internal sealed class SpellVariant
{
    public required int Id { get; init; }

    /// <summary>Gets its breed: 1 to 18 and 20, and 19 for the 13 pairs every character has, which <c>breeds.json</c> lacks.</summary>
    public required int BreedId { get; init; }

    /// <summary>Gets its two spells, in the client's order: the first is the breed's own of <c>breedSpellsId</c>.</summary>
    public required IReadOnlyList<int> SpellIds { get; init; }
}
