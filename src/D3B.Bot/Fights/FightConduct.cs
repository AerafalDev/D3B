using System.Collections.Immutable;
using System.Globalization;
using D3B.Engine.Tactics;
using Microsoft.Extensions.Configuration;

namespace D3B.Bot.Fights;

/// <summary>How the fight's AI sets up a fight it plays: whether it refuses spectators, whether it says it is ready without its pace (D590), how it chooses its cell (D620), and the spells it never casts (D621).</summary>
/// <remarks>
/// Kept as the host's configuration names them, <c>Fights:Spectators</c>, <c>Fights:ReadyAtOnce</c> and <c>Fights:Placement</c>, the
/// default the AI's way since D202, D203 and D216: spectators refused, the readiness paced as the AI's other actions, the cell
/// judged. Read as
/// the host starts, then changed at once from the app's settings through <see cref="Runtime.Bots.Conduct"/>: each bot reads it as
/// its next fight's placement starts (D596).
/// </remarks>
public sealed record FightConduct
{
    /// <summary>The setting naming whether the AI lets spectators watch the fights it sets up.</summary>
    public const string SpectatorsKey = "Fights:Spectators";

    /// <summary>The setting naming whether the AI says it is ready as soon as it is placed, without the fight's pace.</summary>
    public const string ReadyAtOnceKey = "Fights:ReadyAtOnce";

    /// <summary>The setting naming how the AI chooses its cell as the fight starts: <c>Judged</c>, <c>NearestEnemies</c> or <c>FurthestFromEnemies</c>.</summary>
    public const string PlacementKey = "Fights:Placement";

    /// <summary>The setting naming the spells the AI never casts, by their ids, separated by commas.</summary>
    public const string ExcludedSpellsKey = "Fights:ExcludedSpells";

    /// <summary>Gets the AI's way when nothing says otherwise: spectators refused, the readiness paced, the cell judged.</summary>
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

    /// <summary>Gets how the AI chooses its cell as the fight starts, among its team's free placement cells (D620).</summary>
    public PlacementRule Placement { get; init; }

    /// <summary>Gets the spells the AI never casts for the character, by their ids, none by default (D621).</summary>
    /// <remarks>
    /// The owner's ask of 2026-12-14: a spell that serves the character against players may lose it fights against monsters,
    /// such as the Sacrier's Berserk. A spell's id is its breed's alone, so that one list serves every character, each leaving
    /// out its own. A spell of the character's form or of the fight's own list is left out too; a monster's never is.
    /// </remarks>
    public ImmutableSortedSet<int> ExcludedSpells { get; init; } = [];

    /// <summary>Reads the conduct from a configuration, the default for what it does not set.</summary>
    /// <param name="configuration">The configuration.</param>
    /// <returns>The conduct.</returns>
    /// <exception cref="InvalidOperationException">A flag is not true or false, or the placement names no rule.</exception>
    public static FightConduct Read(IConfiguration configuration)
    {
        ArgumentNullException.ThrowIfNull(configuration);

        return new FightConduct
        {
            AllowsSpectators = ReadFlag(configuration, SpectatorsKey),
            ReadiesAtOnce = ReadFlag(configuration, ReadyAtOnceKey),
            Placement = ReadPlacement(configuration),
            ExcludedSpells = ReadSpells(configuration, ExcludedSpellsKey),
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
            [PlacementKey] = Placement is PlacementRule.Judged ? null : Placement.ToString(),
            [ExcludedSpellsKey] = ExcludedSpells.IsEmpty ? null : string.Join(',', ExcludedSpells.Select(id => id.ToString(CultureInfo.InvariantCulture))),
        };
    }

    /// <summary>Tells whether another conduct is the same: its spells compared by their ids, not as the same set.</summary>
    /// <param name="other">The other conduct.</param>
    /// <returns>Whether they are the same.</returns>
    public bool Equals(FightConduct? other)
    {
        return other is not null && AllowsSpectators == other.AllowsSpectators && ReadiesAtOnce == other.ReadiesAtOnce && Placement == other.Placement && ExcludedSpells.SetEquals(other.ExcludedSpells);
    }

    /// <inheritdoc/>
    public override int GetHashCode()
    {
        return HashCode.Combine(AllowsSpectators, ReadiesAtOnce, Placement, ExcludedSpells.Count);
    }

    private static bool ReadFlag(IConfiguration configuration, string key)
    {
        if (configuration[key] is not { Length: > 0 } text)
            return false;

        // A value that does not read stops the host before it starts, as a delay out of its bounds does (D151).
        return bool.TryParse(text, out var value) ? value : throw new InvalidOperationException($"{key} is '{text}', which is not true or false.");
    }

    private static PlacementRule ReadPlacement(IConfiguration configuration)
    {
        if (configuration[PlacementKey] is not { Length: > 0 } text)
            return PlacementRule.Judged;

        // Names only: a number would read any value as a rule.
        return !text.Any(char.IsDigit) && Enum.TryParse<PlacementRule>(text, ignoreCase: true, out var rule) && Enum.IsDefined(rule)
            ? rule
            : throw new InvalidOperationException($"{PlacementKey} is '{text}', which is not {string.Join(", ", Enum.GetNames<PlacementRule>())}.");
    }

    private static ImmutableSortedSet<int> ReadSpells(IConfiguration configuration, string key)
    {
        if (configuration[key] is not { Length: > 0 } text)
            return [];

        var spells = ImmutableSortedSet.CreateBuilder<int>();

        foreach (var part in text.Split(',', StringSplitOptions.RemoveEmptyEntries | StringSplitOptions.TrimEntries))
        {
            if (!int.TryParse(part, NumberStyles.None, CultureInfo.InvariantCulture, out var spellId))
                throw new InvalidOperationException($"{key} is '{text}', which is not spell ids separated by commas.");

            spells.Add(spellId);
        }

        return spells.ToImmutable();
    }
}
