namespace D3B.Extractor.Spells;

/// <summary>An effect of a spell's level, such as 13 to 18 air damage on a cross, as a level's <c>effects</c> and <c>criticalEffect</c> hold it.</summary>
/// <remarks>
/// What its dice name depends on its effect: a summon (181) the monster and its grade, a spell cast (1160, 792) the
/// spell and its grade, a state set, removed or disabled (950 to 952) the state (<c>main:docs/client.md</c>). The fight
/// workstream reads them in Rust.
/// </remarks>
internal sealed class SpellEffect
{
    /// <summary>Gets its id among all the levels' effects, the client's <c>effectUid</c>.</summary>
    public required int Uid { get; init; }

    /// <summary>Gets the effect it is, an id of <c>effects.json</c>.</summary>
    public required int EffectId { get; init; }

    public required int DiceNum { get; init; }

    public required int DiceSide { get; init; }

    public required int Value { get; init; }

    /// <summary>Gets the turns it lasts, 0 for at once, -1 for the whole fight.</summary>
    public required int Duration { get; init; }

    /// <summary>Gets the turns before it acts.</summary>
    public required int Delay { get; init; }

    /// <summary>Gets its weight in a draw among the effects of its <see cref="Group"/>, 0 for none.</summary>
    public required float Random { get; init; }

    public required int Group { get; init; }

    /// <summary>Gets how it can be dispelled, the client's 1, 2 or 3.</summary>
    public required int Dispellable { get; init; }

    /// <summary>Gets whom it touches, the client's mask, such as <c>a,A</c>: the fight workstream's to read.</summary>
    public required string TargetMask { get; init; }

    /// <summary>Gets when it acts, the client's codes, such as <c>I</c> at once.</summary>
    public required string Triggers { get; init; }

    /// <summary>Gets its element, 0 to 5, or -1 for none.</summary>
    public required int ElementId { get; init; }

    /// <summary>Gets the client's <c>effectTriggerDuration</c>, set on 12,764 effects.</summary>
    public required int TriggerDuration { get; init; }

    /// <summary>Gets the names of the bits of <c>EffectInstanceFlags</c> it sets (ADR 0010).</summary>
    public required IReadOnlyList<string> Flags { get; init; }

    public required SpellZone Zone { get; init; }
}
