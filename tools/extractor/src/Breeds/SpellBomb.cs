namespace D3B.Extractor.Breeds;

/// <summary>A Roublard's bomb, keyed by its monster, as <c>SpellBombData</c> holds it.</summary>
internal sealed class SpellBomb
{
    /// <summary>Gets its id, the monster the bomb is.</summary>
    public required int Id { get; init; }

    /// <summary>Gets the spell it casts when another bomb's explosion reaches it.</summary>
    public required int ChainReactionSpellId { get; init; }

    /// <summary>Gets the spell it casts when it explodes.</summary>
    public required int ExplodSpellId { get; init; }

    /// <summary>Gets the wall it draws with a bomb of its kind, an id of <c>spell-bomb-walls.json</c>.</summary>
    public required int WallId { get; init; }

    public required int InstantSpellId { get; init; }

    /// <summary>Gets the client's <c>comboCoeff</c>, 100 on one bomb, 0 on the others.</summary>
    public required int ComboCoeff { get; init; }
}
