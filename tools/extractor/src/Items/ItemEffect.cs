namespace D3B.Extractor.Items;

/// <summary>An effect an item has, such as the keyring's key of a dungeon (814) or a net's spell (722), as its <c>possibleEffects</c> reference it.</summary>
/// <remarks>
/// Every other field of the client's <c>EffectInstanceDice</c> holds the same on the 45,173 effects of 3.7.14.18 (no
/// mask, trigger, duration or draw, an element of -1, flags 15, a circle of 1 as zone with its other fields alike): the
/// extraction fails when one
/// does not. What the dice name depends on the effect: the keyring's 814 a key's item in <see cref="DiceNum"/>.
/// </remarks>
internal sealed class ItemEffect
{
    /// <summary>Gets the effect it is, an id of <c>effects.json</c>, or one the client lacks (95 effects of 3.7.14.18).</summary>
    public required int EffectId { get; init; }

    /// <summary>Gets the client's <c>baseEffectId</c>, the effect the item's tooltip groups it under; equal to the effect on 754.</summary>
    public required int BaseEffectId { get; init; }

    public required int DiceNum { get; init; }

    public required int DiceSide { get; init; }

    public required int Value { get; init; }
}
