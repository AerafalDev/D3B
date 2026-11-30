using D3B.Extractor.Texts;

namespace D3B.Extractor.Effects;

/// <summary>An effect, such as a blow's water damage or a boost of action points, as <c>EffectData</c> holds it.</summary>
/// <remarks>
/// A spell's level names its effects by this id, the client's <c>ActionId</c>. What an effect does in a fight (damage,
/// heal, boost, summon, a state set) is derived from it in Rust, by the fight workstream.
/// </remarks>
internal sealed class Effect
{
    public required int Id { get; init; }

    /// <summary>Gets the name of its <c>ActionId</c> in camelCase, such as <c>characterLifePointsLostFromWater</c>, or <see langword="null"/> for the 4 effects the enum does not name (3.7.14.18).</summary>
    public required string? Action { get; init; }

    /// <summary>Gets the client's template of its text, such as <c>#1{~1~2 à }#2 (dommages Eau)</c>, or <see langword="null"/> for none (27 effects).</summary>
    public required Text? Description { get; init; }

    /// <summary>Gets the characteristic it changes, as the client writes it: 0 is the hit points, and also what the effects that change no characteristic name.</summary>
    public required int CharacteristicId { get; init; }

    /// <summary>Gets how it changes its characteristic, <c>+</c>, <c>-</c> or <c>/</c>, or <see langword="null"/> for none.</summary>
    public required string? Operator { get; init; }

    public required int CategoryId { get; init; }

    /// <summary>Gets its element, 0 neutral to 5, or -1 for none.</summary>
    public required int ElementId { get; init; }

    /// <summary>Gets whether it is a bonus (1), a malus (-1) or neither (0), as the client's <c>bonusType</c>.</summary>
    public required int BonusType { get; init; }

    public required bool Boost { get; init; }

    public required bool Active { get; init; }

    public required bool UseInFight { get; init; }

    public required bool InPercent { get; init; }

    /// <summary>Gets the client's order of effects in a list, lower first.</summary>
    public required int Priority { get; init; }

    /// <summary>Gets how much the client weighs one point of it against others, such as 2 for a damage point.</summary>
    public required float PowerRate { get; init; }

    /// <summary>Gets the effect that undoes it, or <see langword="null"/> for none.</summary>
    public required int? OppositeId { get; init; }
}
