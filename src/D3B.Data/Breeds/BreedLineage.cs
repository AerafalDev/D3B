using System.Runtime.InteropServices;

namespace D3B.Data.Breeds;

/// <summary>A lineage a character of a breed follows, from the client's <c>BreedLineagesDataRoot</c>, new in 3.8.</summary>
/// <remarks>
/// Client 3.8.2.5 lists six, all the Bellaphone's (breed 21), each with six spells by the lineage's level (D608). Its spells
/// are a slice of <see cref="BreedCatalog.LineageSpells"/>; its look, colours and experience are left out. Unmanaged and
/// packed, as <see cref="Breed"/>.
/// </remarks>
[StructLayout(LayoutKind.Sequential, Pack = 1)]
public readonly struct BreedLineage
{
    /// <summary>Gets the lineage's identifier.</summary>
    public int Id { get; init; }

    /// <summary>Gets the breed it belongs to.</summary>
    public int BreedId { get; init; }

    /// <summary>Gets the text of its name.</summary>
    public int NameId { get; init; }

    /// <summary>Gets the index of its first spell in <see cref="BreedCatalog.LineageSpells"/>.</summary>
    public int FirstSpell { get; init; }

    /// <summary>Gets how many spells it gives.</summary>
    public byte SpellCount { get; init; }
}
