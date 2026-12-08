using System.Runtime.InteropServices;

namespace D3B.Data.Breeds;

/// <summary>A spell's level a lineage gives at one of its levels, from the client's <c>lineageSpells</c>.</summary>
/// <remarks>
/// In client 3.8.2.5 each lineage gives at its first level a spell of one grade, its Bellaura, kept for the levels above, then
/// at each level from 2 to 6 the next grade of one spell; every grade of those spells asks the character's level 1 alone, so
/// the lineage's level, not the character's, sets the grade (D607). Unmanaged and packed, as <see cref="Breed"/>.
/// </remarks>
[StructLayout(LayoutKind.Sequential, Pack = 1)]
public readonly struct BreedLineageSpell
{
    /// <summary>Gets the spell.</summary>
    public int SpellId { get; init; }

    /// <summary>Gets the spell's level the lineage gives.</summary>
    public int SpellLevelId { get; init; }

    /// <summary>Gets the lineage's level that gives it.</summary>
    public byte LineageLevel { get; init; }

    /// <summary>Gets whether the character has it from the lineage's start.</summary>
    public bool IsStartingSpell { get; init; }

    /// <summary>Gets whether the character keeps it at the lineage's higher levels.</summary>
    public bool KeptForHigherLevels { get; init; }
}
