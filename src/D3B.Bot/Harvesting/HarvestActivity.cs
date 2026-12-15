using System.Collections.Frozen;
using System.Collections.Immutable;
using D3B.Bot.Activities;
using D3B.Bot.Banks;
using D3B.Bot.Characters;
using D3B.Bot.Fights;
using D3B.Bot.Interactives;
using D3B.Bot.Localization;
using D3B.Bot.Movement;
using D3B.Bot.Runtime;
using D3B.Data;
using D3B.Data.Jobs;
using D3B.Data.Maps;
using D3B.Data.World;
using D3B.Engine.Maps;
using D3B.Engine.World;
using D3B.Protocol.Game;

namespace D3B.Bot.Harvesting;

/// <summary>Harvesting: resources harvested map after map through a zone, banked once the character is full (D127 to D132).</summary>
/// <remarks>
/// <para>
/// Each step is chosen from the state (D87). On a map of the zone, the step harvests the element the server offers a
/// wanted resource's skill on, at the character's level, the resource asked for first, then the nearest; an element taken
/// by another, refused or out of reach is left for the rest of the visit. A map with nothing left is gone through, and the
/// step travels to the nearest map of the tour still to go through (<see cref="HarvestTour"/>), the probable ones first,
/// stopping on the first such map of the way. The journey also stops on a map it crosses where the server offers a wanted element,
/// even when the tour holds the map back as growing (D392), even out of the zone, where the step takes what the server offers
/// without counting the map in the tour (D439), and even on a map gone through, unless the tour left that element there (D507).
/// Off the zone, after banking or a fight, it travels
/// back the same way; the journey to the bank stops nowhere.
/// </para>
/// <para>
/// When the activity chooses the place, it goes through several sub-areas in turn (<see cref="PlaceRotation"/>, D391): a tour done, it
/// goes on to the nearest sub-area of the rotation not yet gone to since the draw, else the one left longest ago, that has maps to go
/// through (D506), each keeping its own tour, and waits only when
/// every one still grows back or was swept for nothing. With <see cref="HarvestOrder.Balanced"/> the zones are shared between the
/// professions and the one harvested least lately comes first on a map (<see cref="HarvestBalance"/>).
/// </para>
/// <para>
/// Full at the settings' share of its pods, the character banks at the nearest bank (D79, D80), what harvesting brings or
/// all it does not wear, no kamas, tried again up the recovery ladder after a failure (D518); then the next step goes on from
/// where it stands. A fight, a new connection of the client and the player's pause resume the activity, which waits as long as it
/// must (D87, D88, D89). A journey or a banking that fails climbs the recovery ladder before it is tried again, and fails the
/// activity once no rung is left (<see cref="RecoveryLadder"/>, D518); the run then restarts it, as the profile says (D519).
/// </para>
/// <para>
/// When the profile names monsters to attack, a group holding one on a map the step stands on is attacked before anything is
/// harvested there, and a journey of the tours stops on a map it crosses that holds one, as for a resource; the AI plays the fight,
/// then the step goes on where the tour was (<see cref="HarvestAttacks"/>, D604).
/// </para>
/// <para>
/// When the profile takes each profession's lower tiers on the way (<see cref="HarvestSettings.LowerTiersOnTheWay"/>, D617), the
/// resources below the current tiers are harvested, after the others, on the map the step stands on and on a map a journey of the
/// tours crosses, which then stops there as for a resource; the tours, the place and the regrowth weigh them as they did before.
/// </para>
/// </remarks>
public sealed class HarvestActivity : BotActivity
{
    private const long NotWaiting = -1;

    // Above every priority the activity's order gives (HarvestBalance's are a profession's rank in thousands): a lower tier comes
    // after the map's other resources, so that a fight or a full bag cuts what is worth least (D617).
    private const int LowerTierPriority = 1_000_000;

    // The way out of a map and back into its other zone: through one neighbour map it is two changes; a resource is not worth much more.
    private const int MostZoneChanges = 6;

    private static readonly TimeSpan _regrowthDelay = TimeSpan.FromSeconds(60);
    private static readonly TimeSpan _objectsDelay = TimeSpan.FromSeconds(1);

    // Measured: a protector attacks 2 ms after the harvest's end; a second leaves room for the objects' events between.
    private static readonly TimeSpan _protectorDelay = TimeSpan.FromSeconds(1);

    // The next step starts the delay between steps after a step that used, on the bot's clock; a second more is that step's own
    // end and start. Anything else between, the bank's journey, a pause, a recovery, takes longer and may move the character too.
    private static readonly TimeSpan _nextStepSlack = TimeSpan.FromSeconds(1);

    private readonly HarvestSettings _settings;
    private readonly WorldAtlas _atlas;
    private readonly WorldGraph _graph;
    private readonly GameTables _tables;
    private readonly HarvestSightings _sightings;
    private readonly GameMaps _maps;
    private readonly GraphicPlaces _places;
    private readonly GraphicSkills _graphics;
    private readonly Regrowths _regrowths;
    private readonly TimeProvider _time;
    private readonly HarvestShutMaps _shut = new();
    private readonly Random _random;
    private readonly BankingPreferences _banking;
    private readonly IPlaceZones? _zones;
    private readonly HarvestBalance _balance;
    private readonly HarvestUpkeep _upkeep;
    private readonly HarvestReporter _reporter;
    private readonly HarvestAttacks _attacks;
    private readonly BusyWait _busy = new();
    private readonly RecoveryLadder _journeys = new();
    private readonly RecoveryLadder _bankings = new();
    private readonly HashSet<int> _skipped = [];
    private readonly FullRefusals _fullRefusals = new();
    private List<HarvestRotationZone> _rotation = [];
    private HarvestRotationZone? _current;
    private FrozenSet<int>? _deposited;
    private (long? Map, int? Zone) _skippedOn;
    private (HarvestTour Tour, long MapId, bool InZone, DateTimeOffset At)? _unarrivedOn;

    // The map a journey stayed on for a resource grown back there (D495): harvested though the tour crossed it already.
    private long? _regrownOn;
    private long _waitingUntil = NotWaiting;
    private BotContext? _context;
    private int? _lastTarget;
    private FightKind? _fight;
    private int? _fightItem;
    private bool _regaining;
    private bool _lengthened;
    private (int Level, FrozenSet<int> SubAreas)? _above;

    private HarvestZone? Zone => _current?.Zone;

    private int FullAt => _banking.FullAtOf(_settings.OwnBanking, _settings.FullAt);

    /// <inheritdoc/>
    public override bool RestartsAfterFailure => _settings.RestartAfterFailure;

    /// <inheritdoc/>
    /// <remarks>While every zone of the rotation grows back, until the first should be ready, or a minute when the host does not know (D145).</remarks>
    public override DateTimeOffset? WaitingUntil => Volatile.Read(ref _waitingUntil) is var ticks and not NotWaiting ? new DateTimeOffset(ticks, TimeSpan.Zero) : null;

    /// <inheritdoc/>
    public override string Name => "Harvesting";

    /// <inheritdoc/>
    public override ActivityReport? Report => _reporter.Report;

    /// <inheritdoc/>
    public override ActivityStatistics? Statistics => _reporter.Statistics;

    /// <inheritdoc/>
    /// <remarks>No pods going on full (D578), so that neither the studio nor a master's group banks on them.</remarks>
    public override ImmutableArray<ActivityWatch> Watches =>
    [
        .. _settings.DepositTo is HarvestDepositPlace.GoOnFull ? [] : new[] { new ActivityWatch(WatchedGauge.Pods, FullAt, WatchAction.Bank) },
        .. _settings.Heal ? new[] { new ActivityWatch(WatchedGauge.Life, _settings.HealBelow, WatchAction.Heal) } : [],
    ];

    /// <inheritdoc/>
    public override int TeleportChanges => _settings.ZaapSaving;

    /// <inheritdoc/>
    public override bool UsesTeleports => _settings.UseZaaps;

    /// <inheritdoc/>
    public override bool BanksByTeleport => _banking.UseZaapsOf(_settings.OwnBanking, _settings.UseZaaps);

    /// <inheritdoc/>
    public override bool DepositsAll => _settings.Deposit is HarvestDeposit.AllButWorn;

    /// <inheritdoc/>
    /// <remarks>The AI plays a protector's fight and an aggression instead of the player, as the profile says, then the settings answer it (D144, D198, D235).</remarks>
    public override bool FightsItsFights => _settings.AiFights;

    /// <inheritdoc/>
    public override ChallengeReward ChallengeReward => _settings.ChallengeReward;

    /// <inheritdoc/>
    public override ChallengePlay Challenges => _settings.Challenges;

    /// <inheritdoc/>
    public override bool FightsAsMule => _settings.Mule;

    /// <inheritdoc/>
    /// <remarks>In the fights the harvest's AI plays, its own attacks' among them (D604).</remarks>
    public override bool CapturesSouls => _settings.CaptureSouls && _attacks.IsOn;

    /// <summary>Initializes a new instance of the <see cref="HarvestActivity"/> class.</summary>
    /// <param name="settings">What to harvest, where, and when to bank.</param>
    /// <param name="world">The installed build's world: the zone's maps.</param>
    /// <param name="tables">The installed build's tables: the professions' skills.</param>
    /// <param name="maps">The installed build's maps: the graphics of the zone's elements.</param>
    /// <param name="sightings">What the host's bots saw of the maps.</param>
    /// <param name="graphics">What the host learned of the maps' graphics.</param>
    /// <param name="places">Where each graphic is drawn, which places the resources of <c>Base</c> (D150).</param>
    /// <param name="regrowths">What the host learned of the resources' growing back (D145).</param>
    /// <param name="time">The bots' clock.</param>
    /// <param name="random">The draw of the sub-areas the activity goes through in turn when it chooses the place (D391); the shared one when none is given.</param>
    /// <param name="banking">The general banking settings (D405); the defaults when none is given.</param>
    /// <param name="zones">The project's zones (D415), for a profile whose place is one; with none, such a profile fails saying its zone is not there.</param>
    public HarvestActivity(HarvestSettings settings, GameWorld world, GameTables tables, GameMaps maps, HarvestSightings sightings, GraphicSkills graphics, GraphicPlaces places, Regrowths regrowths, TimeProvider time, Random? random = null, BankingPreferences? banking = null, IPlaceZones? zones = null)
    {
        ArgumentNullException.ThrowIfNull(settings);
        ArgumentNullException.ThrowIfNull(world);
        ArgumentNullException.ThrowIfNull(tables);
        ArgumentNullException.ThrowIfNull(maps);
        ArgumentNullException.ThrowIfNull(sightings);
        ArgumentNullException.ThrowIfNull(graphics);
        ArgumentNullException.ThrowIfNull(places);
        ArgumentNullException.ThrowIfNull(regrowths);
        ArgumentNullException.ThrowIfNull(time);

        _settings = settings;
        _atlas = world.Atlas;
        _graph = world.Graph;
        _tables = tables;
        _maps = maps;
        _sightings = sightings;
        _places = places;
        _graphics = graphics;
        _regrowths = regrowths;
        _time = time;
        _random = random ?? Random.Shared;
        _banking = banking ?? new BankingPreferences();
        _zones = zones;
        _balance = new HarvestBalance(settings.Jobs);
        _upkeep = new HarvestUpkeep(settings, tables, (state, doing) => Publish(state, doing));
        _reporter = new HarvestReporter(settings, _upkeep);
        _attacks = new HarvestAttacks(settings, tables);
    }

    private static int LevelOf(CharacterState state, int jobId)
    {
        return MapHarvest.LevelOf(state, jobId);
    }

    private static int Carried(CharacterState state, int itemId)
    {
        return MapHarvest.Carried(state, itemId);
    }

    private static ActivityException Failure(string message, string key)
    {
        return new ActivityException(message, GameText.Of(HarvestTexts.Text(key)));
    }

    // What the profile or the character's levels make impossible, which no restart would change (D519).
    private static ActivityException Impossible(string message, string key)
    {
        return new ActivityException(message, GameText.Of(HarvestTexts.Text(key))) { IsFinal = true };
    }

    private static ActivityException RefusedFull(CharacterState state)
    {
        var reason = GameText.Of(HarvestTexts.Text("FailRefusedFull"), GameTextValue.Number(state.Weight), GameTextValue.Number(state.MaxWeight));

        return new ActivityException($"The server refused a harvest while the character carries {state.Weight} of {state.MaxWeight} pods.", reason) { IsFinal = true };
    }

    private static bool HasWanted(HarvestZone zone, CharacterState state)
    {
        return state.Elements.Values.Any(element => element.EnabledSkills.Any(skill => zone.CanUse(skill.SkillId, job => LevelOf(state, job))));
    }

    private static void Leave(HarvestTour tour, long mapId, bool inZone)
    {
        if (inZone)
            tour.Visit(mapId);
        else
            tour.Cross(mapId);
    }

    private static int? VertexOf(BotContext context, CharacterState state)
    {
        return state.MapId is { } mapId && state.Cell is { } cell && context.Maps.TryGet(mapId, out var map) && context.World.TryGetVertex(map, cell, out var vertex) ? vertex : null;
    }

    // The map changes from where the character stands to the nearest map a zone of the rotation still has to go through (D506), a
    // teleport counting as the changes the pathfinder weighs it at.
    private static int? ChangesTo(BotContext context, IReadOnlySet<long> remaining)
    {
        return VertexOf(context, context.State) is { } vertex && context.World.TryFind(vertex, remaining, WorldTravel.RulesOf(context), out var path)
            ? path.Steps.Sum(step => step.IsTeleport ? Math.Max(1, context.TeleportChanges) : 1)
            : null;
    }

    /// <inheritdoc/>
    public override async Task<bool> StepAsync(BotContext context, CancellationToken cancellationToken)
    {
        ArgumentNullException.ThrowIfNull(context);

        _context = context;
        _reporter.Begin(context);
        _attacks.Begin();

        if (await _busy.WaitAsync(context, Failure, cancellationToken).ConfigureAwait(false) || context.State is not { MapId: { } mapId } state)
            return true;

        LookAgainWhereTheWalkEnded(context, state);

        var current = CurrentOf(context);
        var zone = current.Zone;

        // The tours weigh the levels the character has now, so that a level gained brings a map back at once (D417).
        foreach (var member in _rotation)
            member.Tour.Know(state);

        if (await _upkeep.UpkeepAsync(context, cancellationToken).ConfigureAwait(false))
            return true;

        // A group the profile names, on the map the character stands on anyway, before anything is harvested there: the fight cuts
        // the step, and the next one goes on from this map, the tour as it was (D604).
        if (!_shut.IsLost(mapId) && _attacks.GroupTo(context, state) is { } group)
        {
            Publish(state, GameText.Counted(HarvestTexts.Text("DoingAttackOne"), HarvestTexts.Text("DoingAttackMany"), group.Monsters.Length));
            await _attacks.AttackAsync(context, group, cancellationToken).ConfigureAwait(false);

            return true;
        }

        // The map a group beat the character on is not harvested before the level asked, even stood on, in the zone or out (D582).
        if (_shut.IsLost(mapId))
        {
            if (zone.Maps.ContainsKey(mapId))
                current.Tour.Visit(mapId);
            else
                current.Tour.Cross(mapId);
        }
        else if (zone.Maps.ContainsKey(mapId))
        {
            See(state, mapId, zone, context.Time.GetUtcNow());

            if (VertexOf(context, state) is { } standing)
                current.Tour.Enter(standing);

            if (await HarvestAsync(context, state, zone, true, cancellationToken).ConfigureAwait(false))
                return true;

            current.Tour.Visit(mapId);
            WantOtherZones(context, zone, current.Tour);
            WantOtherLevel(context, zone, current.Tour);
        }
        else if (!state.IsInHavenBag && (!current.Tour.IsCrossed(mapId) || _regrownOn == mapId))
        {
            // Out of the zone, the profile's resources the server offers are taken on the way, once a tour (D439), and again where a
            // journey stayed for one grown back (D495).
            if (await HarvestAsync(context, state, zone, false, cancellationToken).ConfigureAwait(false))
                return true;

            current.Tour.Cross(mapId);
        }

        _regrownOn = null;

        await GoOnAsync(context, current, cancellationToken).ConfigureAwait(false);

        return true;
    }

    /// <inheritdoc/>
    /// <remarks>
    /// The owner's ask (D599): with <see cref="HarvestSettings.SafeJourneys"/>, the journeys go round the sub-areas above the
    /// character's level, as <see cref="HarvestSettings.SafeLevel"/> keeps the place out of them, and the maps a group beat it on
    /// (D582). The client's data does not tell an aggressive group from another (client.md), so a sub-area's level stands for its
    /// monsters'. The sub-areas of the place harvested are the profile's own choice, gone through whatever their level.
    /// </remarks>
    public override WorldPathRules JourneyRules(WorldPathRules rules, CharacterState state)
    {
        ArgumentNullException.ThrowIfNull(rules);
        ArgumentNullException.ThrowIfNull(state);

        if (!_settings.SafeJourneys)
            return rules;

        var above = AboveLevel(state.Level ?? 0);
        var place = _rotation.SelectMany(zone => zone.Zone.SubAreas).Where(above.Contains).ToHashSet();

        return rules with { AvoidedSubAreas = place.Count is 0 ? above : above.Except(place).ToFrozenSet(), AvoidedMaps = _shut.LostMaps() };
    }

    // The sub-areas above a level, none for a level unknown, kept until the level changes: journeys ask at every map change.
    private FrozenSet<int> AboveLevel(int level)
    {
        if (level <= 0)
            return FrozenSet<int>.Empty;

        if (_above is { } known && known.Level == level)
            return known.SubAreas;

        var above = new HashSet<int>();

        foreach (var subArea in _atlas.SubAreas.Span)
        {
            if (subArea.Level > level)
                above.Add(subArea.Id);
        }

        _above = (level, above.ToFrozenSet());

        return _above.Value.SubAreas;
    }

    /// <inheritdoc/>
    /// <remarks>Never going on full (D578): the character harvests over its pods.</remarks>
    public override bool IsFull(CharacterState state)
    {
        ArgumentNullException.ThrowIfNull(state);

        return _settings.DepositTo is not HarvestDepositPlace.GoOnFull && state.MaxWeight > 0 && state.Weight * 100L >= (long)FullAt * state.MaxWeight;
    }

    /// <inheritdoc/>
    public override bool Deposits(InventoryItem stack)
    {
        ArgumentNullException.ThrowIfNull(stack);

        return (_settings.Deposit is HarvestDeposit.AllButWorn || DepositedItems().Contains(stack.ItemId)) && _tables.Items.IsDeposited(stack.ItemId) && !Keeps(stack);
    }

    /// <inheritdoc/>
    /// <remarks>
    /// The equipment it does not wear, when the profile keeps it (D592), and the empty soul stones, when it captures souls (D604):
    /// neither the bank nor the guild's chest gets them.
    /// </remarks>
    public override bool Keeps(InventoryItem stack)
    {
        ArgumentNullException.ThrowIfNull(stack);

        return (_settings.KeepEquipment && _tables.Items.IsEquipment(stack.ItemId)) || (CapturesSouls && SoulCapture.Stones.ContainsKey(stack.ItemId));
    }

    /// <inheritdoc/>
    public override async Task<bool> UnloadAsync(BotContext context, CancellationToken cancellationToken)
    {
        ArgumentNullException.ThrowIfNull(context);

        Publish(context.State, GameText.Of(HarvestTexts.Text("DoingBank")));

        if (_settings.DepositTo is HarvestDepositPlace.GuildChest && await GuildChestAsync(context, cancellationToken).ConfigureAwait(false))
            return true;

        // Measured on the owner's miner of 24 November (D517): no bank found from a mine whose door the server refused once. Any
        // banking that fails is tried again up the ladder, a journey of its own each time (D518).
        var useZaaps = _banking.UseZaapsOf(_settings.OwnBanking, _settings.UseZaaps);
        var outcome = await _bankings.TryAsync(
            context,
            "the bank",
            token => context.BankAsync(Deposits, 0, useZaaps, token),
            banked => Unloaded(banked, context.State),
            cancellationToken).ConfigureAwait(false);

        if (!Unloaded(outcome, context.State))
            return false;

        if (outcome is BankOutcome.Done)
            _reporter.Banked();

        // Measured: what the settings leave in the inventory may weigh more than the share the character banks at;
        // the activity says so, rather than go back to the bank at every step.
        if (IsFull(context.State))
            throw StillFull(context.State);

        Publish(context.State, GameText.Of(HarvestTexts.Text("DoingReturn")));

        return true;
    }

    /// <inheritdoc/>
    public override InterruptionResponse OnInterrupted(Interruption reason)
    {
        _fight = null;
        _busy.Reset();

        var attacked = _attacks.TakeAttacking();

        if (reason is Interruption.Fight)
        {
            // Measured: a protector attacks as the character's own harvest ends, the objects' events between (D144); the fight
            // may be answered once over, when it began between two steps (D266). A step that sent an attack began its own (D604).
            var kind = attacked ? FightKind.Attack
                : _context is { UseEndedAt: { } ended, FightBeganAt: { } began } && began >= ended && began - ended <= _protectorDelay ? FightKind.Protector
                : FightKind.Aggression;

            _fight = kind;
            _fightItem = kind is FightKind.Protector ? _lastTarget : null;
            _reporter.Fought(kind);

            // Something done for the tour, which would otherwise take a journey stopped for a group for one going round (D488).
            if (kind is FightKind.Attack)
                _current?.Tour.Attacked();
        }

        var key = reason switch
        {
            Interruption.Fight => _fight switch
            {
                FightKind.Protector => "DoingFightProtector",
                FightKind.Attack => "DoingFightAttack",
                _ => "DoingFightAggression",
            },
            Interruption.Player => "DoingPlayer",
            Interruption.Disconnected => "DoingDisconnected",
            _ => null,
        };

        if (key is not null)
            _reporter.Interrupted(Zone, GameText.Of(HarvestTexts.Text(key)));

        // The harvest's own attack is no cut of its step: it goes on once the fight is won, as the hunt does (D604).
        if (reason is not Interruption.Fight || _fight is FightKind.Attack)
            return InterruptionResponse.Resume;

        return _settings.AfterFight switch
        {
            HarvestAfterFight.Pause => InterruptionResponse.Pause,
            HarvestAfterFight.Stop => InterruptionResponse.Stop,
            _ => InterruptionResponse.Resume,
        };
    }

    /// <inheritdoc/>
    /// <remarks>
    /// A fight lost, the character comes back with half its life (D481): the activity answers it as its settings say,
    /// resumed once it regained its whole life (D198, D481). However many are lost in a row, the harvest
    /// goes on: measured, a protector beat a farmer 11 times in 14, and the harvest D198 stopped at the third idled until the
    /// server closed the connection, the owner's choice (D481).
    /// </remarks>
    public override InterruptionResponse OnFightOver(FightEnd? ending, InterruptionResponse response)
    {
        if (ending is not { Outcome: FightOutcome.Lost })
            return response;

        _regaining = true;

        // The owner's ask after its farmer lost 31 fights of 25 and 26 November on two maps of its zone, coming back to them
        // after each (D582): the map a group attacked and beat it on, the one the fight began from rather than the fight's own,
        // stays out of the tours until the character is within 20 levels of the highest monster it fought. A protector comes of
        // the resource harvested, wherever it grows: it shuts no map.
        if (_fight is FightKind.Aggression && ending.FromMapId is { } lostOn)
            _shut.Lost(lostOn, HarvestShutMaps.LevelAsked(ending.HighestMonsterLevel, _context?.State.Level));

        // A group the harvest chose to attack says nothing of the map's own: the map stays in the tours, its groups left alone (D604).
        if (_fight is FightKind.Attack && (ending.FromMapId ?? _context?.State.MapId) is { } attackedOn)
            _attacks.Lost(attackedOn);

        return _settings.AfterLostFight switch
        {
            HarvestAfterFight.Pause => InterruptionResponse.Pause,
            HarvestAfterFight.Stop => InterruptionResponse.Stop,
            _ => InterruptionResponse.Resume,
        };
    }

    /// <inheritdoc/>
    public override async Task RecoverAsync(BotContext context, Interruption reason, CancellationToken cancellationToken)
    {
        ArgumentNullException.ThrowIfNull(context);

        await Recovery.SettleAsync(context, cancellationToken).ConfigureAwait(false);

        if (_regaining)
            await _upkeep.RegainAsync(context, cancellationToken).ConfigureAwait(false);

        _regaining = false;
    }

    /// <inheritdoc/>
    /// <remarks>The rotation is drawn again and every tour begins anew; what the activity counted, the balance of its professions and the maps its tours leave out for what the character is stay (D519, D581).</remarks>
    public override void Restart()
    {
        _busy.Reset();
        _journeys.Reset();
        _bankings.Reset();
        _skipped.Clear();
        _rotation = [];
        _lengthened = false;
        _current = null;
        _skippedOn = default;
        _unarrivedOn = null;
        _regrownOn = null;
        _fight = null;
        _fightItem = null;
        _attacks.Restart();
        Volatile.Write(ref _waitingUntil, NotWaiting);
    }

    /// <inheritdoc/>
    public override GameText? Describe(Interruption reason)
    {
        return (reason, _fight, _fightItem) switch
        {
            (Interruption.Fight, FightKind.Protector, { } item) => GameText.Of(HarvestTexts.Text("NoteProtectorOf"), GameTextValue.Item(item)),
            (Interruption.Fight, FightKind.Protector, null) => GameText.Of(HarvestTexts.Text("NoteProtector")),
            (Interruption.Fight, FightKind.Aggression, _) => GameText.Of(HarvestTexts.Text("NoteAggression")),
            (Interruption.Fight, FightKind.Attack, _) => GameText.Of(HarvestTexts.Text("NoteAttack")),
            _ => null,
        };
    }

    private ActivityException StillFull(CharacterState state)
    {
        var key = FullOfKept(state) ? "FailStillFullEquipment" : _settings.Deposit is HarvestDeposit.Harvest ? "FailStillFullHarvest" : "FailStillFullAll";
        var reason = GameText.Of(HarvestTexts.Text(key), GameTextValue.Number(state.Weight), GameTextValue.Number(state.MaxWeight), GameTextValue.Number(FullAt));

        return new ActivityException($"The character is still full once banked, {state.Weight} of {state.MaxWeight} pods.", reason) { IsFinal = true };
    }

    // Whether the character would no longer be full without the equipment its profile keeps (D592), which the player alone takes out.
    private bool FullOfKept(CharacterState state)
    {
        var kept = state.Inventory.Values.Where(stack => !stack.IsWorn && Keeps(stack)).Sum(stack => (_tables.Items.TryGetItem(stack.ItemId, out var item) ? item.Weight : 0) * (long)stack.Quantity);

        return kept > 0 && (state.Weight - kept) * 100L < (long)FullAt * state.MaxWeight;
    }

    // The bank took what it may, or none of what the guild's chest left while the bags are no longer full: the unloading did what
    // it is for, as the owner's bot judged it by the pods (BillBot); measured on 25 November, the harvest ended on a bank that
    // refused a quest's objects alone, its bags at 2 % of their pods.
    private bool Unloaded(BankOutcome outcome, CharacterState state)
    {
        return outcome is BankOutcome.Done || (outcome is BankOutcome.Refused && !IsFull(state));
    }

    private async Task<bool> GuildChestAsync(BotContext context, CancellationToken cancellationToken)
    {
        var chests = _places.MapsDrawing(GuildChest.GfxId);
        var outcome = await context.GuildChestAsync(chests, Deposits, cancellationToken).ConfigureAwait(false);

        if (outcome is BankOutcome.Done)
        {
            _reporter.Banked();
            _reporter.ChestWarning = null;

            // Measured: what the harvest does not bring may weigh above the share; the character's own chest takes what is left.
            if (!IsFull(context.State))
            {
                Publish(context.State, GameText.Of(HarvestTexts.Text("DoingReturn")));

                return true;
            }
        }
        else
        {
            // What the chest refused, or all when none was reached, goes to the character's own chest, and the card says so (D147).
            _reporter.ChestWarning = outcome is BankOutcome.Refused ? "WarningChestRefused" : "WarningChestNone";
        }

        return false;
    }

    private HarvestRotationZone CurrentOf(BotContext context)
    {
        if (_current is { } current)
            return current;

        if (_settings.Place is HarvestPlace.Automatic)
        {
            Draw(context);

            if (_current is null)
                throw Impossible("No sub-area holds a resource the character can harvest.", "FailNoPlace");

            return _current;
        }

        IReadOnlySet<long>? within = null;

        if (_settings.Place is HarvestPlace.Zone && (_zones is null || !_zones.TryResolve(_settings.Zone, out within)))
            throw Impossible("The zone this profile names is not in the project.", "FailZoneGone");

        var zone = HarvestZone.Of(_settings, _atlas, _graph, _tables.Jobs, _maps, HarvestZone.PlacedFor(_settings, _tables.Jobs, _places, _graphics), within: within);

        if (zone.Maps.Count is 0 || zone.Targets.Count is 0)
            throw Impossible("The zone holds no map to harvest.", "FailNoZone");

        _rotation = [new HarvestRotationZone(null, zone, NewTour())];

        return _current = _rotation[0];
    }

    private HarvestTour NewTour()
    {
        return new HarvestTour(_sightings, _graphics, _regrowths, _time, _shut);
    }

    // Draws the sub-areas the activity goes through in turn, the ones it already went through keeping their tour (D391).
    private void Draw(BotContext context)
    {
        var drawn = new List<HarvestRotationZone>();

        foreach (var subArea in PlacesOf(context))
        {
            var member = _rotation.Find(zone => zone.SubAreaId == subArea);

            if (member is null)
            {
                var zone = HarvestZone.Of(_settings, _atlas, _graph, _tables.Jobs, _maps, chosen: [subArea]);

                if (zone.Maps.Count is 0 || zone.Targets.Count is 0)
                    continue;

                member = new HarvestRotationZone(subArea, zone, NewTour());
            }

            member.Done = false;
            drawn.Add(member);
        }

        // Nothing drawn: the zones the activity has stay, as a level gained moves nothing for want of a sub-area (D166).
        if (drawn.Count is 0)
            return;

        // The zones that lengthened the rotation stay in it: drawn again, the rotation would wait as it did before them (D588).
        foreach (var spare in _rotation.Where(member => member.Spare && !drawn.Contains(member)))
        {
            spare.Done = false;
            drawn.Add(spare);
        }

        _rotation = drawn;

        if (_current is null || !drawn.Contains(_current))
            _current = drawn[0];
    }

    // The sub-areas richest in what the character can harvest now, the rotation drawn from the best ten it can travel to (D166, D391).
    private IReadOnlyList<int> PlacesOf(BotContext context)
    {
        var levels = context.State.Jobs.Values.ToDictionary(job => job.JobId, job => job.Level);
        var ranking = RankingOf(context);

        if (ranking.Candidates.Count is 0)
            return [];

        // The zone of each profession's best resource stays in the rotation, the professions in the order they are to be harvested.
        var order = _settings.Mode is HarvestMode.ByProfession && _settings.Order is HarvestOrder.Balanced
            ? _balance.Order()
            : [.. ranking.Tops.Keys.OrderByDescending(job => levels.GetValueOrDefault(job)).ThenBy(job => job)];
        var given = order.Where(ranking.Tops.ContainsKey).Select(job => ranking.Tops[job]);
        var drawn = PlaceRotation.Draw(ranking.Candidates.Select(candidate => new RotationCandidate(candidate.SubAreaId, candidate.Score)), given, _settings.Rotation, SubAreaReach.Of(context, _atlas), _random);

        // None reachable: the richest, which the journey will say it cannot reach.
        return drawn.Count > 0 ? drawn : [ranking.Candidates[0].SubAreaId];
    }

    private PlaceRanking RankingOf(BotContext context)
    {
        var state = context.State;
        var levels = state.Jobs.Values.ToDictionary(job => job.JobId, job => job.Level);

        return AutomaticPlace.Reckon(HarvestZone.TargetsOf(_settings, _tables.Jobs).Values, state.Level ?? 0, levels, _settings.SafeLevel, _settings.IsolatedMaps, _atlas, _graph, _places, _graphics, CurrentTierOnly());
    }

    // Every zone of the rotation would wait, even hurried: the next richest sub-areas it lacks lengthen it, once a run, so that the
    // character harvests poorer ones rather than wait for nothing (D588). A rotation of one is the owner's choice to stay.
    private bool Lengthen(BotContext context)
    {
        if (_lengthened || _settings.Place is not HarvestPlace.Automatic || _settings.Rotation <= 1)
            return false;

        _lengthened = true;

        var ranking = RankingOf(context);
        var beyond = PlaceRotation.Beyond(
            ranking.Candidates.Select(candidate => new RotationCandidate(candidate.SubAreaId, candidate.Score)),
            _rotation.Select(member => member.SubAreaId).OfType<int>(),
            HarvestRotation.Spares,
            SubAreaReach.Of(context, _atlas));
        var added = new List<int>();

        foreach (var subArea in beyond)
        {
            var zone = HarvestZone.Of(_settings, _atlas, _graph, _tables.Jobs, _maps, chosen: [subArea]);

            if (zone.Maps.Count is 0 || zone.Targets.Count is 0)
                continue;

            _rotation.Add(new HarvestRotationZone(subArea, zone, NewTour()) { Spare = true });
            added.Add(subArea);
        }

        if (added.Count > 0)
            BotLog.RotationLengthened(context.Log, context.State.Key.CharacterId, added.Count, added);

        return added.Count > 0;
    }

    private bool CurrentTierOnly()
    {
        return _settings.Mode is HarvestMode.ByProfession && _settings.CurrentTierOnly;
    }

    private bool LowerTiersOnTheWay()
    {
        return CurrentTierOnly() && _settings.LowerTiersOnTheWay;
    }

    private FrozenSet<int> DepositedItems()
    {
        return _deposited ??= _tables.Jobs.Skills.ToArray()
            .Where(skill => skill.GatheredItemId != Skill.NoItem)
            .Select(skill => skill.GatheredItemId)
            .Concat(_atlas.Harvestables.ToArray())
            .ToFrozenSet();
    }

    private void See(CharacterState state, long mapId, HarvestZone zone, DateTimeOffset now)
    {
        var elements = new List<SightedElement>();

        foreach (var element in state.Elements.Values)
        {
            foreach (var skill in element.EnabledSkills)
            {
                if (zone.Harvests.TryGetValue(skill.SkillId, out var item))
                    elements.Add(new SightedElement(element.ElementId, skill.SkillId, item, true));
            }

            foreach (var skill in element.DisabledSkills)
            {
                if (zone.Harvests.TryGetValue(skill.SkillId, out var item))
                    elements.Add(new SightedElement(element.ElementId, skill.SkillId, item, false));
            }
        }

        _sightings.SeenElements(mapId, elements, now);
    }

    // The state is the step's, read once: a map the server named since is seen after the use, against the map the step began on.
    private async Task<bool> HarvestAsync(BotContext context, CharacterState state, HarvestZone zone, bool inZone, CancellationToken cancellationToken)
    {
        // What was left for a visit stays left on that map and in that zone of it only: another zone of the map has other neighbours (D425).
        if (_skippedOn != (state.MapId, VertexOf(context, state)))
        {
            _skipped.Clear();
            _skippedOn = (state.MapId, VertexOf(context, state));
        }

        var candidates = Candidates(context, zone, state);

        if (candidates.Count is 0)
            return false;

        var (elementId, target) = candidates[0];
        var doing = candidates.Count > 1
            ? GameText.Counted(HarvestTexts.Text("DoingHarvestOne"), HarvestTexts.Text("DoingHarvestMany"), candidates.Count - 1, GameTextValue.Item(target.ItemId))
            : GameText.Of(HarvestTexts.Text("DoingHarvestLast"), GameTextValue.Item(target.ItemId));

        Publish(state, doing, elementId);

        var before = Carried(state, target.ItemId);

        _lastTarget = target.ItemId;

        var outcome = await context.UseAsync(elementId, target.SkillId, cancellationToken).ConfigureAwait(false);

        if (outcome is UseOutcome.Used)
        {
            _fullRefusals.Reset();

            // The objects come within milliseconds of the harvest's end, in no set order (D75).
            await context.WaitUntilAsync(after => Carried(after, target.ItemId) != before, _objectsDelay, cancellationToken).ConfigureAwait(false);

            _reporter.Harvested(target.ItemId, Math.Max(0, Carried(context.State, target.ItemId) - before));
            _balance.Record(target.JobId);

            // Only the zone's own harvests keep it from being swept for nothing: what the way gave says nothing of it (D128), nor
            // does a lower tier taken in passing, which the tour does not go through the zone for (D617).
            if (inZone && !zone.IsOutgrown(target.SkillId, job => LevelOf(state, job)))
                _current?.Tour.Harvested();
            else
                _current?.Tour.HarvestedOnTheWay();
        }
        else if (outcome is not UseOutcome.Busy)
        {
            // Going on full (D578), harvests refused in a row over the pods are the pods' doing, not the elements': every element
            // of the zone would be refused in turn, the tours going round it for nothing. The harvest ends, saying why.
            if (outcome is UseOutcome.Refused && _settings.DepositTo is HarvestDepositPlace.GoOnFull && FullPods.Holds(context.State))
            {
                if (_fullRefusals.Refused())
                    throw RefusedFull(context.State);
            }
            else if (outcome is UseOutcome.Refused)
            {
                _fullRefusals.Reset();
            }

            _skipped.Add(elementId);

            // A use that failed, no journey of the tour stops for again on that map: it would call the character back to it at every
            // crossing (D392, D507). What is out of reach is not: that is the cell's and the zone's the character came by, which
            // the next crossing weighs again.
            if (state.MapId is { } failedOn)
                _current?.Tour.LeaveElement(failedOn, elementId);
        }

        // Moved to another map on the way, the server's doing as on a map action's cell, the character left the map it was going
        // through: it is gone through, or crossed out of the zone, or the tour would come back to it again and again, the element
        // as far out of reach (D488). The move may reach the state after the walk ended, its refusal first, so a walk that did not
        // arrive leaves its map for the next step to look at again.
        if (state.MapId is { } left && _current is { } current)
        {
            if (context.State.MapId != left)
                Leave(current.Tour, left, inZone);
            else if (outcome is UseOutcome.NotWalked)
                _unarrivedOn = (current.Tour, left, inZone, context.Time.GetUtcNow());
        }

        Publish(context.State, doing);

        return true;
    }

    // The step right after a use whose walk did not arrive, before anything of its own moves the character: on another map, the
    // server moved it on the way.
    private void LookAgainWhereTheWalkEnded(BotContext context, CharacterState state)
    {
        if (_unarrivedOn is { } unarrived && state.MapId != unarrived.MapId && context.Time.GetUtcNow() - unarrived.At <= context.Delays.BetweenSteps + _nextStepSlack)
            Leave(unarrived.Tour, unarrived.MapId, unarrived.InZone);

        _unarrivedOn = null;
    }

    private List<(int ElementId, HarvestTarget Target)> Candidates(BotContext context, HarvestZone zone, CharacterState state)
    {
        return MapHarvest.Candidates(context, TakenOf(zone, state), state, _skipped);
    }

    // The zone's skills in the activity's order, those below their professions' current tiers at the character's levels now left
    // out (D599), so that no tour goes to a map for one, nor a journey stays for one grown back, nor a detour seeks one.
    private FrozenDictionary<int, HarvestTarget> TargetsOf(HarvestZone zone, CharacterState state)
    {
        return zone.Floor(Ordered(zone), job => LevelOf(state, job));
    }

    // What the step takes on the map it stands on, and what a journey stops on a map it crosses for: the skills of TargetsOf, and,
    // when the profile takes the lower tiers on the way, those below the current tiers after them, the map's best first (D617).
    private FrozenDictionary<int, HarvestTarget> TakenOf(HarvestZone zone, CharacterState state)
    {
        var ordered = Ordered(zone);
        var floored = zone.Floor(ordered, job => LevelOf(state, job));

        if (!LowerTiersOnTheWay() || ReferenceEquals(floored, ordered))
            return floored;

        return ordered.ToFrozenDictionary(pair => pair.Key, pair => floored.ContainsKey(pair.Key) ? pair.Value : pair.Value with { Priority = LowerTierPriority + pair.Value.Priority });
    }

    private FrozenDictionary<int, HarvestTarget> Ordered(HarvestZone zone)
    {
        return _settings.Mode is HarvestMode.ByProfession && _settings.Order is HarvestOrder.Balanced ? _balance.Prioritise(zone.Targets) : zone.Targets;
    }

    private async Task GoOnAsync(BotContext context, HarvestRotationZone current, CancellationToken cancellationToken)
    {
        var zone = current.Zone;
        var tour = current.Tour;

        // A part of the map just gone through that the character could not walk to comes first, a map away (D495).
        if (tour.TakeLevel() is { } level)
        {
            await GoRoundAsync(context, level, cancellationToken).ConfigureAwait(false);

            return;
        }

        var remaining = tour.Remaining(zone);

        if (remaining.Count is 0 && tour.OtherZones.Count is 0)
        {
            await RotateAsync(context, current, cancellationToken).ConfigureAwait(false);

            return;
        }

        var state = context.State;
        FrozenSet<int> zones = [.. tour.OtherZones];
        var target = TargetOf(context, state, remaining, zones, out var next);
        var inZone = state.MapId is { } mapId && zone.Maps.ContainsKey(mapId);

        Publish(state, GameText.Of(HarvestTexts.Text(inZone ? "DoingTravel" : "DoingReturn")), next: next);

        // A map the journey crosses is harvested if the server offers a wanted element on it, whether the tour holds it back as
        // growing or not, the reckoned time being only a guess (D392), whether it is of the zone or not, the profile's resources
        // being wanted anywhere (D439), and whether the tour went through it already, the element grown back since (D507). An
        // element whose use failed on that map in the tour is no reason to stop. The journey asks it of the map's own
        // information, with a list of its own, so that nothing is left skipped for the map the character stands on.
        bool Harvestable(CharacterState crossed)
        {
            // A group the profile names stops it too, on the map it crosses anyway; the attack is the next step's (D604).
            if (crossed.MapId is { } attackedOn && !_shut.IsLost(attackedOn) && _attacks.GroupTo(context, crossed) is not null)
                return true;

            if (crossed.MapId is not { } crossedId || _shut.IsLost(crossedId) || MapHarvest.Candidates(context, TakenOf(zone, crossed), crossed, [.. tour.ElementsLeftOn(crossedId)]).Count is 0)
                return false;

            // Out of the zone, a map crossed already in this tour is harvested again only where the journey stopped for it.
            if (tour.IsCrossed(crossedId))
                _regrownOn = crossedId;

            return true;
        }

        // The map the journey is about to leave holds a wanted element that grew back since the character came: it stays for it (D495).
        bool Regrown(CharacterState came, CharacterState now)
        {
            if (!MapHarvest.Regrown(context, TargetsOf(zone, now), came, now))
                return false;

            _regrownOn = now.MapId;
            BotLog.StayedForRegrowth(context.Log, now.Key.CharacterId, now.MapId ?? 0);

            return true;
        }

        switch (await context.TravelAsync(remaining, zones, Harvestable, Regrown, true, cancellationToken).ConfigureAwait(false))
        {
            case TravelOutcome.Arrived:
                _journeys.Reset();

                if (tour.Arrived())
                    GoneRound(context, current);

                break;
            case TravelOutcome.NoPath:
                // The journey also ends so once every way it tried failed and was left out for it: only the graph and the character's
                // rules, asked again with none left out, tell a map no way leads to, and only from a zone of a map the graph leaves, a
                // bank's inside or a mine's pocket saying nothing of the maps beyond; the ladder's last rung leaves those. That fact the
                // next tours keep: sought again at each, the farmer's journey found no way every second and the character stood still
                // until it was attacked. The zone is then left as any other whose maps are done, and ends the activity when nothing of it
                // can be reached (D571).
                var shut = VertexOf(context, context.State) is { } here && !_graph.EdgesFrom(here).IsEmpty
                    && !context.World.TryFind(here, remaining, WorldTravel.RulesOf(context), out _);

                foreach (var map in remaining)
                {
                    if (shut)
                        tour.NoWay(map);
                    else
                        tour.Unreach(map);
                }

                foreach (var vertex in zones)
                    tour.GiveUp(vertex);

                // Only zones of maps already gone through were wanted: nothing of the tour is lost, the next step goes on without them.
                if (remaining.Count is 0)
                    break;

                // Not dropped from the rotation, which would draw it again with a tour that knows nothing of those maps (D571).
                if (shut)
                {
                    _journeys.Reset();

                    break;
                }

                // A zone of the rotation the character cannot reach is left for the others; the activity ends when none is left (D391).
                if (_rotation.Count > 1 && _settings.Place is HarvestPlace.Automatic)
                {
                    _rotation.Remove(current);
                    _current = NextOf(context, null) ?? _rotation[0];
                    _journeys.Reset();

                    break;
                }

                if (await _journeys.ClimbAsync(context, "the journey to the zone", cancellationToken).ConfigureAwait(false) is null)
                    throw Failure("No map of the zone can be reached, even once put back in order and out of the map.", "FailUnreachable");

                break;
            default:
                // A detour to a zone of a map already gone through is optional: its failure is given up and counts for nothing.
                if (target is { } failed && zones.Contains(failed))
                {
                    tour.GiveUp(failed);

                    break;
                }

                if (target is { } unreached)
                    tour.Unreach(_graph.Vertices.Span[unreached].MapId);

                if (await _journeys.ClimbAsync(context, "the journey through the zone", cancellationToken).ConfigureAwait(false) is null)
                    throw Failure("The way through the zone failed again and again, even once put back in order and out of the map.", "FailLost");

                break;
        }

        Publish(context.State, GameText.Of(HarvestTexts.Text("DoingTravel")));
    }

    // Nothing of the zone is ready now: the activity goes on to the zone of the rotation left longest ago that has maps to go through,
    // else to a map whose resources' shortest time is past, and waits only when every one still grows back or was swept for nothing
    // (D145, D391, D587).
    private async Task RotateAsync(BotContext context, HarvestRotationZone current, CancellationToken cancellationToken)
    {
        var now = context.Time.GetUtcNow();
        var zone = current.Zone;
        var tour = current.Tour;

        // Some maps still growing back leave the tour unfinished: it goes on from them when the rotation comes back.
        if (tour.NextReady(zone) is null)
        {
            var harvested = tour.HasHarvested;

            if (!tour.Next(zone))
            {
                _rotation.Remove(current);

                // Maps no way leads to that may hold a resource may grow reachable with a level: a failure the run restarts from, not a final one.
                if (_rotation.Count is 0)
                    throw tour.Shut(zone) > 0 ? Failure("No map of the zone can be reached.", "FailUnreachable") : Impossible("No map of the zone holds a resource to harvest.", "FailNothing");

                _current = NextOf(context, null) ?? _rotation[0];

                return;
            }

            // A tour that harvested nothing leaves the zone to grow back before the next sweeps it again: a minute, or until the
            // first map should have grown back, when the host knows (D128, D145).
            current.DryUntil = harvested ? null : tour.NextReady(zone) ?? now + _regrowthDelay;
        }

        current.CompletedAt = now;
        current.Done = true;

        // A level gained, or what the host learned since, moves the zones of the next round (D166).
        if (_settings.Place is HarvestPlace.Automatic && _rotation.TrueForAll(member => member.Done))
            Draw(context);

        // The tour just made may have been hurried: the reckoning orders the rotation again while some map is ready by it (D587).
        HarvestRotation.Calm(_rotation);

        if ((NextOf(context, current) ?? HarvestRotation.Hurry(_rotation, now, current, (_, remaining) => ChangesTo(context, remaining))) is { } next)
        {
            _current = next;

            return;
        }

        if (Lengthen(context) && NextOf(context, current) is { } spare)
        {
            _current = spare;

            return;
        }

        // Every zone of the rotation still grows back, even by the shortest times known, or was swept for nothing: waited for here,
        // until the first should be ready.
        if (HarvestRotation.WakeAt(_rotation, now) is { } ready)
        {
            await WaitGrowAsync(context, zone, ready, cancellationToken).ConfigureAwait(false);

            return;
        }

        Publish(context.State, GameText.Of(HarvestTexts.Text("DoingWaitGrow")));
        await WaitAsync(context, zone, now + _regrowthDelay, cancellationToken).ConfigureAwait(false);
    }

    // The zone of the rotation to go through next, the nearest of the round not yet gone to, the zone just left last (D506).
    private HarvestRotationZone? NextOf(BotContext context, HarvestRotationZone? left)
    {
        return HarvestRotation.Next(_rotation, context.Time.GetUtcNow(), left, (_, remaining) => ChangesTo(context, remaining));
    }

    // A tour going round gets nowhere, whatever keeps it from going through the map it comes back to: its other maps are left for
    // this tour, which then ends as any other, waiting or moving on when nothing was harvested, and the card says so (D488).
    private void GoneRound(BotContext context, HarvestRotationZone current)
    {
        var state = context.State;
        var tour = current.Tour;
        var mapId = state.MapId ?? 0;

        BotLog.TourGoneRound(context.Log, state.Key.CharacterId, tour.Round, mapId, tour.IdleArrivals);
        _reporter.RoundWarning = GameText.Of(HarvestTexts.Text("WarningGoneRound"), GameTextValue.Number(tour.Round), GameTextValue.Map(mapId));
        tour.GiveUpRemaining(current.Zone);
    }

    // The vertex the journey will end on, and the map it goes to first.
    private int? TargetOf(BotContext context, CharacterState state, HashSet<long> remaining, FrozenSet<int> zones, out long? next)
    {
        next = null;

        if (VertexOf(context, state) is not { } vertex || !context.World.TryFind(vertex, remaining, zones, WorldTravel.RulesOf(context), out var path))
            return null;

        next = path.Steps.Count > 0 ? _graph.Vertices.Span[path.Steps[0].To].MapId : null;

        return path.To;
    }

    // A map done, the zones of it where a wanted resource stood that the character's own zone could not reach become places of the tour, once
    // each: the graph has no edge between two zones of a map, so the journey leaves the map and comes back by another side (D425).
    private void WantOtherZones(BotContext context, HarvestZone zone, HarvestTour tour)
    {
        var state = context.State;

        if (state.MapId is not { } mapId || VertexOf(context, state) is not { } here)
            return;

        foreach (var other in MapHarvest.OtherZones(context, TargetsOf(zone, state), state))
        {
            if (!_graph.TryGetVertex(mapId, other, out var vertex))
            {
                BotLog.ZoneLeftAlone(context.Log, state.Key.CharacterId, mapId, other, MostZoneChanges);

                continue;
            }

            if (tour.IsEntered(vertex) || tour.OtherZones.Contains(vertex))
                continue;

            if (context.World.TryFind(here, FrozenSet<long>.Empty, new HashSet<int> { vertex }, WorldTravel.RulesOf(context), out var path) && path.Steps.Count <= MostZoneChanges)
            {
                tour.WantZone(vertex);
                BotLog.ZoneWanted(context.Log, state.Key.CharacterId, mapId, other, path.Steps.Count);
            }
            else
            {
                BotLog.ZoneLeftAlone(context.Log, state.Key.CharacterId, mapId, other, MostZoneChanges);
            }
        }
    }

    // A map done, the part of it where wanted resources stood that the character could not walk to, such as a mine's ledge below a
    // cliff, becomes the tour's next place, once a tour: its neighbour on the side the part touches, then the scroll back onto it (D495).
    private void WantOtherLevel(BotContext context, HarvestZone zone, HarvestTour tour)
    {
        var state = context.State;

        if (VertexOf(context, state) is not { } here || MapHarvest.OtherLevel(context, TargetsOf(zone, state), state) is not { } level)
            return;

        // The way back onto the map is one more change: the detour costs no more than a zone's (D425).
        if (level.MapId > int.MaxValue || !context.World.TryFind(here, new HashSet<long> { level.NeighbourId }, WorldTravel.RulesOf(context), out var path)
            || path.Steps.Count >= MostZoneChanges)
        {
            BotLog.LevelLeftAlone(context.Log, state.Key.CharacterId, level.MapId, level.Side, MostZoneChanges);

            return;
        }

        if (tour.WantLevel(level))
            BotLog.LevelWanted(context.Log, state.Key.CharacterId, level.MapId, level.Side, level.NeighbourId);
    }

    // Goes to the neighbour on the part's side, then back onto the map by a cell of that side's edge that leads to the part. Either
    // way fails, the part is given up for the tour and counts for nothing against the journeys that end the activity, as a zone's detour.
    // Back on the ledge, the next journey leaves by the ways it can walk to, those it cannot being left out (WorldTravel).
    private async Task GoRoundAsync(BotContext context, MapLevel level, CancellationToken cancellationToken)
    {
        Publish(context.State, GameText.Of(HarvestTexts.Text("DoingTravel")));

        var outcome = await context.TravelAsync(new HashSet<long> { level.NeighbourId }, cancellationToken).ConfigureAwait(false);
        var state = context.State;

        if (outcome is not TravelOutcome.Arrived || state.MapId != level.NeighbourId || state.Cell is not { } cell || !context.Maps.TryGet(level.NeighbourId, out var neighbour)
            || !RoleplayPaths.TryFindNearest(context, neighbour, cell, [.. level.Arrivals.Select(arrival => MapEntries.LeftFrom(arrival, level.Side))], out var path))
        {
            BotLog.LevelNotEntered(context.Log, state.Key.CharacterId, level.MapId, level.Side);

            return;
        }

        var changed = await MapChange.ScrollAsync(context, level.NeighbourId, path, (int)level.MapId, null, cancellationToken).ConfigureAwait(false);

        if (changed is not MapChangeOutcome.Changed || context.State.MapId != level.MapId)
        {
            BotLog.LevelNotEntered(context.Log, state.Key.CharacterId, level.MapId, level.Side);

            return;
        }

        // A visit of its own, wherever on that edge the server placed the character: what the other part left out of reach is tried
        // again from where it stands.
        _skippedOn = default;
        BotLog.LevelEntered(context.Log, state.Key.CharacterId, level.MapId, level.Side);
    }

    private async Task WaitGrowAsync(BotContext context, HarvestZone zone, DateTimeOffset ready, CancellationToken cancellationToken)
    {
        var wait = ready - context.Time.GetUtcNow();

        if (wait <= TimeSpan.Zero)
            return;

        Publish(context.State, GameText.Of(HarvestTexts.Text("DoingWaitGrowFor"), GameTextValue.Number((long)Math.Ceiling(wait.TotalSeconds))));
        await WaitAsync(context, zone, ready, cancellationToken).ConfigureAwait(false);
    }

    // A wait on purpose, which the run's safety net does not take for an activity stuck (D519).
    private async Task WaitAsync(BotContext context, HarvestZone zone, DateTimeOffset until, CancellationToken cancellationToken)
    {
        Volatile.Write(ref _waitingUntil, until.UtcTicks);

        try
        {
            await context.WaitUntilAsync(state => HasWanted(zone, state), until - context.Time.GetUtcNow(), cancellationToken).ConfigureAwait(false);
        }
        finally
        {
            Volatile.Write(ref _waitingUntil, NotWaiting);
        }
    }

    private void Publish(CharacterState state, GameText doing, int? target = null, long? next = null)
    {
        _reporter.Publish(_current, state, doing, target, next);
    }
}
