using Microsoft.Extensions.Configuration;

namespace D3B.Bot.Fights;

/// <summary>How the fight's AI sets up a fight it plays: whether it refuses spectators, and whether it says it is ready without its pace (D590).</summary>
/// <remarks>
/// Kept as the host's configuration names them, <c>Fights:Spectators</c> and <c>Fights:ReadyAtOnce</c>, both off by default, which
/// is the AI's way since D203 and D216: spectators refused, and the readiness paced as the AI's other actions (D202). Read as
/// the host starts, then changed at once from the app's settings through <see cref="Runtime.Bots.Conduct"/>: each bot reads it as
/// its next fight's placement starts (D596).
/// </remarks>
public sealed record FightConduct
{
    /// <summary>The setting naming whether the AI lets spectators watch the fights it sets up.</summary>
    public const string SpectatorsKey = "Fights:Spectators";

    /// <summary>The setting naming whether the AI says it is ready as soon as it is placed, without the fight's pace.</summary>
    public const string ReadyAtOnceKey = "Fights:ReadyAtOnce";

    /// <summary>Gets the AI's way when nothing says otherwise: spectators refused, the readiness paced.</summary>
    public static FightConduct Default { get; } = new();

    /// <summary>Gets a value indicating whether the AI lets spectators watch a fight it sets up, rather than refusing them.</summary>
    /// <remarks>A fight the server kept refusing spectators from the last one, as it keeps a leader's options (D471), is opened to them again.</remarks>
    public bool AllowsSpectators { get; init; }

    /// <summary>Gets a value indicating whether the AI says it is ready as soon as the server placed it, rather than after the fight's pace.</summary>
    /// <remarks>
    /// The pace lets the player see each action (D202); the readiness changes nothing the client draws, and the server already
    /// answered the placement before it, so that a player who does not watch the placement may leave it out.
    /// </remarks>
    public bool ReadiesAtOnce { get; init; }

    /// <summary>Reads the conduct from a configuration, the default for what it does not set.</summary>
    /// <param name="configuration">The configuration.</param>
    /// <returns>The conduct.</returns>
    /// <exception cref="InvalidOperationException">A value is not true or false.</exception>
    public static FightConduct Read(IConfiguration configuration)
    {
        ArgumentNullException.ThrowIfNull(configuration);

        return new FightConduct
        {
            AllowsSpectators = ReadFlag(configuration, SpectatorsKey),
            ReadiesAtOnce = ReadFlag(configuration, ReadyAtOnceKey),
        };
    }

    /// <summary>Gets the configuration this conduct reads back from: a value left as the default is not set.</summary>
    /// <returns>Each setting, with no value for one left as the default.</returns>
    public IReadOnlyDictionary<string, string?> ToConfiguration()
    {
        return new Dictionary<string, string?>
        {
            [SpectatorsKey] = AllowsSpectators ? bool.TrueString : null,
            [ReadyAtOnceKey] = ReadiesAtOnce ? bool.TrueString : null,
        };
    }

    private static bool ReadFlag(IConfiguration configuration, string key)
    {
        if (configuration[key] is not { Length: > 0 } text)
            return false;

        // A value that does not read stops the host before it starts, as a delay out of its bounds does (D151).
        return bool.TryParse(text, out var value) ? value : throw new InvalidOperationException($"{key} is '{text}', which is not true or false.");
    }
}
