using System.Collections.Immutable;
using D3B.Bot.Activities;
using D3B.Bot.Banks;
using D3B.Bot.Characters;
using D3B.Bot.Fights;
using D3B.Bot.Inventory;
using D3B.Bot.Journal;
using D3B.Bot.Localization;
using D3B.Bot.Movement;
using D3B.Bot.Runtime;
using D3B.Data;
using D3B.Data.World;
using D3B.Protocol.Game;

namespace D3B.Bot.Fighting;

/// <summary>Fighting: the groups of monsters the settings allow found map after map through a zone and attacked, the AI playing each fight (D236, D244).</summary>
/// <remarks>
/// <para>
/// Each step is chosen from the state (D87). Healed first under its share of life, on a map of the zone the character walks
/// onto the cell of the nearest group the settings allow, and attacks it, as the client does,
/// measured (9g): the attack from the group's own cell, which a group leaves by walking 1 to 4 cells, so that the walk is
/// made again; a group the server answers nothing for is left for the rest of the visit. A map with no such group is gone
/// through, and the step travels to the nearest map of the zone still to go through, isolated maps last when the settings
/// take them (D149, D245), stopping on the first map of the zone on its way that holds such a group; once every map was, the
/// tour starts again, the groups having come back. When the activity chooses the place it hunts in several sub-areas in turn
/// (<see cref="PlaceRotation"/>, D391), each keeping its own tour, and goes on to the one left longest ago.
/// </para>
/// <para>
/// A fight is the activity's own: the AI plays it (<see cref="BotActivity.FightsItsFights"/>), then the run answers it. A
/// fight lost resumes once the character regained the share of life it heals under, pauses or stops, as the settings say;
/// three in a row stop it (D198). Full at its share of pods, the character banks its loot, or all it does not wear.
/// </para>
/// <para>
/// Fighting for items (D605 to D607), each step begins by counting the goals in the bags and in the bank as last read, the
/// bank visited first when no run read it yet and the bags alone miss a goal. The activity is done once each goal is met; a
/// goal met is said and the place drawn again for those left (<see cref="DropPlanner"/>); a goal no monster the character
/// may fight drops is set aside and said, and the activity fails once only such goals are left.
/// </para>
/// </remarks>
public sealed class FightActivity : BotActivity
{
    private const int MinorElixirAlteration = 50;
    private const int MinorUchronicElixir = 20_962;
    private const int MostFailedElixirs = 3;
    private const int MostLostInARow = 3;
    private const int MostFailedJourneys = 3;
    private const int MostWalksToAGroup = 3;

    // Tenths of a second a life point takes, when the server did not say: as measured in every capture (D153).
    private const int RegainPoll = 5;

    private static readonly TimeSpan _busyDelay = TimeSpan.FromSeconds(10);
    private static readonly TimeSpan _regainStep = TimeSpan.FromSeconds(10);

    // Measured (9g): groups come back to a map within minutes; a zone of one map waits for one rather than loop.
    private static readonly TimeSpan _respawnDelay = TimeSpan.FromSeconds(30);

    private readonly FightSettings _settings;
    private readonly WorldAtlas _atlas;
    private readonly WorldGraph _graph;
    private readonly GameTables _tables;
    private readonly Random _random;
    private readonly BankingPreferences _banking;
    private readonly IPlaceZones? _zones;
    private readonly BankLedger _ledger;
    private readonly BusyWait _busy = new();
    private readonly RecoveryLadder _bankings = new();
    private readonly HashSet<long> _skipped = [];
    private readonly HashSet<int> _unusable = [];
    private readonly Dictionary<int, long> _loot = [];
    private readonly HashSet<int> _met = [];
    private readonly HashSet<int> _said = [];
    private Dictionary<int, long> _held = [];
    private Dictionary<int, int> _lacking = [];
    private HashSet<int>? _setAside;
    private int? _setAsideAt;
    private bool _bankRead;
    private List<FightRotationZone> _grounds = [];
    private FightRotationZone? _current;
    private long? _skippedOn;
    private ActivityReport? _report;
    private ActivityStatistics? _statistics;
    private GameText? _full;
    private bool _waitedForElixir;
    private int _failedElixirs;
    private bool _healing;
    private bool _regaining;
    private int _failedJourneys;
    private int _won;
    private int _lost;
    private int _lostInARow;
    private int _banks;

    private int FullAt => _banking.FullAtOf(_settings.OwnBanking, _settings.FullAt);

    /// <inheritdoc/>
    public override bool RestartsAfterFailure => _settings.RestartAfterFailure;

    /// <inheritdoc/>
    public override string Name => "Fighting";

    /// <inheritdoc/>
    public override ActivityReport? Report => Volatile.Read(ref _report);

    /// <inheritdoc/>
    public override ActivityStatistics? Statistics => Volatile.Read(ref _statistics);

    /// <inheritdoc/>
    /// <remarks>No pods going on full (D578), so that neither the studio nor a master's group banks on them.</remarks>
    public override ImmutableArray<ActivityWatch> Watches =>
    [
        .. _settings.GoOnFull ? [] : new[] { new ActivityWatch(WatchedGauge.Pods, FullAt, WatchAction.Bank) },
        .. _settings.Heal ? new[] { new ActivityWatch(WatchedGauge.Life, _settings.HealBelow, WatchAction.Heal) } : [],
    ];

    /// <inheritdoc/>
    public override int TeleportChanges => _settings.ZaapSaving;

    /// <inheritdoc/>
    public override bool UsesTeleports => _settings.UseZaaps;

    /// <inheritdoc/>
    public override bool BanksByTeleport => _banking.UseZaapsOf(_settings.OwnBanking, _settings.UseZaaps);

    /// <inheritdoc/>
    public override bool FightsItsFights => true;

    /// <inheritdoc/>
    public override bool DepositsAll => _settings.Deposit is FightDeposit.AllButWorn;

    /// <inheritdoc/>
    public override ChallengeReward ChallengeReward => _settings.ChallengeReward;

    /// <inheritdoc/>
    public override ChallengePlay Challenges => _settings.Challenges;

    /// <inheritdoc/>
    public override IReadOnlyList<int> MountRaces => !_settings.CaptureMounts ? [] :
        [.. new[] { (_settings.CaptureDragodindes, MountCapture.Dragodindes), (_settings.CaptureMuldos, MountCapture.Muldos), (_settings.CaptureVolkornes, MountCapture.Volkornes) }.Where(pair => pair.Item1).Select(pair => pair.Item2)];

    /// <inheritdoc/>
    public override bool CapturesSouls => _settings.CaptureSouls;

    /// <inheritdoc/>
    public override bool FightsAsMule => _settings.Mule;

    /// <summary>Initializes a new instance of the <see cref="FightActivity"/> class.</summary>
    /// <param name="settings">Which groups to attack, where, the upkeep and the bank.</param>
    /// <param name="world">The installed build's world: the zone's maps.</param>
    /// <param name="tables">The installed build's tables: the monsters and spells.</param>
    /// <param name="random">The draw of the sub-areas the activity hunts in turn when it chooses the place (D391); the shared one when none is given.</param>
    /// <param name="banking">The general banking settings (D405); the defaults when none is given.</param>
    /// <param name="zones">The project's zones (D415), for a profile whose place is one; with none, such a profile fails saying its zone is not there.</param>
    /// <param name="ledger">What each account's bank held when last read, which a fight for items counts its goals in (D605); with none, the run's own reads alone.</param>
    public FightActivity(FightSettings settings, GameWorld world, GameTables tables, Random? random = null, BankingPreferences? banking = null, IPlaceZones? zones = null, BankLedger? ledger = null)
    {
        ArgumentNullException.ThrowIfNull(settings);
        ArgumentNullException.ThrowIfNull(world);
        ArgumentNullException.ThrowIfNull(tables);

        _settings = settings;
        _atlas = world.Atlas;
        _graph = world.Graph;
        _tables = tables;
        _random = random ?? Random.Shared;
        _banking = banking ?? new BankingPreferences();
        _zones = zones;
        _ledger = ledger ?? new BankLedger();
        _report = new ActivityReport { Doing = GameText.Of(FightTexts.Text("DoingStart")) };
    }

    private static bool? ElixirActive(CharacterState state)
    {
        if (state.Alterations.TryGetValue(MinorElixirAlteration, out var remaining))
            return remaining > 0;

        return state.HasAlterationSnapshot ? false : null;
    }

    private static ActivityException Failure(string message, string key)
    {
        return new ActivityException(message, GameText.Of(FightTexts.Text(key)));
    }

    // What the profile or the character's level makes impossible, which no restart would change (D519).
    private static ActivityException Impossible(string message, string key)
    {
        return new ActivityException(message, GameText.Of(FightTexts.Text(key))) { IsFinal = true };
    }

    private static bool Subscribed(BotContext context)
    {
        return context.State.SubscriptionEnd is { } end && end > context.Time.GetUtcNow();
    }

    /// <inheritdoc/>
    public override async Task<bool> StepAsync(BotContext context, CancellationToken cancellationToken)
    {
        ArgumentNullException.ThrowIfNull(context);

        SeeFull(context.State);

        if (await _busy.WaitAsync(context, Failure, cancellationToken).ConfigureAwait(false) || context.State is not { MapId: { } mapId })
            return true;

        if (_settings.FarmAnomalyFragments && !_waitedForElixir && ElixirActive(context.State) is null)
        {
            _waitedForElixir = true;
            await context.WaitUntilAsync(state => ElixirActive(state).HasValue, context.Delays.Answer, cancellationToken).ConfigureAwait(false);
        }

        await RenewElixirAsync(context, cancellationToken).ConfigureAwait(false);

        if (await HealAsync(context, cancellationToken).ConfigureAwait(false))
            return true;

        if (_settings.Mode is FightMode.Items)
        {
            if (await ReadBankAsync(context, cancellationToken).ConfigureAwait(false))
                return true;

            if (!Pursue(context))
                return false;
        }

        var current = CurrentOf(context);

        if (current.Ground.Maps.ContainsKey(mapId))
        {
            if (GroupTo(context) is { } group)
            {
                await AttackAsync(context, group, cancellationToken).ConfigureAwait(false);

                return true;
            }

            current.Visited.Add(mapId);
        }

        await GoOnAsync(context, current, cancellationToken).ConfigureAwait(false);

        return true;
    }

    /// <inheritdoc/>
    /// <remarks>Never going on full (D578): a character over its pods still gets the fights' drops, the owner says.</remarks>
    public override bool IsFull(CharacterState state)
    {
        ArgumentNullException.ThrowIfNull(state);

        return !_settings.GoOnFull && state.MaxWeight > 0 && state.Weight * 100L >= (long)FullAt * state.MaxWeight;
    }

    /// <inheritdoc/>
    public override bool Deposits(InventoryItem stack)
    {
        ArgumentNullException.ThrowIfNull(stack);

        return (_settings.Deposit is FightDeposit.AllButWorn || _loot.ContainsKey(stack.ItemId)) && _tables.Items.IsDeposited(stack.ItemId) && !Keeps(stack);
    }

    /// <inheritdoc/>
    /// <remarks>The equipment it does not wear, when the profile keeps it (D592): neither the bank nor the guild's chest gets it.</remarks>
    public override bool Keeps(InventoryItem stack)
    {
        ArgumentNullException.ThrowIfNull(stack);

        return _settings.KeepEquipment && _tables.Items.IsEquipment(stack.ItemId);
    }

    /// <inheritdoc/>
    public override async Task<bool> UnloadAsync(BotContext context, CancellationToken cancellationToken)
    {
        ArgumentNullException.ThrowIfNull(context);

        Publish(GameText.Of(FightTexts.Text("DoingBank")));

        // Any banking that fails is tried again up the ladder, a journey of its own each time, as the harvest's (D518).
        var useZaaps = _banking.UseZaapsOf(_settings.OwnBanking, _settings.UseZaaps);
        var outcome = await _bankings.TryAsync(context, "the bank", token => context.BankAsync(Deposits, 0, useZaaps, ReadOf(context), token), banked => banked is BankOutcome.Done, cancellationToken).ConfigureAwait(false);

        if (outcome is not BankOutcome.Done)
            return false;

        _banks++;
        Tally();

        // What the settings leave in the inventory may weigh more than the share the character banks at (D129), the equipment the
        // profile keeps among it (D592).
        if (IsFull(context.State))
        {
            var state = context.State;
            var key = FullOfKept(state) ? "FailStillFullEquipment" : "FailStillFull";

            throw new ActivityException(
                $"The character is still full once banked, {state.Weight} of {state.MaxWeight} pods.",
                GameText.Of(FightTexts.Text(key), GameTextValue.Number(state.Weight), GameTextValue.Number(state.MaxWeight), GameTextValue.Number(FullAt)))
            {
                IsFinal = true,
            };
        }

        Publish(GameText.Of(FightTexts.Text("DoingReturn")));

        return true;
    }

    /// <inheritdoc/>
    /// <remarks>Fighting for items, what the bank holds counts towards the goals (D605), a master's group's banking as its own.</remarks>
    public override void OnBankRead(BotContext context, OpenStorage bank)
    {
        ArgumentNullException.ThrowIfNull(context);
        ArgumentNullException.ThrowIfNull(bank);

        if (_settings.Mode is FightMode.Items)
            _ledger.Seen(context.State.Key.AccountId, bank, context.Time.GetUtcNow());
    }

    /// <inheritdoc/>
    public override InterruptionResponse OnInterrupted(Interruption reason)
    {
        _busy.Reset();

        if (reason is Interruption.Fight)
            Publish(GameText.Of(FightTexts.Text("DoingFight")));

        // Its fights are its own, answered once over; the player's hand and a new connection resume it as harvesting does.
        return InterruptionResponse.Resume;
    }

    /// <inheritdoc/>
    public override InterruptionResponse OnFightOver(FightEnd? ending, InterruptionResponse response)
    {
        if (ending is { } end)
        {
            foreach (var (item, quantity) in end.Items)
                _loot[item] = _loot.GetValueOrDefault(item) + quantity;
        }

        if (ending is not { Outcome: FightOutcome.Lost })
        {
            if (ending is not null)
                _won++;

            _lostInARow = 0;
            Tally();

            return response;
        }

        _lost++;
        _lostInARow++;
        _regaining = true;

        Tally();

        if (_lostInARow >= MostLostInARow)
            return InterruptionResponse.Stop;

        return _settings.AfterLostFight switch
        {
            FightAfterLoss.Pause => InterruptionResponse.Pause,
            FightAfterLoss.Stop => InterruptionResponse.Stop,
            _ => InterruptionResponse.Resume,
        };
    }

    /// <inheritdoc/>
    /// <remarks>The rotation is drawn again; what the activity counted and the loot it banks stay, and the fights lost in a row (D198, D519).</remarks>
    public override void Restart()
    {
        _busy.Reset();
        _bankings.Reset();
        _skipped.Clear();
        _unusable.Clear();
        _grounds = [];
        _current = null;
        _skippedOn = null;
        _failedJourneys = 0;
        _healing = false;
    }

    /// <inheritdoc/>
    public override async Task RecoverAsync(BotContext context, Interruption reason, CancellationToken cancellationToken)
    {
        ArgumentNullException.ThrowIfNull(context);

        await Recovery.SettleAsync(context, cancellationToken).ConfigureAwait(false);

        if (_regaining)
            await RegainAsync(context, cancellationToken).ConfigureAwait(false);

        _regaining = false;
    }

    private async Task RenewElixirAsync(BotContext context, CancellationToken cancellationToken)
    {
        // Missing, at zero, or not yet granted after a use that failed: each failure counts, so that a use the server never
        // honours stops costing a request before every fight.
        if (!_settings.FarmAnomalyFragments || _failedElixirs >= MostFailedElixirs || ElixirActive(context.State) is not false)
            return;

        var elixir = context.State.Inventory.Values.FirstOrDefault(stack => stack.ItemId == MinorUchronicElixir && !stack.IsWorn && stack.Quantity > 0);
        if (elixir is null)
            return;

        // The server answers the use with the stack's quantity and grants the alteration beside it: until the grant is in the
        // state, the effect still reads missing and a second elixir would be drunk for nothing.
        var granted = await context.UseObjectAsync(elixir.Uid, cancellationToken).ConfigureAwait(false) is ObjectUseOutcome.Used
            && await context.WaitUntilAsync(state => ElixirActive(state) is true, context.Delays.Answer, cancellationToken).ConfigureAwait(false);

        _failedElixirs = granted ? 0 : _failedElixirs + 1;
    }

    private FightRotationZone CurrentOf(BotContext context)
    {
        if (_current is { } current)
            return current;

        Draw(context);

        if (_current is not { } first)
            throw _settings.Place is FightPlace.Zone ? Impossible("The zone holds no map to hunt on.", "FailNoZone") : Impossible("No sub-area holds monsters to fight at the character's level.", "FailNowhere");

        Say(first);

        return first;
    }

    // Draws the sub-areas the activity hunts in turn, the ones it already went through keeping their maps (D391).
    private void Draw(BotContext context)
    {
        var state = context.State;
        var level = state.Level ?? 1;
        var subscribed = Subscribed(context);
        var drawn = new List<FightRotationZone>();

        if (_settings.Place is FightPlace.Automatic)
        {
            var ranking = _settings.Mode is FightMode.Items
                ? DropPlanner.Rank(_settings, _atlas, _graph, _tables.Monsters, _tables.Drops, WorldTravel.FactsOf(state, context.Time.GetUtcNow()), subscribed, _lacking)
                : HuntingGround.Rank(_settings, _atlas, _graph, _tables.Monsters, level, subscribed);
            var ids = ranking.Count is 0
                ? []
                : PlaceRotation.Draw(ranking, [ranking[0].SubAreaId], _settings.Rotation, SubAreaReach.Of(context, _atlas), _random);

            // None reachable: the richest, which the journey will say it cannot reach.
            foreach (var subArea in ids.Count is 0 && ranking.Count > 0 ? [ranking[0].SubAreaId] : ids)
            {
                var member = _grounds.Find(ground => ground.SubAreaId == subArea) ?? new FightRotationZone(subArea, HuntingGround.In(_settings, _atlas, _graph, [subArea]));

                if (member.Ground.Maps.Count is 0)
                    continue;

                member.Done = false;
                drawn.Add(member);
            }
        }
        else
        {
            IReadOnlySet<long>? within = null;

            if (_settings.Place is FightPlace.Zone && (_zones is null || !_zones.TryResolve(_settings.Zone, out within)))
                throw Impossible("The zone this profile names is not in the project.", "FailZoneGone");

            var ground = HuntingGround.Of(_settings, _atlas, _graph, _tables.Monsters, level, subscribed, within);

            if (ground.Maps.Count > 0)
                drawn.Add(_grounds.Find(member => member.SubAreaId is null) ?? new FightRotationZone(null, ground));
        }

        // Nothing drawn: the grounds the activity has stay, as a level gained moves nothing for want of a sub-area (D166).
        if (drawn.Count is 0)
            return;

        _grounds = drawn;

        if (_current is null || !drawn.Contains(_current))
            _current = drawn[0];
    }

    // The bank read once before the goals are counted, when the bags alone miss one and no run read the account's yet (D605).
    private async Task<bool> ReadBankAsync(BotContext context, CancellationToken cancellationToken)
    {
        var state = context.State;

        if (_bankRead || _ledger.TryGet(state.Key.AccountId, out _) || FightGoals.Lacking(_settings.Goals, state, null).Values.All(lacking => lacking is 0))
            return false;

        _bankRead = true;
        Publish(GameText.Of(FightTexts.Text("DoingReadBank")));

        var useZaaps = _banking.UseZaapsOf(_settings.OwnBanking, _settings.UseZaaps);
        var outcome = await _bankings.TryAsync(context, "the bank", token => context.BankAsync(Deposits, 0, useZaaps, ReadOf(context), token), banked => banked is BankOutcome.Done, cancellationToken).ConfigureAwait(false);

        if (outcome is BankOutcome.Done)
            _banks++;

        return true;
    }

    private Action<OpenStorage>? ReadOf(BotContext context)
    {
        return _settings.Mode is FightMode.Items ? bank => OnBankRead(context, bank) : null;
    }

    // Counts the goals as each step begins: false once each is met, which ends the activity (D605). A goal met is said and the
    // place drawn again for those left (D606); one no monster the character may fight drops is set aside and said, and the
    // activity fails once only such goals are left (D607).
    private bool Pursue(BotContext context)
    {
        var state = context.State;
        var bank = _ledger.TryGet(state.Key.AccountId, out var known) ? known : null;
        var lacking = FightGoals.Lacking(_settings.Goals, state, bank);
        var changed = false;

        _held = _settings.Goals.Select(goal => goal.ItemId).Distinct().ToDictionary(item => item, item => FightGoals.Held(item, state, bank));

        foreach (var goal in _settings.Goals)
        {
            if (lacking[goal.ItemId] > 0)
            {
                changed |= _met.Remove(goal.ItemId);

                continue;
            }

            if (_met.Add(goal.ItemId))
            {
                changed = true;
                Note(context, GameText.Of(FightTexts.Text("NoteGoalMet"), GameTextValue.Number(goal.Amount), GameTextValue.Item(goal.ItemId)));
            }
        }

        Tally();

        if (lacking.Values.All(count => count is 0))
        {
            Publish(GameText.Of(FightTexts.Text("DoingGoalsMet")));

            return false;
        }

        // Judged again at each level gained, which may bring a goal's monsters within reach.
        if (_setAside is null || _setAsideAt != state.Level)
        {
            _setAside = SetAside(context, lacking);
            _setAsideAt = state.Level;
        }

        foreach (var item in _setAside)
            lacking[item] = 0;

        if (lacking.Values.All(count => count is 0))
            throw Impossible("No monster the character may fight drops what the goals still lack.", "FailGoalsUndroppable");

        _lacking = lacking;

        if (changed && _current is { } before)
        {
            Draw(context);

            if (_current is { } after && after != before)
                Say(after);
        }

        return true;
    }

    // Every goal is judged, a met one too, since it may lack again; each unmet one is said once a run.
    private HashSet<int> SetAside(BotContext context, Dictionary<int, int> lacking)
    {
        var facts = WorldTravel.FactsOf(context.State, context.Time.GetUtcNow());
        var aside = DropPlanner.Unplanned(_settings, _atlas, _graph, _tables.Monsters, _tables.Drops, facts, Subscribed(context), [.. lacking.Keys]).ToHashSet();

        foreach (var (item, count) in lacking)
        {
            if (count is 0 || !_said.Add(item))
                continue;

            if (aside.Contains(item))
                Note(context, GameText.Of(FightTexts.Text("NoteGoalSetAside"), GameTextValue.Item(item)));
            else if (DropPlanner.ReachOf(_tables.Drops, _atlas, _tables.Monsters, item) is DropReach.Conditional)
                Note(context, GameText.Of(FightTexts.Text("NoteGoalConditional"), GameTextValue.Item(item)));
            else
                _said.Remove(item);
        }

        return aside;
    }

    private void Note(BotContext context, GameText note)
    {
        context.Actor.Journal.Add(new ActivityNoteEntry(context.Time.GetUtcNow(), Name, note));
    }

    private void Say(FightRotationZone zone)
    {
        if (zone.Ground.SubAreas is [var subArea])
            Publish(GameText.Of(FightTexts.Text("DoingPlace"), GameTextValue.SubArea(subArea)));
    }

    private MapMonsterGroup? GroupTo(BotContext context)
    {
        var state = context.State;

        if (state.Cell is not { } here || state.MapId is not { } mapId)
            return null;

        // A group's identifier is its map's: the groups left are those of the map the character stands on.
        if (_skippedOn != mapId)
        {
            _skipped.Clear();
            _skippedOn = mapId;
        }

        // The nearest first: the shortest walk, before the group walks on.
        foreach (var group in state.MonsterGroups.Values.OrderBy(group => group.Cell is { } cell ? Engine.Maps.MapGeometry.Distance(here, cell) : int.MaxValue))
        {
            if (!_skipped.Contains(group.ActorId) && GroupJudge.Allows(_settings, group, _tables.Monsters))
                return group;
        }

        return null;
    }

    private async Task AttackAsync(BotContext context, MapMonsterGroup group, CancellationToken cancellationToken)
    {
        Publish(GameText.Of(FightTexts.Text("DoingAttack"), GameTextValue.Number(group.Monsters.Length)));

        // A master's group with it before the walk to the group of monsters, which leaves its cell meanwhile (D447).
        await context.GatherAsync(cancellationToken).ConfigureAwait(false);

        await WearForCaptureAsync(context, group, cancellationToken).ConfigureAwait(false);

        for (var walk = 0; walk < MostWalksToAGroup; walk++)
        {
            // Measured (9g): a group walks 1 to 4 cells at a time; the server answered nothing to an attack from 3 cells away.
            if (!context.State.MonsterGroups.TryGetValue(group.ActorId, out var now) || now.Cell is not { } cell)
                return;

            if (context.State.Cell != cell && await context.WalkAsync(cell, cancellationToken).ConfigureAwait(false) is not WalkOutcome.Arrived)
                break;

            if (!context.State.MonsterGroups.TryGetValue(group.ActorId, out now) || now.Cell != context.State.Cell)
                continue;

            await RenewElixirAsync(context, cancellationToken).ConfigureAwait(false);

            var fought = context.Expect((side, _, state) => state.Fight is not null);

            await context.SendAsync(new AttackMonsterRequest { MonsterGroupId = group.ActorId }, cancellationToken).ConfigureAwait(false);

            // A fight beginning interrupts this step; a refusal is no answer at all, measured.
            if (await fought.WaitAsync(context.Delays.Answer, cancellationToken).ConfigureAwait(false) is not null)
                return;

            break;
        }

        _skipped.Add(group.ActorId);
    }

    // The owner's ask (D565): before a group holding a wild mount or an archmonster, the main wears the best net or the
    // smallest stone that suffices of all it carries, both in the one fight consumable slot, a mount's net first, a stone
    // when no net fits. A follower runs its follow activity, never this attack, and keeps its own.
    private async Task WearForCaptureAsync(BotContext context, MapMonsterGroup group, CancellationToken cancellationToken)
    {
        var state = context.State;
        var self = state.Key.CharacterId;
        InventoryItem? gear = null;

        if (MountRaces is { Count: > 0 } captured && MountCapture.RacesIn(group, _tables.Monsters, captured) is { Count: > 0 } races)
        {
            var breeder = state.Jobs.TryGetValue(MountCapture.Breeder, out var job) ? job.Level : 0;

            gear = MountCapture.NetFor(state.Inventory.Values, breeder, races);

            if (gear is null)
                FightLog.NoNetToWear(context.Log, self, breeder);
        }

        if (gear is null && _settings.CaptureSouls && SoulCapture.LevelToCapture(group, _tables.Monsters) is { } level)
        {
            gear = SoulCapture.StoneFor(state.Inventory.Values, level);

            if (gear is null)
                FightLog.NoStoneToWear(context.Log, self, level);
        }

        if (gear is null || gear.Position is InventoryItem.FightConsumable)
            return;

        var outcome = await context.WearObjectAsync(gear.Uid, InventoryItem.FightConsumable, cancellationToken).ConfigureAwait(false);

        if (outcome is ObjectWearOutcome.Worn)
            FightLog.WoreForCapture(context.Log, self, gear.ItemId);
        else
            FightLog.NotWornForCapture(context.Log, self, gear.ItemId, outcome);
    }

    private async Task GoOnAsync(BotContext context, FightRotationZone current, CancellationToken cancellationToken)
    {
        var ground = current.Ground;
        var remaining = ground.Maps.Keys.Where(map => !current.Visited.Contains(map) && !current.Unreachable.Contains(map)).ToHashSet();

        if (remaining.Count is 0)
        {
            await RotateAsync(context, current, cancellationToken).ConfigureAwait(false);

            return;
        }

        var inZone = context.State.MapId is { } here && ground.Maps.ContainsKey(here);

        // Isolated maps last, once the others were gone through (D149).
        var near = remaining.Where(map => !ground.Isolated.Contains(map)).ToHashSet();
        var sought = near.Count > 0 ? near : remaining;

        Publish(GameText.Of(FightTexts.Text(inZone ? "DoingTravel" : "DoingReturn")));

        // Measured (D256, 9g5): a journey crossed maps of the zone holding groups the activity attacks; it stops on the first.
        bool Attackable(CharacterState state)
        {
            return state.MapId is { } map && ground.Maps.ContainsKey(map) && GroupTo(context) is not null;
        }

        switch (await context.TravelAsync(sought, Attackable, cancellationToken).ConfigureAwait(false))
        {
            case TravelOutcome.Arrived:
                _failedJourneys = 0;
                break;
            case TravelOutcome.Busy:
                await context.WaitUntilAsync(state => !state.IsBusy, _busyDelay, cancellationToken).ConfigureAwait(false);
                break;
            default:
                if (++_failedJourneys >= MostFailedJourneys)
                {
                    foreach (var map in sought)
                        current.Unreachable.Add(map);

                    _failedJourneys = 0;

                    if (ground.Maps.Keys.All(current.Unreachable.Contains))
                    {
                        // A ground of the rotation the character cannot reach is left for the others; the activity ends when none is left (D391).
                        if (_grounds.Count < 2 || _settings.Place is not FightPlace.Automatic)
                            throw Failure("No map of the zone can be reached.", "FailUnreachable");

                        _grounds.Remove(current);
                        _current = _grounds[0];
                    }
                }

                break;
        }
    }

    // The ground has no map left to go through: the next tour is made in the ground of the rotation left longest ago, and the groups
    // have come back in the ones left (D391).
    private async Task RotateAsync(BotContext context, FightRotationZone current, CancellationToken cancellationToken)
    {
        var here = context.State.MapId;

        current.Visited.Clear();
        _skipped.Clear();
        current.CompletedAt = context.Time.GetUtcNow();
        current.Done = true;

        // A level gained since moves the place the activity chose at the next round (D166).
        if (_settings.Place is FightPlace.Automatic && _grounds.TrueForAll(ground => ground.Done))
            Draw(context);

        var next = _grounds
            .Select((ground, index) => (ground, index))
            .Where(pair => pair.ground.Ground.Maps.Keys.Any(map => !pair.ground.Unreachable.Contains(map)))
            .OrderBy(pair => pair.ground.CompletedAt ?? DateTimeOffset.MinValue)
            .ThenBy(pair => pair.index)
            .Select(pair => pair.ground)
            .FirstOrDefault() ?? current;

        if (next != _current)
            Say(next);

        _current = next;

        // A zone the character stands on alone: the next tour would start where it is, the groups not back yet.
        if (here is { } mapId && _grounds.TrueForAll(ground => ground.Ground.Maps.Keys.All(map => map == mapId || ground.Unreachable.Contains(map))))
            await context.WaitUntilAsync(state => state.MonsterGroups.Count > 0, _respawnDelay, cancellationToken).ConfigureAwait(false);
    }

    private async Task<bool> HealAsync(BotContext context, CancellationToken cancellationToken)
    {
        var state = context.State;

        if (!_settings.Heal || context.Life is not { } life || state.MaxLife is not { } most || most <= 0)
            return false;

        // Once under the share, the character eats until its life is whole (D148), or regenerates up to the share (9g5).
        if (life >= most || (!_healing && life * 100L >= (long)_settings.HealBelow * most))
        {
            _healing = false;

            return false;
        }

        _healing = true;

        if (Food.StackToEat(state, _settings.Food, _tables.Items, _unusable) is { } food)
        {
            Publish(GameText.Of(FightTexts.Text("DoingEat"), GameTextValue.Item(food.ItemId)));

            // In one request: measured, the server eats only as much of the stack as the life lacks (D156).
            switch (await context.UseObjectsAsync(food.Uid, food.Quantity, cancellationToken).ConfigureAwait(false))
            {
                case ObjectUseOutcome.Used:
                    break;
                case ObjectUseOutcome.Refused:
                    // Measured: the server refuses food at full life, which it knows better than the reckoning.
                    _healing = false;
                    break;
                default:
                    _unusable.Add(food.Uid);
                    break;
            }

            await Task.Delay(context.Delays.Display, context.Time, cancellationToken).ConfigureAwait(false);

            return true;
        }

        // Nothing left to eat: measured, the life regenerates by itself a point each interval the server gave (D153). The
        // owner's choice (9g5): nearly whole, the character waited its whole life back without looking at it again; it waits
        // for the share it heals under alone, as after a lost fight (D198), looking again at least each 10 seconds.
        var share = (((long)_settings.HealBelow * most) + 99) / 100;

        if (life >= share)
        {
            _healing = false;

            return false;
        }

        var point = TimeSpan.FromMilliseconds(100 * (state.LifeRegenInterval ?? RegainPoll));
        var regenerating = TimeSpan.FromTicks(point.Ticks * (share - life));

        Publish(GameText.Of(FightTexts.Text("DoingRegenerate"), GameTextValue.Number((long)Math.Ceiling(regenerating.TotalSeconds))));
        await context.WaitUntilAsync(_ => false, regenerating < _regainStep ? regenerating : _regainStep, cancellationToken).ConfigureAwait(false);

        return true;
    }

    private async Task RegainAsync(BotContext context, CancellationToken cancellationToken)
    {
        // Food the profile carries heals at the next step (D148); else the life regenerates, a point each interval (D153).
        var state = context.State;

        if (_settings.Heal && Food.StackToEat(state, _settings.Food, _tables.Items, _unusable) is not null)
            return;

        for (var life = context.Life; life is { } now && state.MaxLife is { } most && now * 100L < (long)_settings.HealBelow * most; life = context.Life)
        {
            Publish(GameText.Of(FightTexts.Text("DoingRegain"), GameTextValue.Number(now), GameTextValue.Number(most)));

            var interval = TimeSpan.FromMilliseconds(100 * (state.LifeRegenInterval ?? RegainPoll));
            var missing = (((long)_settings.HealBelow * most) + 99) / 100 - now;

            await Task.Delay(TimeSpan.FromTicks(Math.Min(interval.Ticks * Math.Max(1, missing), _regainStep.Ticks)), context.Time, cancellationToken).ConfigureAwait(false);
            state = context.State;
        }
    }

    private void Publish(GameText doing)
    {
        Volatile.Write(ref _report, new ActivityReport { Doing = doing, Counts = CountsOf(), Warnings = WarningsOf() });
    }

    // Whether the character would no longer be full without the equipment its profile keeps (D592), which the player alone takes out.
    private bool FullOfKept(CharacterState state)
    {
        var kept = state.Inventory.Values.Where(stack => !stack.IsWorn && Keeps(stack)).Sum(stack => (_tables.Items.TryGetItem(stack.ItemId, out var item) ? item.Weight : 0) * (long)stack.Quantity);

        return kept > 0 && (state.Weight - kept) * 100L < (long)FullAt * state.MaxWeight;
    }

    // Going on full, the card says the character is full (D578), as each step begins.
    private void SeeFull(CharacterState state)
    {
        _full = _settings.GoOnFull ? FullPods.WarningOf(state) : null;

        if (Report is { } report)
            Volatile.Write(ref _report, report with { Warnings = WarningsOf() });
    }

    private ImmutableArray<GameText> WarningsOf()
    {
        return _full is { } full ? [full] : [];
    }

    private ImmutableArray<ActivityCount> CountsOf()
    {
        return
        [
            .. _settings.Mode is FightMode.Items
                ? _settings.Goals.Select(goal => new ActivityCount(GameText.Of(FightTexts.Text("CountGoal"), GameTextValue.Number(_held.GetValueOrDefault(goal.ItemId)), GameTextValue.Number(goal.Amount), GameTextValue.Item(goal.ItemId)), goal.ItemId))
                : [],
            new ActivityCount(GameText.Counted(FightTexts.Text("CountWonOne"), FightTexts.Text("CountWonMany"), _won)),
            new ActivityCount(GameText.Counted(FightTexts.Text("CountLostOne"), FightTexts.Text("CountLostMany"), _lost)),
            .. _loot.OrderByDescending(pair => pair.Value).Select(pair => new ActivityCount(GameText.Of(FightTexts.Text("CountLoot"), GameTextValue.Number(pair.Value), GameTextValue.Item(pair.Key)), pair.Key)),
        ];
    }

    private void Tally()
    {
        Volatile.Write(ref _statistics, new ActivityStatistics { Items = _loot.ToImmutableDictionary(), Banks = _banks });

        if (Report is { } report)
            Volatile.Write(ref _report, report with { Counts = CountsOf() });
    }
}
