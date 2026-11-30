using System.Collections.Frozen;
using D3B.Bot.Activities;
using D3B.Bot.Characters;
using D3B.Bot.Movement;
using D3B.Bot.Runtime;
using D3B.Engine.World;

namespace D3B.Bot.Tests.Movement;

internal sealed class JourneyActivity : BotActivity
{
    private readonly long _mapId;
    private readonly int _teleportChanges;
    private readonly bool _usesTeleports;
    private readonly IReadOnlySet<long> _avoidedMaps;

    public override int TeleportChanges => _teleportChanges;

    public override bool UsesTeleports => _usesTeleports;

    public JourneyActivity(long mapId, int teleportChanges, bool usesTeleports = true, IReadOnlySet<long>? avoidedMaps = null)
    {
        _mapId = mapId;
        _teleportChanges = teleportChanges;
        _usesTeleports = usesTeleports;
        _avoidedMaps = avoidedMaps ?? FrozenSet<long>.Empty;
    }

    public override WorldPathRules JourneyRules(WorldPathRules rules, CharacterState state)
    {
        return rules with { AvoidedMaps = _avoidedMaps };
    }

    public override async Task<bool> StepAsync(BotContext context, CancellationToken cancellationToken)
    {
        await context.TravelAsync(new HashSet<long> { _mapId }, cancellationToken);

        return false;
    }
}
