using D3B.Bot.Characters;
using D3B.Bot.Fighting;
using D3B.Bot.Fights;
using D3B.Bot.Inventory;
using D3B.Bot.Runtime;
using D3B.Data;
using D3B.Engine.Fights;
using D3B.Engine.Maps;
using D3B.Engine.Tactics;

namespace D3B.Bot.Harvesting;

/// <summary>The groups of monsters a harvest attacks on the maps it stands on anyway, those its settings name (D604).</summary>
/// <remarks>
/// <para>
/// The owner's ask: a harvest that captures the archmonsters it happens to pass, its path unchanged. A group is attacked when it
/// holds one of <see cref="HarvestSettings.AttackMonsters"/>, within the sizes asked, as a route's fight lets it through
/// (<see cref="MapFight.Allows"/>), and, unless the profile says otherwise, when the AI expects the character to beat it
/// (<see cref="GroupJudge.Beats"/>, D249). The nearest is attacked first, a group holding an archmonster before it when the harvest
/// captures souls (D622); one the server answers no fight for, or the AI turns
/// away, is left for the rest of the visit, and a map an attack was lost on is attacked on no more.
/// </para>
/// <para>
/// Nothing here chooses a map: the harvest asks of the map it stands on, and of each map its journeys cross, which then stop
/// there as they do for a resource (D439). The tour is neither drawn again nor ordered otherwise.
/// </para>
/// </remarks>
internal sealed class HarvestAttacks
{
    private readonly HarvestSettings _settings;
    private readonly GameTables _tables;
    private readonly Lazy<FightTactics> _tactics;
    private readonly HashSet<long> _left = [];
    private readonly Dictionary<long, bool> _judged = [];
    private readonly HashSet<long> _lostOn = [];
    private long? _visit;

    /// <summary>Gets whether the harvest attacks any group: a list of monsters given, the AI playing the fights.</summary>
    public bool IsOn => _settings.AiFights && _settings.AttackMonsters.Count > 0;

    /// <summary>Gets whether the step that ended sent an attack: the fight that cut it is the harvest's own.</summary>
    public bool Attacking { get; private set; }

    /// <summary>Initializes a new instance of the <see cref="HarvestAttacks"/> class.</summary>
    /// <param name="settings">The harvest's settings.</param>
    /// <param name="tables">The installed build's tables: the monsters, their spells, the character's.</param>
    public HarvestAttacks(HarvestSettings settings, GameTables tables)
    {
        _settings = settings;
        _tables = tables;

        // Built at the first group judged only: a harvest that attacks nothing never pays for it.
        _tactics = new Lazy<FightTactics>(() => new FightTactics(tables), LazyThreadSafetyMode.ExecutionAndPublication);
    }

    /// <summary>Tells whether the settings let the harvest attack a group.</summary>
    /// <param name="settings">The harvest's settings.</param>
    /// <param name="group">The group.</param>
    /// <returns>Whether they do: none when no monster is named, unlike a route's fight, for which none is every group.</returns>
    public static bool Allows(HarvestSettings settings, MapMonsterGroup group)
    {
        ArgumentNullException.ThrowIfNull(settings);
        ArgumentNullException.ThrowIfNull(group);

        return settings.AttackMonsters.Count > 0 && MapFight.Allows(group, settings.AttackMonsters, settings.AttackLeastMonsters, settings.AttackMostMonsters);
    }

    /// <summary>Begins a step: no attack sent yet.</summary>
    public void Begin()
    {
        Attacking = false;
    }

    /// <summary>Tells whether the step that ended sent an attack, then forgets it.</summary>
    /// <returns>Whether it did.</returns>
    public bool TakeAttacking()
    {
        var attacking = Attacking;

        Attacking = false;

        return attacking;
    }

    /// <summary>Counts an attack lost on a map: its groups are attacked on no more, whatever they hold.</summary>
    /// <param name="mapId">The map the fight began from.</param>
    public void Lost(long mapId)
    {
        _lostOn.Add(mapId);
    }

    /// <summary>Forgets the groups left for the visit; the maps attacks were lost on stay.</summary>
    public void Restart()
    {
        _left.Clear();
        _judged.Clear();
        _visit = null;
        Attacking = false;
    }

    /// <summary>Gets the group of a map the harvest attacks: one holding an archmonster first when it captures souls, then the nearest.</summary>
    /// <param name="context">The bot's context.</param>
    /// <param name="state">The state on the map, the step's or a journey's.</param>
    /// <returns>The group, or null when none is to be attacked there.</returns>
    public MapMonsterGroup? GroupTo(BotContext context, CharacterState state)
    {
        if (!IsOn || state.IsInHavenBag || state.MapId is not { } mapId || state.Cell is not { } here || _lostOn.Contains(mapId))
            return null;

        // A group's identifier is its map's: what was left was left on the map the character stands on.
        if (_visit != mapId)
        {
            _left.Clear();
            _judged.Clear();
            _visit = mapId;
        }

        // As the hunt's (D622): a harvest capturing souls attacks a group holding an archmonster before the others of the map.
        return state.MonsterGroups.Values
            .Where(group => !_left.Contains(group.ActorId) && Allows(_settings, group))
            .OrderBy(group => _settings.CaptureSouls && SoulCapture.HoldsArchmonster(group, _tables.Monsters) ? 0 : 1)
            .ThenBy(group => MapGeometry.Distance(here, group.Cell!.Value))
            .ThenBy(group => group.ActorId)
            .FirstOrDefault(group => Winnable(context, state, mapId, group));
    }

    /// <summary>Attacks a group of the map: the soul stone worn first when the profile captures, then the walk onto its cell and the attack.</summary>
    /// <param name="context">The bot's context.</param>
    /// <param name="group">The group.</param>
    /// <param name="cancellationToken">The step's token: the fight that begins cuts it.</param>
    /// <returns>A task that completes once the attack was sent and the server answered nothing, the group then left for the visit.</returns>
    public async Task AttackAsync(BotContext context, MapMonsterGroup group, CancellationToken cancellationToken)
    {
        if (_settings.CaptureSouls)
            await WearStoneAsync(context, group, cancellationToken).ConfigureAwait(false);

        BotLog.GroupAttackedOnTheWay(context.Log, context.State.Key.CharacterId, context.State.MapId ?? 0, group.ActorId, group.Monsters.Length);
        Attacking = true;

        // A fight that begins on the walk onto the group is the attack's; with none, an aggression before the next step's begin
        // (on the way to the bank, say) is no attack of the harvest's, and is answered as an aggression (D582).
        if (!await MapFight.AttackAsync(context, group, cancellationToken).ConfigureAwait(false))
        {
            Attacking = false;
            _left.Add(group.ActorId);
        }
    }

    private bool Winnable(BotContext context, CharacterState state, long mapId, MapMonsterGroup group)
    {
        if (!_settings.AttackOnlyWinnable)
            return true;

        if (_judged.TryGetValue(group.ActorId, out var known))
            return known;

        // Judged once a visit: the odds are an imagined fight, and the journeys ask at every map they cross.
        var beats = context.Maps.TryGet(mapId, out var map)
            ? GroupJudge.Beats(group, state, FightMap.Of(map), _tables, _tactics.Value)
            : group.Monsters.All(monster => monster.Level <= (state.Level ?? 0));

        _judged[group.ActorId] = beats;

        if (!beats)
            BotLog.GroupTurnedAway(context.Log, state.Key.CharacterId, mapId, group.ActorId);

        return beats;
    }

    // As the hunt's (D565): the smallest stone carried that captures the group's highest level, in the fight consumable slot.
    private async Task WearStoneAsync(BotContext context, MapMonsterGroup group, CancellationToken cancellationToken)
    {
        if (SoulCapture.LevelToCapture(group, _tables.Monsters) is not { } level)
            return;

        var self = context.State.Key.CharacterId;

        if (SoulCapture.StoneFor(context.State.Inventory.Values, level) is not { } stone)
        {
            FightLog.NoStoneToWear(context.Log, self, level);

            return;
        }

        if (stone.Position is InventoryItem.FightConsumable)
            return;

        var outcome = await context.WearObjectAsync(stone.Uid, InventoryItem.FightConsumable, cancellationToken).ConfigureAwait(false);

        if (outcome is ObjectWearOutcome.Worn)
            FightLog.WoreForCapture(context.Log, self, stone.ItemId);
        else
            FightLog.NotWornForCapture(context.Log, self, stone.ItemId, outcome);
    }
}
