using D3B.Studio.Behaviors;
using Microsoft.Extensions.Logging;

namespace D3B.Storage;

/// <summary>The storage's log messages.</summary>
internal static partial class StorageLog
{
    [LoggerMessage(Level = LogLevel.Information, Message = "Opened the database {Path}: {Accounts} accounts, {Characters} characters, {Graphics} graphics learned, {Regrowths} resources' growing back, {Sightings} maps' resources, {Placements} fights' placements, {Npcs} NPCs, {Questions} NPC questions, {Outcomes} NPC outcomes, {Runs} runs, {Variables} variables, {Banks} banks")]
    public static partial void Opened(ILogger logger, string path, int accounts, int characters, int graphics, int regrowths, int sightings, int placements, int npcs, int questions, int outcomes, int runs, int variables, int banks);

    [LoggerMessage(Level = LogLevel.Information, Message = "Copied the database {Path} to {Copy} before it drops its profiles, presets and runs (D304)")]
    public static partial void CopiedBeforeStudio(ILogger logger, string path, string copy);

    [LoggerMessage(Level = LogLevel.Error, Message = "What the relay saw of an account could not be recorded")]
    public static partial void RecordFailed(ILogger logger, Exception exception);

    [LoggerMessage(Level = LogLevel.Error, Message = "What the bots learned of the maps' graphics could not be recorded")]
    public static partial void GraphicsFailed(ILogger logger, Exception exception);

    [LoggerMessage(Level = LogLevel.Error, Message = "How long the resources take to grow back could not be recorded")]
    public static partial void RegrowthsFailed(ILogger logger, Exception exception);

    [LoggerMessage(Level = LogLevel.Error, Message = "What the bots saw each map hold could not be recorded")]
    public static partial void SightingsFailed(ILogger logger, Exception exception);

    [LoggerMessage(Level = LogLevel.Error, Message = "The fights' maps and placement cells could not be recorded")]
    public static partial void PlacementsFailed(ILogger logger, Exception exception);

    [LoggerMessage(Level = LogLevel.Error, Message = "The NPCs the bots saw and what they learned of their dialogs could not be recorded")]
    public static partial void NpcsFailed(ILogger logger, Exception exception);

    [LoggerMessage(Level = LogLevel.Error, Message = "The activities' runs could not be recorded for the statistics")]
    public static partial void RunsFailed(ILogger logger, Exception exception);

    [LoggerMessage(Level = LogLevel.Error, Message = "The variables the characters keep could not be recorded")]
    public static partial void VariablesFailed(ILogger logger, Exception exception);

    [LoggerMessage(Level = LogLevel.Error, Message = "What the bots read of the accounts' banks could not be recorded")]
    public static partial void BanksFailed(ILogger logger, Exception exception);

    [LoggerMessage(Level = LogLevel.Information, Message = "Bot {Character}: started profile {Profile} on its connection")]
    public static partial void StartedOnConnection(ILogger logger, long character, string profile);

    [LoggerMessage(Level = LogLevel.Warning, Message = "Bot {Character}: profile {Profile} did not start on its connection, {Failure} {Error}")]
    public static partial void NotStartedOnConnection(ILogger logger, long character, string profile, ProfileStartFailure? failure, string? error);
}
