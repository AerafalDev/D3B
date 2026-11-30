namespace D3B.Extractor.Code;

/// <summary>An enum of the client's code whose values are names, not bits, such as <c>ActionId</c>: the name of each value.</summary>
/// <remarks>
/// The data folder writes such a value as its member's name in camelCase, as it writes flags (ADR 0010), so that a
/// record says what it does, such as <c>characterLifePointsLostFromWater</c>, rather than a number no one can read.
/// </remarks>
internal sealed class NamedEnum
{
    private readonly Dictionary<long, string> _names;

    /// <summary>Gets the enum's full name, for errors.</summary>
    public string Name { get; }

    private NamedEnum(string name, Dictionary<long, string> names)
    {
        Name = name;
        _names = names;
    }

    /// <summary>Builds the enum from its members.</summary>
    /// <exception cref="InvalidDataException">Two members hold the same value: which name a record means is not known.</exception>
    public static NamedEnum From(string name, IEnumerable<(string Name, long Value)> members)
    {
        var names = new Dictionary<long, string>();

        foreach (var (member, value) in members)
        {
            if (!names.TryAdd(value, CamelCase(member)))
            {
                throw new InvalidDataException($"{name} names value {value} twice, {names[value]} and {CamelCase(member)}.");
            }
        }

        return new NamedEnum(name, names);
    }

    /// <summary>The name of <paramref name="value"/> in camelCase, or <see langword="null"/> when the enum names none.</summary>
    public string? Find(long value)
    {
        return _names.GetValueOrDefault(value);
    }

    private static string CamelCase(string name)
    {
        return name.Length is 0 ? name : char.ToLowerInvariant(name[0]) + name[1..];
    }
}
