using D3B.Extractor.Texts;

namespace D3B.Extractor.States;

/// <summary>A kind of what a state does, such as being invisible, as a state's <c>effects</c> list it with its name.</summary>
internal sealed class StateEffect
{
    public required int Id { get; init; }

    public required Text Name { get; init; }
}
