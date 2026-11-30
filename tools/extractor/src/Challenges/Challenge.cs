using D3B.Extractor.Texts;

namespace D3B.Extractor.Challenges;

/// <summary>A fight's challenge, such as Zombie or Statue, as <c>ChallengeData</c> holds it.</summary>
internal sealed class Challenge
{
    public required int Id { get; init; }

    public required Text Name { get; init; }

    /// <summary>Gets what it asks, the client's template of its text.</summary>
    public required Text Description { get; init; }

    /// <summary>Gets its category: 1 a fight's own, 3 and 17 a dungeon's, 9 a boss's version of one (<c>main:docs/client.md</c>, "Challenges").</summary>
    public required int CategoryId { get; init; }

    /// <summary>Gets the challenges it excludes, as the client writes them: 80 of 3.7.14.18's name one it lacks.</summary>
    public required IReadOnlyList<int> IncompatibleIds { get; init; }

    /// <summary>Gets the client's criterion it is won by, such as <c>TM=1,0</c>: the fight workstream's to read.</summary>
    public required string CompletionCriterion { get; init; }

    /// <summary>Gets the client's criterion it is offered on, such as <c>GL&gt;4,0</c>, or <see langword="null"/> for none (25).</summary>
    public required string? ActivationCriterion { get; init; }

    /// <summary>Gets the monster it names, a boss's version's, or <see langword="null"/> for none.</summary>
    public required int? TargetMonsterId { get; init; }
}
