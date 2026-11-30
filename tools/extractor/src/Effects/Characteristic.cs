using D3B.Extractor.Texts;

namespace D3B.Extractor.Effects;

/// <summary>A characteristic a fighter has and an effect changes, such as the action points, as <c>CharacteristicData</c> holds it.</summary>
internal sealed class Characteristic
{
    public required int Id { get; init; }

    /// <summary>Gets the name the client's code gives it, such as <c>actionPoints</c>: unique, and in no language.</summary>
    public required string Keyword { get; init; }

    /// <summary>Gets its name, or <see langword="null"/> where a language lacks it (2 characteristics, 3.7.14.18).</summary>
    public required Text? Name { get; init; }

    public required int CategoryId { get; init; }
}
