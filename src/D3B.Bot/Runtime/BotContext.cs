using D3B.Bot.Banks;
using D3B.Bot.Characters;
using D3B.Bot.Journal;
using D3B.Data.Maps;
using D3B.Engine.World;
using D3B.Network.Relay;
using Google.Protobuf;
using Microsoft.Extensions.Logging;

namespace D3B.Bot.Runtime;

/// <summary>What a behavior sees of its bot: the character's state, the game's data, the clock, and the game connection to act through (D9).</summary>
/// <remarks>
/// A behavior reads snapshots of the state and never changes it: the server's answers change it, through the bot's loop,
/// but for a walk the client did not confirm (<see cref="SettleWalkAsync"/>). It sends the requests that start an action
/// (D60), expecting their answers first (<see cref="Expect"/>).
/// </remarks>
public sealed class BotContext
{
    // A claim another bot holds is released once its walk is over, or its map change: this bounds a wait the server leaves
    // unanswered, a walk's and a change's own delays being longer (D456).
    private static readonly TimeSpan _mostWaitedForCell = TimeSpan.FromSeconds(5);

    private readonly BotActor _bot;
    private readonly RunningBehavior _behavior;

    // Only the behavior's own sequence of calls begins and ends actions.
    private int _actions;

    /// <summary>Gets a claim that releases nothing, for a cell the bot could not claim (D456).</summary>
    internal static IDisposable NoClaim => Claim.None;

    /// <summary>Gets the character's state now: a snapshot, which the next message the bot sees replaces.</summary>
    public CharacterState State => _bot.State;

    /// <summary>Gets the maps of the installed build's pack.</summary>
    public GameMaps Maps => _bot.Maps;

    /// <summary>Gets the paths through the world of the installed build's pack, and the cells each map is left from.</summary>
    /// <exception cref="KeyNotFoundException">The pack holds no world graph or atlas.</exception>
    public WorldPathfinder World => _bot.World;

    /// <summary>Gets the banks of the installed build's pack, their insides, and what the host's bots saw of them (D79).</summary>
    /// <exception cref="KeyNotFoundException">The pack holds no bank catalog, world graph or atlas.</exception>
    public BankDirectory Banks => _bot.Banks;

    /// <summary>Gets what each account's bank held when a bot of the host last left it (D615, D619).</summary>
    public BankLedger Ledger => _bot.Ledger;

    /// <summary>Gets the clock every delay goes through.</summary>
    public TimeProvider Time => _bot.Time;

    /// <summary>Gets when the server last ended a use of the character's own, such as a harvest, by the bot's clock, if it ever did: a fight beginning right after is a resource's protector's (D144).</summary>
    public DateTimeOffset? UseEndedAt => _bot.UseEndedAt;

    /// <summary>Gets when the server last began a fight of the character's, by the bot's clock, if it ever did: a resource's protector's begins right after a use ends (D144).</summary>
    public DateTimeOffset? FightBeganAt => _bot.FightBeganAt;

    /// <summary>Gets the character's life now, its regeneration since the server said it reckoned (D153); <see langword="null"/> while the server has not said it.</summary>
    public int? Life => _bot.LifeAt(Time.GetUtcNow());

    /// <summary>Gets how long behaviors wait now: the client's display time, the server's answers and the rest, which the user may raise (D151).</summary>
    public BotDelays Delays => _bot.Delays;

    /// <summary>Gets the maps the server refused the character a teleport from, which no journey teleports from again (D248).</summary>
    public IReadOnlySet<long> NoTeleportFrom => _bot.NoTeleportFrom;

    /// <summary>Gets the NPCs' ways the character was refused, which no journey takes again (D253).</summary>
    public IReadOnlySet<int> NoNpcWays => _bot.NoNpcWays;

    /// <summary>Remembers that the server refused a teleport from a map, whatever its flag says (D248).</summary>
    /// <param name="mapId">The map.</param>
    public void RefuseTeleportFrom(long mapId)
    {
        _bot.RefuseTeleportFrom(mapId);
    }

    /// <summary>Remembers that an NPC's dialog did not offer the character its way (D253).</summary>
    /// <param name="way">The way, by index in <see cref="WorldPathfinder.NpcWays"/>.</param>
    public void RefuseNpcWay(int way)
    {
        _bot.RefuseNpcWay(way);
    }

    /// <summary>Gets how many map changes a teleport counts as on a journey: as the running activity says, 1 without one (D167).</summary>
    public int TeleportChanges => _bot.Activity?.Activity.TeleportChanges ?? 1;

    /// <summary>Gets whether a journey may teleport to a zaap at all: as the running activity says, yes without one (D436).</summary>
    public bool UsesTeleports => _bot.Activity?.Activity.UsesTeleports ?? true;

    /// <summary>Gets the rules a journey follows: as the running activity makes them from those given, those given without one (D599).</summary>
    /// <param name="rules">The rules the character's state gives.</param>
    /// <returns>The rules.</returns>
    public WorldPathRules JourneyRules(WorldPathRules rules)
    {
        ArgumentNullException.ThrowIfNull(rules);

        return _bot.Activity?.Activity.JourneyRules(rules, State) ?? rules;
    }

    /// <summary>Gets the bot's log.</summary>
    public ILogger Log => _bot.Log;

    /// <summary>Gets the bot the behavior runs on, for what its state does not hold, such as its connection and last fight.</summary>
    public BotActor Actor => _bot;

    internal BotContext(BotActor bot, RunningBehavior behavior)
    {
        _bot = bot;
        _behavior = behavior;
    }

    /// <summary>Expects a message, before sending the request it answers.</summary>
    /// <param name="match">Tells the message: the side that sent it, the message, and the state once it took the message in.</param>
    /// <returns>The expectation, to wait on once the request is sent.</returns>
    public GameExpectation Expect(Func<RelayDirection, IMessage, CharacterState, bool> match)
    {
        ArgumentNullException.ThrowIfNull(match);

        return _bot.Expect(_behavior, match);
    }

    /// <summary>Waits until the character's state holds a condition, tried now and after every message the bot sees, at most a delay by the bot's clock.</summary>
    /// <param name="condition">Tells the state. It must be quick, and must not wait.</param>
    /// <param name="timeout">How long to wait.</param>
    /// <param name="cancellationToken">The behavior's token.</param>
    /// <returns>Whether the condition held before the delay passed.</returns>
    public async Task<bool> WaitUntilAsync(Func<CharacterState, bool> condition, TimeSpan timeout, CancellationToken cancellationToken)
    {
        ArgumentNullException.ThrowIfNull(condition);

        using var delay = new CancellationTokenSource(timeout, _bot.Time);
        using var either = CancellationTokenSource.CreateLinkedTokenSource(cancellationToken, delay.Token);

        try
        {
            await _bot.WaitUntilAsync(bot => condition(bot.State), either.Token).ConfigureAwait(false);

            return true;
        }
        catch (OperationCanceledException) when (delay.IsCancellationRequested && !cancellationToken.IsCancellationRequested)
        {
            return false;
        }
    }

    /// <summary>Has the state take the last cell of the walk the character is in, once the client did not confirm it: the server has the character there (D85).</summary>
    /// <returns>A task that completes once the state took it, so that the behavior reads it.</returns>
    public Task SettleWalkAsync()
    {
        return _bot.SettleWalkAsync();
    }

    /// <summary>Sends the game server a request through the game connection the behavior started on (D60), once the client drew the map.</summary>
    /// <param name="request">The readable request, whole.</param>
    /// <param name="cancellationToken">Stops waiting; a request not gone yet then never goes.</param>
    /// <returns>A task that completes once the request went.</returns>
    /// <remarks>
    /// The client follows what the server shows it only once it has drawn the map, its display time after the server
    /// placed the character on it, half a second measured (<see cref="BotDelays.Display"/>): a walk shown 1 or 50 ms after
    /// was never confirmed, and a door used before the client asked what is on the new map left it no longer confirming
    /// walks (D73, D77). A request sent sooner waits until then.
    /// </remarks>
    public async Task SendAsync(IMessage request, CancellationToken cancellationToken)
    {
        ArgumentNullException.ThrowIfNull(request);

        // A master waits for its followers before it acts (D432): the gate holds the request until they are with it.
        if (_bot.Gate is { } gate)
            await gate.PassAsync(this, request, cancellationToken).ConfigureAwait(false);

        await SendNowAsync(request, cancellationToken).ConfigureAwait(false);
    }

    /// <summary>Waits as before an action the bot's gate holds: a master, until its group is with it (D447).</summary>
    /// <param name="cancellationToken">The behavior's token.</param>
    /// <returns>A task that completes once the bot may act; at once for a bot nobody follows.</returns>
    /// <remarks>
    /// The owner's choice (D447): the master's walks are no longer held, so a master attacking waits for its group before it
    /// walks to the group of monsters, which leaves its cell within seconds (9g), not once it stands on it.
    /// </remarks>
    internal Task GatherAsync(CancellationToken cancellationToken)
    {
        return _bot.Gate?.GatherAsync(this, cancellationToken) ?? Task.CompletedTask;
    }

    /// <summary>Sends a request past the bot's gate, once the client drew the map: the gate's own, such as a party's invitation.</summary>
    internal async Task SendNowAsync(IMessage request, CancellationToken cancellationToken)
    {
        // Again once waited: the display time raised meanwhile, or a new map placed, holds the request longer.
        for (var wait = _bot.DrawnAt - _bot.Time.GetUtcNow(); wait > TimeSpan.Zero; wait = _bot.DrawnAt - _bot.Time.GetUtcNow())
            await Task.Delay(wait, _bot.Time, cancellationToken).ConfigureAwait(false);

        await _behavior.Session.SendAsync(request, cancellationToken).ConfigureAwait(false);
    }

    /// <summary>Gets the cells of the character's map that the host's other bots stand on, walk to or claim (D456).</summary>
    /// <returns>The cells; none off a map, or for a bot alone in the host.</returns>
    internal IReadOnlySet<int> TakenCells()
    {
        return _bot.Mates is { } mates && State.MapId is { } mapId ? mates.Taken(_bot, mapId) : new HashSet<int>();
    }

    /// <summary>Claims a cell of the character's map at once, unless another bot claims it (D456).</summary>
    /// <param name="mapId">The map.</param>
    /// <param name="cell">The cell.</param>
    /// <param name="claim">Releases the claim this call made; nothing when the bot held it already, or failed to.</param>
    /// <returns>Whether the bot holds the claim.</returns>
    internal bool TryClaim(long mapId, int cell, out IDisposable claim)
    {
        claim = Claim.None;

        if (_bot.Mates is not { } mates)
            return true;

        if (!mates.TryClaim(_bot, mapId, cell, out var made))
            return false;

        if (made)
            claim = new Claim(mates, _bot, mapId, cell);

        return true;
    }

    /// <summary>Claims a cell of the character's map before a walk to it, once no other bot claims it or walks to it (D456).</summary>
    /// <param name="mapId">The map.</param>
    /// <param name="cell">The cell the walk ends on.</param>
    /// <param name="cancellationToken">The behavior's token.</param>
    /// <returns>Releases the claim this call made, once the walk is over.</returns>
    /// <remarks>
    /// Measured on the owner's runs of 2026-11-19: the clients followed 9 of 28 walks to a cell another bot of the map was
    /// already walking to, so that two bots needing one cell, such as a door's, take it in turn. A bot standing on the cell
    /// holds no one up: walks to such a cell were followed 3 times of 4, and a master would wait on its followers' cells.
    /// The wait is bounded, the bot then walking all the same.
    /// </remarks>
    internal async Task<IDisposable> ClaimAsync(long mapId, int cell, CancellationToken cancellationToken)
    {
        if (_bot.Mates is not { } mates)
            return Claim.None;

        var until = _bot.Time.GetUtcNow() + _mostWaitedForCell;

        while (true)
        {
            var changed = mates.Changed;
            var walker = mates.WalkingTo(_bot, mapId, cell);

            if (walker is null && TryClaim(mapId, cell, out var claim))
                return claim;

            var left = until - _bot.Time.GetUtcNow();

            if (left <= TimeSpan.Zero)
                return Claim.None;

            using var linked = CancellationTokenSource.CreateLinkedTokenSource(cancellationToken);
            var waits = new List<Task> { changed, Task.Delay(left, _bot.Time, linked.Token) };

            if (walker is not null)
                waits.Add(walker.WaitUntilAsync(other => !other.IsConnected || other.State.MapId != mapId || !other.State.IsWalking || other.State.Path[^1] != cell, linked.Token));

            await Task.WhenAny(waits).ConfigureAwait(false);
            await linked.CancelAsync().ConfigureAwait(false);
            cancellationToken.ThrowIfCancellationRequested();
        }
    }

    /// <summary>Begins an action the journal writes once over, within the actions begun before it and not over (D112).</summary>
    internal JournalAction BeginAction()
    {
        return new JournalAction(this, _actions++, _bot.Time.GetUtcNow());
    }

    internal void EndAction()
    {
        _actions--;
    }

    /// <summary>Writes an action once over to the bot's journal, timed by the bot's clock.</summary>
    internal void Record(JournalAction action, Func<DateTimeOffset, TimeSpan, JournalEntry> entry)
    {
        var now = _bot.Time.GetUtcNow();

        _bot.Journal.Add(entry(now, now - action.Started));
    }

    private sealed class Claim : IDisposable
    {
        private readonly MapMates? _mates;
        private readonly BotActor? _bot;
        private readonly long _mapId;
        private readonly int _cell;

        public static IDisposable None { get; } = new Claim(null, null, 0, 0);

        public Claim(MapMates? mates, BotActor? bot, long mapId, int cell)
        {
            _mates = mates;
            _bot = bot;
            _mapId = mapId;
            _cell = cell;
        }

        public void Dispose()
        {
            if (_mates is not null && _bot is not null)
                _mates.Release(_bot, _mapId, _cell);
        }
    }
}
