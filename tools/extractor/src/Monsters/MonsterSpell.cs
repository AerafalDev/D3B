namespace D3B.Extractor.Monsters;

/// <summary>A spell a monster casts, with the spell's grade at its grades, as its <c>spells</c> and <c>spellGrades</c> list it.</summary>
internal sealed class MonsterSpell
{
    public required int SpellId { get; init; }

    /// <summary>Gets the client's pairs, as it writes them: the spell's grade, and the level of the monster's grade it is cast at, or <see langword="null"/> where the client writes none.</summary>
    /// <remarks>One pair a grade, in order and of its level, on 13,427 of 14,489 spells; the 1,062 others have more pairs than grades, some of no level (3.7.14.18): the fight workstream's to read.</remarks>
    public required IReadOnlyList<(int Grade, int? Level)> Grades { get; init; }
}
