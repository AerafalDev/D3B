using D3B.Extractor.Texts;

namespace D3B.Extractor.Spells;

/// <summary>A spell, a breed's or a monster's, as <c>SpellData</c> holds it, with its levels.</summary>
internal sealed class Spell
{
    public required int Id { get; init; }

    /// <summary>Gets its name, or <see langword="null"/> for the one spell naming text 0 (32,763 on 3.7.14.18).</summary>
    public required Text? Name { get; init; }

    /// <summary>Gets its description for a breed's spell, that a fight's settings show; <see langword="null"/> for the others (the owner, 2026-11-30).</summary>
    public required Text? Description { get; init; }

    /// <summary>Gets the names of the bits of <c>SpellFlags</c> it sets (ADR 0010).</summary>
    public required IReadOnlyList<string> Flags { get; init; }

    /// <summary>Gets its icon's number, the client's <c>sort_&lt;iconId&gt;</c>.</summary>
    public required int IconId { get; init; }

    /// <summary>Gets its levels, grade 1 first.</summary>
    public required IReadOnlyList<SpellLevel> Levels { get; init; }
}
