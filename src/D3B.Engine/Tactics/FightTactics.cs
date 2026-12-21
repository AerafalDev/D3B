using System.Collections.Immutable;
using System.Diagnostics;
using D3B.Data;
using D3B.Data.Effects;
using D3B.Data.Maps;
using D3B.Data.Monsters;
using D3B.Data.Spells;
using D3B.Engine.Effects;
using D3B.Engine.Fights;
using D3B.Engine.Maps;

namespace D3B.Engine.Tactics;

/// <summary>The fight's AI: where to stand as the fight starts, and each turn the best sequence of walks and casts, searched on the rules and the effects.</summary>
/// <remarks>
/// <para>
/// Each turn, a beam search (D201): from the fight as it stands, every cast the fighter playing may make, from where it
/// stands or from a cell it walks to first, on the cells where the level's effects reach fighters, each imagined
/// (<see cref="Imagination"/>) and judged once the turn ends on the best cell it then walks to (<see cref="FightJudge"/>);
/// the best <see cref="TurnSearchLimits.Width"/> sequences go on to their next cast, up to <see cref="TurnSearchLimits.Depth"/>
/// casts or the search's time. The plan is the best sequence judged, its last walk among its actions; empty when ending
/// the turn now is best. The bot sends its first action, then searches again from what the server answered.
/// </para>
/// <para>
/// The best sequences found, their end walk among them, are then weighed once more against the enemies' reply (D203): the
/// fighter playing's summons that play strike first, right after it as the server orders them (D270), then each living
/// enemy plays its next turn in the imagined fight, as greedily as the search plays, walking where its spells reach the
/// fighter playing's side through the rules, line of sight and tackle included, and casting what lowers that side's worth
/// most, until nothing does. The plan is the sequence whose fight is best once they replied, the threat's guess left
/// for the search's own ranking. Each fighter's turn in the reply begins and ends with the marks on its cell striking it,
/// the fighter playing's own next turn beginning so too (9f4).
/// </para>
/// <para>Built once per pack and shared, from any thread.</para>
/// </remarks>
public sealed class FightTactics
{
    private const double Better = 0.01;

    // Two plans that leave the same enemies alive and are worth the same within a point of life, such as one blow that kills and
    // two life steals that kill and heal 3: the one with fewer actions wins (D407).
    private const double Tie = 1;
    private const int Finalists = 16;

    // Read in the pack (D269): 18649, which "Maîtrise des invocations" casts through 18647, gives the character's summons
    // effect 2027, their control.
    private const int SummonControl = 2027;
    private const int SummonControlDepth = 3;

    // The breeds whose summons are not a last resort (D408): the Osamodas' beasts, the Roublard's bombs, the Steamer's turrets, and
    // the Forgelance's lances, which strike as they are thrown: replayed on its 221 turns of the 2026-11-19 captures, searching them
    // first plans over a quarter more damage (5,676 against 4,439), a thrown lance out of hand until its next turn (D462, D465).
    private static readonly int[] _summonsFirstBreeds = [2, 13, 15, 20];

    private const int RepliesAnEnemy = 3;
    private const int ReplyCells = 12;
    private const int RootEnds = 3;
    private const int NextTurnCasts = 2;
    private const int NextTurnCells = 12;

    // Summons the judge knows before the search brings them take ids no server and no search gives.
    private const long FirstJudgedSummon = -200_000;

    private readonly SpellCatalog _spells;
    private readonly SpellStateCatalog _states;
    private readonly MonsterCatalog _monsters;
    private readonly EffectActions _actions;

    /// <summary>Gets the pack's spells and the weapons' blows, which the AI casts as spells' levels (D220).</summary>
    public WeaponBlows Blows { get; }

    /// <summary>Gets the rules of a cast.</summary>
    public CastRules Rules { get; }

    /// <summary>Gets how fighters walk.</summary>
    public FightMoves Moves { get; }

    /// <summary>Gets what casts are foreseen to do.</summary>
    public SpellEffects Effects { get; }

    /// <summary>Gets the Rogue's bombs, their explosions and walls.</summary>
    public Bombs Bombs { get; }

    /// <summary>Gets the marks spells set on cells, glyphs and traps.</summary>
    public Glyphs Glyphs { get; }

    /// <summary>Gets what actions do to an imagined fight.</summary>
    public Imagination Imagination { get; }

    /// <summary>Gets the levels each monster casts at its grade, a summon's the search brings among them.</summary>
    public MonsterSpells MonsterSpells { get; }

    /// <summary>Initializes a new instance of the <see cref="FightTactics"/> class.</summary>
    /// <param name="tables">The pack's game tables.</param>
    public FightTactics(GameTables tables)
        : this(new WeaponBlows((tables ?? throw new ArgumentNullException(nameof(tables))).Spells, tables.Weapons, tables.Effects), tables.States, tables.Effects, tables.Monsters)
    {
    }

    /// <summary>Initializes a new instance of the <see cref="FightTactics"/> class, from the pack's catalogs, with no weapon's blow.</summary>
    /// <param name="spells">The spells.</param>
    /// <param name="states">The states.</param>
    /// <param name="effects">The effects.</param>
    /// <param name="monsters">The monsters, for summons.</param>
    public FightTactics(SpellCatalog spells, SpellStateCatalog states, EffectCatalog effects, MonsterCatalog monsters)
        : this(new WeaponBlows(spells), states, effects, monsters)
    {
    }

    /// <summary>Initializes a new instance of the <see cref="FightTactics"/> class, from the pack's catalogs and the weapons' blows.</summary>
    /// <param name="blows">The spells and the weapons' blows.</param>
    /// <param name="states">The states.</param>
    /// <param name="effects">The effects.</param>
    /// <param name="monsters">The monsters, for summons.</param>
    public FightTactics(WeaponBlows blows, SpellStateCatalog states, EffectCatalog effects, MonsterCatalog monsters)
    {
        ArgumentNullException.ThrowIfNull(blows);
        ArgumentNullException.ThrowIfNull(states);
        ArgumentNullException.ThrowIfNull(effects);
        ArgumentNullException.ThrowIfNull(monsters);

        Blows = blows;
        _spells = blows.Spells;
        _states = states;
        _monsters = monsters;
        _actions = new EffectActions(effects);
        Rules = new CastRules(_spells, states);
        Moves = new FightMoves(states);
        Effects = new SpellEffects(blows, Rules, _actions);
        Bombs = new Bombs(_spells, Rules);
        Glyphs = new Glyphs(_spells);
        Imagination = new Imagination(_spells, monsters, _actions, Effects, Bombs, Glyphs, Rules);
        MonsterSpells = new MonsterSpells(_spells, monsters);
    }

    private static long Signature(ImaginedFight fight)
    {
        var hash = new HashCode();

        foreach (var fighter in fight.Fighters)
        {
            hash.Add(fighter.Cell);
            hash.Add(fighter.Life);
            hash.Add(fighter.ActionPoints);
            hash.Add(fighter.MovementPoints);
        }

        // Two portals set on two cells leave the fighters alike: their cells tell the sequences apart (D468), and so do the
        // portals a walk closed (D492).
        foreach (var mark in fight.Marks)
        {
            if (mark.Kind is CellMarkKind.Portal)
                hash.Add(mark.IsUsed ? ~mark.Centre : mark.Centre);
        }

        return hash.ToHashCode();
    }

    private static long PortalsOf(ImaginedFight fight)
    {
        // The cells of the portals of the fighter playing's team, whatever the order they were set in.
        var sum = 0L;
        var team = fight.Actor.Team;

        foreach (var mark in fight.Marks)
        {
            if (mark.Kind is CellMarkKind.Portal && mark.Team == team)
                sum = unchecked(sum + ((mark.Centre + 1L) * -7046029254386353131L));
        }

        return sum;
    }

    private static bool HasPortals(ImaginedFight fight)
    {
        foreach (var mark in fight.Marks)
        {
            if (mark.Kind is CellMarkKind.Portal)
                return true;
        }

        return false;
    }

    /// <summary>Gets the best of a search's ranked sequences, and beside them the best of each set of states the fighter playing holds that they leave out.</summary>
    /// <typeparam name="T">A sequence.</typeparam>
    /// <param name="ranked">The sequences, the best first.</param>
    /// <param name="fighterOf">The fighter playing, as a sequence leaves it.</param>
    /// <param name="most">How many of the best are kept.</param>
    /// <returns>The <paramref name="most"/> best, then the best sequence of each other set of states, in their rank.</returns>
    internal static List<T> WithEachStates<T>(IReadOnlyList<T> ranked, Func<T, Combatant> fighterOf, int most)
    {
        ArgumentNullException.ThrowIfNull(ranked);
        ArgumentNullException.ThrowIfNull(fighterOf);

        // Measured on a Zobal's 36 turns (D255): a mask deals nothing as it is put on, and the spells it opens count only a
        // cast later, so that the best sequences crowded out every one starting with it and the AI put it on last, for the
        // next turn. Kept beside them, the plans were judged 29,149 against 26,260, and a search six times as wide 30,981.
        var kept = ranked.Take(most).ToList();
        var states = kept.Select(item => StatesOf(fighterOf(item))).ToHashSet();

        foreach (var item in ranked.Skip(most))
        {
            if (states.Add(StatesOf(fighterOf(item))))
                kept.Add(item);
        }

        return kept;
    }

    private static long StatesOf(Combatant fighter)
    {
        // Whatever order the states came in: a sum of each state's mix, and how many.
        var sum = 0L;

        foreach (var state in fighter.States)
            sum = unchecked(sum + ((long)state * -7046029254386353131L));

        return unchecked(sum + fighter.States.Length);
    }

    private static List<Node> WithEachPortals(List<Node> kept, List<Node> ranked, int most)
    {
        // A portal set deals nothing, and the cast it opens counts only once its exit is set too, as a Zobal's mask (D255):
        // beside the best sequences, the best of up to `most` other sets of the team's portals, those whose ways already land
        // on an enemy first (D468).
        if (!ranked.Exists(node => HasPortals(node.Fight)))
            return kept;

        var sets = kept.Select(node => PortalsOf(node.Fight)).ToHashSet();
        var added = 0;

        foreach (var node in ranked.OrderByDescending(node => Promise(node.Fight)).ThenByDescending(node => node.Score))
        {
            if (added >= most)
                break;

            if (sets.Add(PortalsOf(node.Fight)))
            {
                kept.Add(node);
                added++;
            }
        }

        return kept;
    }

    private static int Promise(ImaginedFight fight)
    {
        // The enemies a cast of the fighter playing through an open portal would land on.
        var actor = fight.Actor;
        var count = 0;

        foreach (var mark in fight.Marks)
        {
            if (mark.Kind is CellMarkKind.Portal && Portals.Through(fight.Marks, fight.Fighters, actor.Cell, mark.Centre) is { } way && fight.On(way.Target) is { } on && on.Team != actor.Team)
                count++;
        }

        return count;
    }

    private bool SummonsAreLastResort(ImaginedFight fight, FightKnowledge knowledge)
    {
        return knowledge.SpellsOf(fight.Actor.Id).Any(level => IsLastResort(fight.Actor, level));
    }

    private bool IsLastResort(Combatant actor, SpellLevel level)
    {
        // The owner's report (D503): the Forgelance's summons were searched first for its lances, and the Chaferfu every character
        // may summon came with them, planned 8 times in 39 of its turns where its player never cast it. A summon every character
        // has is no breed's kit: it is a last resort whatever the breed.
        return IsSummon(level) && (!(actor.BreedId is { } breed && _summonsFirstBreeds.Contains(breed)) || IsCommon(level));
    }

    private bool IsCommon(SpellLevel level)
    {
        return _spells.TryGetVariantOf(level.SpellId, out var variant) && variant.BreedId is SpellVariant.CommonBreed;
    }

    private bool IsSummon(SpellLevel level)
    {
        foreach (var effect in _spells.EffectsOf(level))
        {
            if (_actions.Of(effect.EffectId).Kind is EffectKind.Summon)
                return true;
        }

        return false;
    }

    private FightKnowledge WithoutSummonControl(ImaginedFight fight, FightKnowledge knowledge)
    {
        // The owner's report (D500): the characters of a group cast "Maîtrise des invocations" turn after turn, each cast free,
        // its AP given back, and worth nothing to the judge, but kept beside the best sequences as a set of states of its own
        // (D255), so that sequences starting with it crowded out the search's. The control of the summons is the player's
        // setting, which the AI leaves: a spell every character has that switches it is never cast.
        var spells = knowledge.SpellsOf(fight.ActorId);

        return spells.Any(SwitchesSummonControl) ? knowledge.With(fight.ActorId, spells.RemoveAll(SwitchesSummonControl)) : knowledge;
    }

    private bool SwitchesSummonControl(SpellLevel level)
    {
        return IsCommon(level) && ReachesSummonControl(level, 0);
    }

    private bool ReachesSummonControl(in SpellLevel level, int depth)
    {
        foreach (var effect in _spells.EffectsOf(level))
        {
            if (effect.EffectId is SummonControl)
                return true;

            if (depth < SummonControlDepth && _actions.Of(effect.EffectId).Kind is EffectKind.CastSpell && _spells.TryGetLevel(effect.DiceNum, Math.Max(1, effect.DiceSide), out var cast)
                && cast.SpellId != level.SpellId && ReachesSummonControl(cast, depth + 1))
            {
                return true;
            }
        }

        return false;
    }

    private ImmutableArray<EffectElement> BlowElements(SpellLevel level, Combatant caster)
    {
        // The elements a cast strikes in, its caster's best or worst resolved: Élémentaire binds a fighter to one (D497).
        var elements = ImmutableArray.CreateBuilder<EffectElement>();

        foreach (var effect in _spells.EffectsOf(level))
        {
            var action = _actions.Of(effect.EffectId);

            if (action.Kind is EffectKind.Damage or EffectKind.Steal or EffectKind.FixedDamage && EffectFormulas.Resolve(action.Element, caster) is var element and not EffectElement.None && !elements.Contains(element))
                elements.Add(element);
        }

        return elements.ToImmutable();
    }

    private static HashSet<long> EnemiesAlive(ImaginedFight fight)
    {
        var team = fight.Actor.Team;

        return [.. fight.Fighters.Where(fighter => fighter.IsAlive && fighter.Team != team).Select(fighter => fighter.Id)];
    }

    private static int Nearest(ImaginedFight fight, int team, int cell)
    {
        var nearest = int.MaxValue;

        foreach (var fighter in fight.Fighters)
        {
            if (fighter.IsAlive && fighter.Team != team && fighter.Cell is not Combatant.NoCell)
                nearest = Math.Min(nearest, MapGeometry.Distance(cell, fighter.Cell));
        }

        return nearest;
    }

    /// <summary>Chooses where the fighter playing stands as the fight starts by its distance to the enemies alone (D620).</summary>
    /// <param name="fight">The fight as placed now.</param>
    /// <param name="cells">The team's placement cells.</param>
    /// <param name="nearest">Whether the cell nearest an enemy is wanted, rather than the one whose nearest enemy is furthest.</param>
    /// <returns>The free cell whose nearest enemy is nearest, or furthest; the fighter's own on a tie, then the first listed; its own when no enemy is placed.</returns>
    /// <remarks>
    /// The owner's ask: a fixed rule, blind to range and breed, which D478 rejected as the AI's way and which a player may choose
    /// instead of it. Only a cell no fighter stands on is taken, so that each character of a group takes the next one free.
    /// </remarks>
    public static int PlaceByDistance(ImaginedFight fight, IEnumerable<int> cells, bool nearest)
    {
        ArgumentNullException.ThrowIfNull(fight);
        ArgumentNullException.ThrowIfNull(cells);

        var actor = fight.Actor;
        var best = actor.Cell;
        var bestDistance = actor.Cell is Combatant.NoCell ? (int?)null : Nearest(fight, actor.Team, actor.Cell);

        if (bestDistance is int.MaxValue)
            return best;

        foreach (var cell in cells)
        {
            if (cell == actor.Cell || !fight.Map.IsWalkable(cell) || fight.On(cell) is not null)
                continue;

            var distance = Nearest(fight, actor.Team, cell);

            if (distance is int.MaxValue)
                return actor.Cell;

            if (bestDistance is not { } known || (nearest ? distance < known : distance > known))
            {
                best = cell;
                bestDistance = distance;
            }
        }

        return best;
    }

    /// <summary>Gets the enemies playing before the fighter playing's first turn, whose threat a placement weighs (D478).</summary>
    /// <param name="fight">The fight as placed now.</param>
    /// <param name="turnOrder">The fighters' ids in the order they play, as the server lists them.</param>
    /// <returns>The enemies alive the order lists before the fighter, and those it does not list; null when it does not list the fighter.</returns>
    public static IReadOnlySet<long>? PlayingBefore(ImaginedFight fight, IReadOnlyList<long> turnOrder)
    {
        ArgumentNullException.ThrowIfNull(fight);
        ArgumentNullException.ThrowIfNull(turnOrder);

        var place = -1;

        for (var index = 0; index < turnOrder.Count && place < 0; index++)
        {
            if (turnOrder[index] == fight.ActorId)
                place = index;
        }

        if (place < 0)
            return null;

        // An enemy the order does not list is held as playing first: its threat left out would place the fighter in its reach.
        var after = turnOrder.Skip(place + 1).ToHashSet();

        return EnemiesAlive(fight).Where(enemy => !after.Contains(enemy)).ToHashSet();
    }

    private static double Judged(FightJudge judge, ImaginedFight fight, IReadOnlySet<long>? threatening)
    {
        return threatening is null ? judge.Judge(fight) : judge.Judge(fight, threatening);
    }

    /// <summary>Gets a judge of a fight as it stands, which a search and a placement share.</summary>
    /// <param name="fight">The fight.</param>
    /// <param name="knowledge">What the AI knows of the fighters.</param>
    /// <param name="weights">The weights.</param>
    /// <returns>The judge.</returns>
    public FightJudge JudgeOf(ImaginedFight fight, FightKnowledge knowledge, TacticWeights weights)
    {
        ArgumentNullException.ThrowIfNull(fight);
        ArgumentNullException.ThrowIfNull(knowledge);

        return new FightJudge(fight, knowledge, weights, Blows, _actions, Rules, Moves, _states, SummonsOf(fight, knowledge), Bombs, Effects, Imagination);
    }

    /// <summary>Gets the levels a fighter casts: as the knowledge lists them, else, for a summon the search brought, its monster's at its grade.</summary>
    /// <param name="fight">The fight.</param>
    /// <param name="fighter">The fighter.</param>
    /// <param name="knowledge">What the AI knows of the fighters.</param>
    /// <returns>The levels; none when not known.</returns>
    public ImmutableArray<SpellLevel> SpellsOf(ImaginedFight fight, Combatant fighter, FightKnowledge knowledge)
    {
        ArgumentNullException.ThrowIfNull(fight);
        ArgumentNullException.ThrowIfNull(fighter);
        ArgumentNullException.ThrowIfNull(knowledge);

        if (knowledge.Spells.TryGetValue(fighter.Id, out var known))
            return known;

        return fighter is { MonsterId: { } monster, Grade: { } grade } ? MonsterSpells.Of(monster, grade) : [];
    }

    private List<(Combatant Summon, ImmutableArray<SpellLevel> Levels)> SummonsOf(ImaginedFight fight, FightKnowledge knowledge)
    {
        // Each summon the fighter playing's levels may bring, once, as it would come now.
        var summons = new List<(Combatant, ImmutableArray<SpellLevel>)>();
        var seen = new HashSet<(int, int)>();
        var actor = fight.Actor;

        foreach (var level in knowledge.SpellsOf(actor.Id))
        {
            foreach (var effect in _spells.EffectsOf(level))
            {
                if (_actions.Of(effect.EffectId).Kind is not EffectKind.Summon || !_monsters.TryGetMonster(effect.DiceNum, out var monster))
                    continue;

                var gradeOf = Math.Clamp(effect.DiceSide, 1, Math.Max(1, (int)monster.GradeCount));

                if (!seen.Add((monster.Id, gradeOf)) || !_monsters.TryGetGrade(monster.Id, gradeOf, out var grade))
                    continue;

                summons.Add((Summons.Of(actor, monster, grade, FirstJudgedSummon - summons.Count, Combatant.NoCell), MonsterSpells.Of(monster.Id, gradeOf)));
            }
        }

        return summons;
    }

    /// <summary>Gets how the fight looks for the fighter playing's side as it starts.</summary>
    /// <param name="fight">The fight.</param>
    /// <param name="knowledge">What the AI knows of the fighters.</param>
    /// <returns>The odds.</returns>
    public FightOdds Odds(ImaginedFight fight, FightKnowledge knowledge)
    {
        return JudgeOf(fight, knowledge, TacticWeights.Default).Odds(fight, knowledge);
    }

    /// <summary>Gets how the fight looks for the fighter playing's side over its course, the enemies dying one after another (<see cref="FightJudge.OddsOverTheFight"/>, D249).</summary>
    /// <param name="fight">The fight.</param>
    /// <param name="knowledge">What the AI knows of the fighters.</param>
    /// <returns>The odds.</returns>
    public FightOdds OddsOverTheFight(ImaginedFight fight, FightKnowledge knowledge)
    {
        return JudgeOf(fight, knowledge, TacticWeights.Default).OddsOverTheFight(fight, knowledge);
    }

    /// <summary>Chooses where the fighter playing stands as the fight starts, among its team's placement cells.</summary>
    /// <param name="fight">The fight as placed now.</param>
    /// <param name="cells">The team's placement cells.</param>
    /// <param name="knowledge">What the AI knows of the fighters.</param>
    /// <param name="weights">The weights.</param>
    /// <param name="turnOrder">The fighters' ids in the order they play, as the server lists them; empty when not known.</param>
    /// <returns>The cell judged best, the fighter's own on a tie; its own when no other is free.</returns>
    /// <remarks>
    /// Each free cell judged as a turn's end is (<see cref="FightJudge"/>): the enemies' threat there against the damage it may
    /// deal from there. The owner's report (D478): the threat is only that of the enemies playing before the fighter's first
    /// turn, those after finding it gone from where it stood, so that one playing first goes where it strikes and one playing
    /// after the enemies stays out of their reach; every enemy's when the fighter is not in the order.
    /// </remarks>
    public int Place(ImaginedFight fight, IEnumerable<int> cells, FightKnowledge knowledge, TacticWeights weights, IReadOnlyList<long>? turnOrder = null)
    {
        ArgumentNullException.ThrowIfNull(fight);
        ArgumentNullException.ThrowIfNull(cells);

        var judge = JudgeOf(fight, knowledge, weights);
        var actor = fight.Actor;
        var threatening = PlayingBefore(fight, turnOrder ?? []);
        var best = actor.Cell;
        var bestScore = Judged(judge, fight, threatening);

        foreach (var cell in cells)
        {
            if (cell == actor.Cell || !fight.Map.IsWalkable(cell) || fight.On(cell) is not null)
                continue;

            var score = Judged(judge, fight.With(actor with { Cell = cell }), threatening);

            if (score > bestScore + Better)
            {
                best = cell;
                bestScore = score;
            }
        }

        return best;
    }

    /// <summary>Searches the best sequence of walks and casts for the rest of the fighter playing's turn.</summary>
    /// <param name="fight">The fight as it stands.</param>
    /// <param name="knowledge">What the AI knows of the fighters.</param>
    /// <param name="weights">The weights.</param>
    /// <param name="limits">How far the search goes.</param>
    /// <param name="refused">Casts the server refused this turn, by spell and cell, never weighed again.</param>
    /// <param name="challenge">The fight's challenge the turn may keep, or null.</param>
    /// <returns>The plan, <see cref="TurnPlan.KeepsChallenge"/> when it keeps the challenge.</returns>
    /// <remarks>
    /// With a challenge (D466), the best plan is searched as always; when it does not keep the challenge, the best plan that
    /// does is searched too, its casts and walks only those the challenge allows and its turn ending only where it is kept.
    /// That plan is chosen while what it loses on the best, as judged once the enemies replied, stays within
    /// <see cref="TurnChallenge.MostLoss"/> of what the best gains on ending the turn now: a challenge that slows the fight
    /// more than its bonus pays is left.
    /// </remarks>
    public TurnPlan Plan(ImaginedFight fight, FightKnowledge knowledge, TacticWeights weights, TurnSearchLimits limits, IReadOnlySet<(int SpellId, int Cell)>? refused = null, TurnChallenge? challenge = null)
    {
        ArgumentNullException.ThrowIfNull(fight);
        ArgumentNullException.ThrowIfNull(knowledge);
        ArgumentNullException.ThrowIfNull(weights);
        ArgumentNullException.ThrowIfNull(limits);

        knowledge = WithoutSummonControl(fight, knowledge);

        // The best plan is watched for the challenge, never held to it: a challenge of the blows (D497) is broken by a cast on
        // the way, not only where the turn ends.
        var free = Search(fight, knowledge, weights, limits, new SearchClock(limits), refused, challenge, keep: false) ?? throw new UnreachableException("A search that keeps no challenge always ends the turn now among its finalists.");

        if (challenge is null || free.Plan.KeepsChallenge)
            return free.Plan;

        if (Search(fight, knowledge, weights, limits, new SearchClock(limits), refused, challenge, keep: true) is not { } kept)
            return free.Plan;

        var loss = free.Plan.Score - kept.Plan.Score;
        var gain = Math.Max(free.Plan.Score - free.Plan.Standing, Tie);

        return loss <= challenge.MostLoss * gain ? kept.Plan : free.Plan;
    }

    private (TurnPlan Plan, ImaginedFight End)? Search(ImaginedFight fight, FightKnowledge knowledge, TacticWeights weights, TurnSearchLimits limits, SearchClock clock, IReadOnlySet<(int SpellId, int Cell)>? refused, TurnChallenge? challenge, bool keep)
    {
        // The owner's ask, for a fast farm (D408): but for the breeds of _summonsFirstBreeds, a summon is a last resort, brought when the
        // turn has nothing else worth doing; they slow a fight and rarely win it. Both passes share the search's budget (D509).
        if (SummonsAreLastResort(fight, knowledge) && Search(fight, knowledge.With(fight.Actor.Id, knowledge.SpellsOf(fight.Actor.Id).RemoveAll(level => IsLastResort(fight.Actor, level))), weights, limits, clock, refused, challenge, keep) is { Plan.IsEmpty: false } plain)
            return plain;

        var judge = JudgeOf(fight, knowledge, weights);
        var weighed = 1;
        var root = new Node(fight, [], judge.Judge(fight), challenge);
        var finalists = new List<Finalist>();
        List<Node> frontier = [root];

        // Ending the turn now, and the best walks: ended so, the turn is weighed against the enemies' reply too.
        Ends(root, judge, knowledge, keep, finalists, RootEnds, ref weighed);

        // F1 (D509): the first cast is weighed whatever the time, lest a search the machine starved of time pass the turn.
        for (var depth = 0; depth < limits.Depth && frontier.Count > 0 && (depth is 0 || !clock.CastsAreOver); depth++)
        {
            var children = new List<Node>();

            foreach (var node in frontier)
            {
                foreach (var (from, level, cell) in Casts(node.Fight, knowledge, limits, refused, keep ? node.Challenge : null))
                {
                    if (depth > 0 && clock.CastsAreOver)
                        break;

                    var walked = from is { } step ? Imagination.Walked(node.Fight, step.Cell, step.Left) : node.Fight;
                    var cast = Imagination.Cast(walked, level, cell);

                    // A guarded death is judged at the blows' worst, a high roll or a critical hit, over the whole turn: one the
                    // middle of the rolls left alive died to a critical hit, and the soul with it (D637).
                    var surplus = node.Surplus;

                    if (!knowledge.Spared.IsEmpty || knowledge.SparesTheEnd)
                        surplus = Surplus(walked, cast, Imagination.MostTaken(walked, level, cell), surplus);

                    // The owner's choice (D533): a wild mount is never killed before it is tamed, lest its capture be lost.
                    if (!knowledge.Spared.IsEmpty && KillsSpared(walked, cast, knowledge.Spared, surplus))
                        continue;

                    // The owner's ask (D632): a soul is captured only if the fight ends while the capture's state lasts.
                    if (knowledge.SparesTheEnd && EndsTheFight(walked, cast, surplus))
                        continue;

                    ImmutableArray<TacticAction> actions = from is { } walk
                        ? [.. node.Actions, TacticAction.Walk(walk.Cell), TacticAction.Cast(level.SpellId, level.Id, cell)]
                        : [.. node.Actions, TacticAction.Cast(level.SpellId, level.Id, cell)];

                    // A cast that breaks the challenge is no plan of a search that keeps it.
                    var stepped = node.Challenge?.Cast(walked, cast, BlowElements(level, walked.Actor));

                    if (keep && node.Challenge is not null && stepped is null)
                        continue;

                    children.Add(new Node(cast, actions, judge.Judge(cast), stepped, node.Broken || (node.Challenge is not null && stepped is null)) { Surplus = surplus });
                    weighed++;
                }
            }

            var seen = new HashSet<long>();
            var kept = new List<(Node Node, double Score)>();
            var ranked = children.OrderByDescending(child => child.Score).ToList();

            foreach (var child in WithEachPortals(WithEachStates(ranked, child => child.Fight.Actor, limits.Width * 2), ranked, limits.Width))
            {
                if (seen.Add(Signature(child.Fight)))
                    kept.Add((child, Ends(child, judge, knowledge, keep, finalists, 1, ref weighed)));
            }

            var leading = kept.OrderByDescending(pair => pair.Score).Select(pair => pair.Node).ToList();

            frontier = WithEachPortals(WithEachStates(leading, node => node.Fight.Actor, limits.Width), leading, limits.Width);
        }

        // A challenge may leave no end that keeps it.
        if (finalists.Count is 0)
            return null;

        // The finalists in the order the search ranks them, each once the enemies replied and the fighter playing played its
        // next turn from there (D210); ending the turn now wins a tie, or with a challenge the first end that keeps it.
        var standing = finalists[0];
        var best = standing;
        var bestScore = double.NegativeInfinity;
        var standingScore = 0.0;
        var scored = new List<(Finalist Finalist, double Score)>();
        var replied = 0;
        var later = knowledge with { Cooldowns = knowledge.Cooldowns.Where(pair => pair.Value > 1).ToImmutableDictionary(pair => pair.Key, pair => pair.Value - 1) };

        // Ending the turn still carrying is the last resort of a turn that began so (D474).
        var lastResort = Carrying.Carries(standing.End.Fighters, standing.End.ActorId) && finalists.Count > 1;

        var acting = 0;

        foreach (var finalist in finalists.OrderByDescending(finalist => finalist.Score).Take(Finalists).Append(standing).Distinct())
        {
            // Past the budget (D509), ending the turn now and the best end that acts are still weighed: a turn is never passed for
            // want of time.
            if (finalist != standing && acting++ > 0 && clock.IsOver)
                continue;

            var reply = Replies(finalist.End, knowledge, judge);
            var score = judge.JudgeReplied(reply, NextTurn(reply, later, judge, limits).Gain);

            weighed++;
            replied++;

            if (finalist == standing)
                standingScore = score;

            if (lastResort && finalist == standing)
                continue;

            scored.Add((finalist, score));

            if (score > bestScore + Better || (finalist == standing && score >= bestScore - Better))
            {
                best = finalist;
                bestScore = score;
            }
        }

        // Measured on the captures of 2026-11-20 and 21: in 75 of the 182 turns D3B passed far from the enemies, a walk nearer
        // them the approach weighed better before the reply did no better after it, next turn's search gaining as much from
        // either cell and the approach then left out, and ending the turn now won the tie. A walk nearer the enemies that
        // the judge weighed better before the reply wins a tie within a point after it; scoring under standing, it is never
        // swapped below for a plan of as few actions that ending the turn now beat, a walk away from the enemies among them.
        var walkedNearer = false;

        if (best == standing && standing.End.Actor.Cell is not Combatant.NoCell)
        {
            var from = Nearest(standing.End, standing.End.Actor.Team, standing.End.Actor.Cell);
            var nearer = double.NegativeInfinity;

            foreach (var (finalist, score) in scored)
            {
                if (finalist.Actions is [{ Kind: TacticActionKind.Walk }] && finalist.Score > standing.Score + Better && score >= standingScore - Tie && score > nearer
                    && Nearest(finalist.End, finalist.End.Actor.Team, finalist.End.Actor.Cell) < from)
                {
                    best = finalist;
                    bestScore = score;
                    nearer = score;
                    walkedNearer = true;
                }
            }
        }

        // Ending the turn now keeps its tie; between plans that act and leave the same enemies alive, the one with the fewest actions
        // wins one within a point.
        var chosen = best;
        var chosenScore = bestScore;

        if (best != standing && !walkedNearer)
        {
            var alive = EnemiesAlive(best.End);

            foreach (var (finalist, score) in scored)
            {
                if (finalist == standing || score < bestScore - Tie || !EnemiesAlive(finalist.End).SetEquals(alive))
                    continue;

                if (finalist.Actions.Length < chosen.Actions.Length || (finalist.Actions.Length == chosen.Actions.Length && score > chosenScore + Better))
                {
                    chosen = finalist;
                    chosenScore = score;
                }
            }
        }

        return (new TurnPlan(chosen.Actions, chosenScore, standingScore, weighed, clock.Elapsed) { KeepsChallenge = challenge is not null && chosen.Keeps, Replied = replied }, chosen.End);
    }

    /// <summary>Gets the fight once the fighter playing's summons, then the enemies, played their next turns after its, as greedily as the search imagines them.</summary>
    /// <param name="fight">The fight as the fighter playing's turn ends.</param>
    /// <param name="knowledge">What the AI knows of the fighters' spells.</param>
    /// <param name="judge">The judge, whose worth of the fighter playing's side each enemy lowers as much as it can.</param>
    /// <returns>The fight once each living enemy played, its fighter playing the same.</returns>
    public ImaginedFight Replies(ImaginedFight fight, FightKnowledge knowledge, FightJudge judge)
    {
        ArgumentNullException.ThrowIfNull(fight);
        ArgumentNullException.ThrowIfNull(knowledge);
        ArgumentNullException.ThrowIfNull(judge);

        var team = fight.Actor.Team;
        var replied = Imagination.TurnEnded(fight, fight.ActorId);

        // Measured (9f2): a summon plays right after its summoner, the latest summoned first, so before the enemies.
        foreach (var summon in fight.Fighters.Where(fighter => fighter.SummonerId == fight.ActorId && (fighter.MonsterProperties & MonsterProperties.CanPlay) is not 0).OrderBy(fighter => fighter.Id))
        {
            if (summon.IsAlive && summon.Cell is not Combatant.NoCell)
                replied = Played(replied, summon.Id, fight.Round, view => Reply(view, summon.Id, SpellsOf(view, summon, knowledge), other => -judge.Standing(other), strikesOnly: false));
        }

        // An enemy's turn in the reply is taken as the next round's for its marks' time, as most enemies play before the
        // fighter playing's next turn.
        foreach (var enemy in fight.Fighters)
        {
            if (enemy.IsAlive && enemy.Team != team && enemy.Cell is not Combatant.NoCell)
                replied = Played(replied, enemy.Id, fight.Round + 1, view => Reply(view, enemy.Id, knowledge.SpellsOf(enemy.Id), judge.AlliesWorth, strikesOnly: true));
        }

        // The fighter playing's next turn begins with the marks on its cell striking it, before it plays (9f4).
        replied = Imagination.TurnStarted(replied with { ActorId = fight.ActorId }, fight.ActorId, fight.Round + 1);

        return replied with { ActorId = fight.ActorId, History = fight.History };
    }

    /// <summary>Gets the fighter playing's next turn once the enemies replied, as greedily as their replies: what it adds to its side's worth.</summary>
    /// <param name="replied">The fight once the enemies replied.</param>
    /// <param name="knowledge">What the AI knows of the fighters, the cooldowns as they will be next turn.</param>
    /// <param name="judge">The judge, whose <see cref="FightJudge.Standing"/> the turn raises as much as it can.</param>
    /// <param name="limits">How far the search goes, for the cells it weighs.</param>
    /// <returns>The fight once the turn is played, and what it added; none when nothing raises it.</returns>
    /// <remarks>
    /// Each cast is the one, from where the fighter stands or a cell it walks to first, that raises the worth most, through the
    /// rules, the zones and the effects, as many fighters as it reaches; <see cref="NextTurnCasts"/> at most (D210).
    /// </remarks>
    public (ImaginedFight Fight, double Gain) NextTurn(ImaginedFight replied, FightKnowledge knowledge, FightJudge judge, TurnSearchLimits limits)
    {
        ArgumentNullException.ThrowIfNull(replied);
        ArgumentNullException.ThrowIfNull(knowledge);
        ArgumentNullException.ThrowIfNull(judge);
        ArgumentNullException.ThrowIfNull(limits);

        var fight = judge.NextTurnStart(replied);
        var start = judge.Standing(fight);
        var worth = start;

        if (fight.Find(fight.ActorId) is not { IsAlive: true })
            return (fight, 0);

        for (var cast = 0; cast < NextTurnCasts; cast++)
        {
            ImaginedFight? found = null;
            var bestWorth = worth + Better;

            foreach (var (from, level, cell) in Casts(fight, knowledge, limits with { CellsPerLevel = Math.Min(limits.CellsPerLevel, NextTurnCells), WalksPerTarget = 1 }, null, null))
            {
                var walked = from is { } step ? Imagination.Walked(fight, step.Cell, step.Left) : fight;
                var after = Imagination.Cast(walked, level, cell);
                var raised = judge.Standing(after);

                if (raised > bestWorth)
                {
                    found = after;
                    bestWorth = raised;
                }
            }

            if (found is null)
                break;

            fight = found;
            worth = bestWorth;
        }

        return (fight, worth - start);
    }

    /// <summary>Gets the cells a walk of the fighter playing steps on to a cell, as <see cref="FightMoves.Path"/> gives them.</summary>
    /// <param name="fight">The fight.</param>
    /// <param name="cell">The cell walked to.</param>
    /// <returns>The path, its first cell where the fighter stands; empty when it does not reach the cell.</returns>
    public ImmutableArray<int> PathTo(ImaginedFight fight, int cell)
    {
        ArgumentNullException.ThrowIfNull(fight);

        return Moves.Path(fight.Map, fight.Fighters, fight.Actor, cell, Glyphs.TrapCells(fight.Marks));
    }

    /// <summary>Finds how the fighter playing tames a wild mount for its capture this turn: the cast, from where it stands or once it walked within reach (D533).</summary>
    /// <param name="fight">The fight as it stands.</param>
    /// <param name="knowledge">What the AI knows of the fighters' spells and the cooldowns of the fighter playing.</param>
    /// <param name="spellIds">The taming spells, those the capture nets give.</param>
    /// <param name="targets">The mounts to tame, by fighter.</param>
    /// <returns>The walk and the cast, the walk that keeps the most MP first; none when no mount may be tamed this turn, then pending while only the reach stands in the way.</returns>
    public TamingPlan Taming(ImaginedFight fight, FightKnowledge knowledge, IReadOnlySet<int> spellIds, IReadOnlySet<long> targets)
    {
        ArgumentNullException.ThrowIfNull(fight);
        ArgumentNullException.ThrowIfNull(knowledge);
        ArgumentNullException.ThrowIfNull(spellIds);
        ArgumentNullException.ThrowIfNull(targets);

        var actor = fight.Actor;
        var mounts = fight.Fighters.Where(fighter => targets.Contains(fighter.Id) && fighter.IsAlive && fighter.Cell is not Combatant.NoCell).ToList();

        if (!actor.IsAlive || actor.Cell is Combatant.NoCell || mounts.Count is 0)
            return TamingPlan.None;

        var pending = false;
        List<(int Cell, (int MovementPoints, int ActionPoints) Left)>? walks = null;

        foreach (var level in knowledge.SpellsOf(actor.Id))
        {
            if (!spellIds.Contains(level.SpellId) || knowledge.Cooldowns.GetValueOrDefault(level.SpellId) > 0)
                continue;

            foreach (var mount in mounts)
            {
                var refusal = Rules.Check(fight.Map, fight.Fighters, fight.Marks, actor, level, mount.Cell, fight.History, fight.Round);

                if (refusal is CastRefusal.None)
                    return TamingPlan.Now([TacticAction.Cast(level.SpellId, level.Id, mount.Cell)]);

                // Any other refusal, such as the interval of a spell cast once a fight, holds for the whole fight.
                if (refusal is not (CastRefusal.OutOfRange or CastRefusal.NoLineOfSight or CastRefusal.NotEnoughActionPoints))
                    continue;

                pending = true;

                if (refusal is CastRefusal.NotEnoughActionPoints)
                    continue;

                walks ??= actor.MovementPoints > 0
                    ? [.. Moves.Reachable(fight.Map, fight.Fighters, actor, Glyphs.TrapCells(fight.Marks))
                        .Where(pair => pair.Key != actor.Cell)
                        .OrderByDescending(pair => pair.Value.MovementPoints)
                        .ThenBy(pair => MapGeometry.Distance(pair.Key, mount.Cell))
                        .Select(pair => (pair.Key, pair.Value))]
                    : [];

                foreach (var (from, left) in walks)
                {
                    var moved = actor with { Cell = from, MovementPoints = left.MovementPoints, ActionPoints = left.ActionPoints };
                    var there = fight.With(moved);

                    if (Rules.Check(there.Map, there.Fighters, there.Marks, moved, level, mount.Cell, there.History, there.Round) is CastRefusal.None)
                        return TamingPlan.Now([TacticAction.Walk(from), TacticAction.Cast(level.SpellId, level.Id, mount.Cell)]);
                }
            }
        }

        return pending ? TamingPlan.Later : TamingPlan.None;
    }

    private static bool EndsTheFight(ImaginedFight before, ImaginedFight after, ImmutableDictionary<long, int> surplus)
    {
        // A summon dies with its summoner, so the enemies' summons alone left end the fight as well.
        var team = before.Actor.Team;

        return before.Fighters.Any(fighter => fighter.IsAlive && fighter.Team != team && !fighter.IsSummon)
            && !after.Fighters.Any(fighter => fighter.Team != team && !fighter.IsSummon && SurelyAlive(fighter, surplus));
    }

    private static bool KillsSpared(ImaginedFight before, ImaginedFight after, ImmutableArray<long> spared, ImmutableDictionary<long, int> surplus)
    {
        foreach (var id in spared)
        {
            if (before.Fighters.Any(fighter => fighter.Id == id && fighter.IsAlive) && !after.Fighters.Any(fighter => fighter.Id == id && SurelyAlive(fighter, surplus)))
                return true;
        }

        return false;
    }

    private static int Effective(Combatant fighter)
    {
        return fighter.Life + Math.Max(0, fighter.Characteristic(FightCharacteristic.Shield));
    }

    private static bool SurelyAlive(Combatant fighter, ImmutableDictionary<long, int> surplus)
    {
        return fighter.IsAlive && Effective(fighter) > surplus.GetValueOrDefault(fighter.Id);
    }

    private static ImmutableDictionary<long, int> Surplus(ImaginedFight before, ImaginedFight after, ImmutableDictionary<long, int> most, ImmutableDictionary<long, int> surplus)
    {
        // What the worst rolls take beyond what the cast is foreseen to take, added up over the turn's casts.
        foreach (var (id, taken) in most)
        {
            if (before.Find(id) is not { IsAlive: true } struck || after.Find(id) is not { } then)
                continue;

            var foreseen = Math.Max(0, Effective(struck) - (then.IsAlive ? Effective(then) : 0));

            if (taken > foreseen)
                surplus = surplus.SetItem(id, surplus.GetValueOrDefault(id) + taken - foreseen);
        }

        return surplus;
    }

    private double Ends(Node node, FightJudge judge, FightKnowledge knowledge, bool keep, List<Finalist> finalists, int most, ref int weighed)
    {
        // Ending where the fighter stands comes first, so that a tie keeps it there and no walk is sent; with a challenge, only
        // the ends that keep it, a walk worse than standing among them when standing breaks it.
        var actor = node.Fight.Actor;

        // The owner's choice (D474): a turn never ends carrying, a carry being thrown within the turn; a turn that began carrying
        // may end so only when nothing else can (Search), and walks nowhere first.
        var carrying = Carrying.Carries(node.Fight.Fighters, actor.Id);

        if (carrying && !node.Actions.IsEmpty)
            return node.Score;

        var challenge = node.Broken ? null : node.Challenge;
        var keepsHere = challenge?.IsKept(node.Fight, knowledge) ?? false;
        var here = !keep || keepsHere;
        List<Finalist> ends = here ? [new Finalist(node.Actions, node.Fight, node.Score, keepsHere)] : [];

        if (!carrying && actor.MovementPoints > 0 && actor.Cell is not Combatant.NoCell)
        {
            foreach (var (cell, left) in Moves.Reachable(node.Fight.Map, node.Fight.Fighters, actor, Glyphs.TrapCells(node.Fight.Marks)))
            {
                if (cell == actor.Cell)
                    continue;

                var walked = Imagination.Walked(node.Fight, cell, left);
                var keeps = challenge?.IsKept(walked, knowledge) ?? false;

                if (keep && !keeps)
                    continue;

                var score = judge.Judge(walked);

                weighed++;

                if (!here || score > node.Score + Better)
                    ends.Add(new Finalist([.. node.Actions, TacticAction.Walk(cell)], walked, score, keeps));
            }
        }

        var kept = (here ? ends.Take(1).Concat(ends.Skip(1).OrderByDescending(end => end.Score).Take(most)) : ends.OrderByDescending(end => end.Score).Take(most)).ToList();

        finalists.AddRange(kept);

        return kept.Count is 0 ? double.NegativeInfinity : kept.Max(end => end.Score);
    }

    private ImaginedFight Played(ImaginedFight fight, long fighterId, int round, Func<ImaginedFight, ImaginedFight> turn)
    {
        // A turn begins and ends with the marks on the fighter's cell striking it, which may kill it before it plays.
        var started = Imagination.TurnStarted(fight, fighterId, round);

        if (started.Find(fighterId) is not { IsAlive: true })
            return started;

        return Imagination.TurnEnded(turn(started), fighterId);
    }

    private ImaginedFight Reply(ImaginedFight fight, long fighterId, ImmutableArray<SpellLevel> levels, Func<ImaginedFight, double> worth, bool strikesOnly)
    {
        // An enemy lowers the worth of the fighter playing's side as much as it can, striking that side; one of that side's
        // summons lowers the worth's opposite, on any fighter, an ally it heals or boosts as an enemy it strikes.
        var view = fight with { ActorId = fighterId, History = CastHistory.Empty };

        if (levels.IsEmpty)
            return view;

        for (var cast = 0; cast < RepliesAnEnemy; cast++)
        {
            var enemy = view.Actor;

            if (!enemy.IsAlive || enemy.Cell is Combatant.NoCell)
                break;

            var mobile = !enemy.IsStatic && (enemy.MonsterId is null || (enemy.MonsterProperties & MonsterProperties.CanMove) is not 0);
            var traps = Glyphs.TrapCells(view.Marks);
            var reachable = mobile && enemy.MovementPoints > 0 ? Moves.Reachable(view.Map, view.Fighters, enemy, traps) : new Dictionary<int, (int, int)> { [enemy.Cell] = (enemy.MovementPoints, enemy.ActionPoints) };
            var foes = view.Fighters.Where(fighter => fighter.IsAlive && fighter.Team != enemy.Team && fighter.Cell is not Combatant.NoCell).Select(fighter => fighter.Cell).ToList();
            var targets = strikesOnly ? foes : [.. view.Fighters.Where(fighter => fighter.IsAlive && fighter.Cell is not Combatant.NoCell).Select(fighter => fighter.Cell)];

            if (foes.Count is 0)
                break;

            // The cells nearest its foes, where its blows land, those keeping the most MP first.
            var cells = reachable.OrderBy(pair => foes.Min(foe => MapGeometry.Distance(pair.Key, foe))).ThenByDescending(pair => pair.Value.MovementPoints).Take(ReplyCells).ToList();
            ImaginedFight? best = null;
            var bestWorth = worth(view) - Better;

            foreach (var level in levels)
            {
                foreach (var (from, left) in cells)
                {
                    // An enemy that walks onto an open portal strikes from the one it comes out of (D492).
                    var (landed, marks) = Portals.Moved(view.Marks, view.Fighters, enemy, from);
                    var moved = enemy with { Cell = landed, MovementPoints = left.MovementPoints, ActionPoints = left.ActionPoints };

                    if (moved.ActionPoints < CastRules.Modified(level, moved).ApCost)
                        continue;

                    var there = landed == from ? view.With(moved) : view.With(moved) with { Marks = marks };

                    // An enemy that walks onto a trap sets it off before it strikes, and may die of it (D493).
                    if (from != enemy.Cell && traps.Contains(from))
                    {
                        there = Imagination.Walked(view, from, left);
                        moved = there.Actor;

                        if (!moved.IsAlive)
                            continue;
                    }

                    foreach (var target in targets)
                    {
                        if (Rules.Check(there.Map, there.Fighters, there.Marks, moved, level, target, there.History, there.Round) is not CastRefusal.None)
                            continue;

                        var after = Imagination.Cast(there, level, target);
                        var lowered = worth(after);

                        if (lowered < bestWorth)
                        {
                            best = after;
                            bestWorth = lowered;
                        }
                    }
                }
            }

            if (best is null)
                break;

            view = best;
        }

        return view;
    }

    private IEnumerable<((int Cell, (int MovementPoints, int ActionPoints) Left)? From, SpellLevel Level, int Cell)> Casts(ImaginedFight fight, FightKnowledge knowledge, TurnSearchLimits limits, IReadOnlySet<(int SpellId, int Cell)>? refused, TurnChallenge? challenge)
    {
        var actor = fight.Actor;

        if (!actor.IsAlive || actor.Cell is Combatant.NoCell)
            yield break;

        var reachable = actor.MovementPoints > 0 ? Moves.Reachable(fight.Map, fight.Fighters, actor, Glyphs.TrapCells(fight.Marks)) : new Dictionary<int, (int, int)> { [actor.Cell] = (actor.MovementPoints, actor.ActionPoints) };
        var walks = reachable
            .Where(pair => pair.Key != actor.Cell && challenge?.AllowsWalk(fight, knowledge, pair.Value.MovementPoints) is not false)
            .OrderByDescending(pair => pair.Value.MovementPoints)
            .ThenBy(pair => MapGeometry.Distance(actor.Cell, pair.Key))
            .ToList();

        foreach (var level in knowledge.SpellsOf(actor.Id))
        {
            if (knowledge.Cooldowns.GetValueOrDefault(level.SpellId) > 0 || actor.ActionPoints < CastRules.Modified(level, actor).ApCost || challenge?.AllowsCast(fight, level.SpellId) is false)
                continue;

            foreach (var cell in TargetCells(fight, level, limits.CellsPerLevel).Union(PortalCells(fight, level)))
            {
                if (refused?.Contains((level.SpellId, cell)) is true)
                    continue;

                if (Rules.Check(fight.Map, fight.Fighters, fight.Marks, actor, level, cell, fight.History, fight.Round) is CastRefusal.None)
                {
                    yield return (null, level, cell);

                    continue;
                }

                var found = 0;

                foreach (var (from, left) in walks)
                {
                    if (found >= limits.WalksPerTarget)
                        break;

                    // A walk that ends on an open portal casts from the portal it comes out of (D492).
                    var (landed, marks) = Portals.Moved(fight.Marks, fight.Fighters, actor, from);
                    var moved = actor with { Cell = landed, MovementPoints = left.MovementPoints, ActionPoints = left.ActionPoints };
                    var modified = Rules.Cast(level, fight.Fighters, moved);

                    if (!SpellRange.Reaches(modified, moved.RangeBonus, landed, cell))
                        continue;

                    var there = landed == from ? fight.With(moved) : fight.With(moved) with { Marks = marks };

                    if (Rules.Check(there.Map, there.Fighters, there.Marks, moved, level, cell, there.History, there.Round) is not CastRefusal.None)
                        continue;

                    found++;

                    yield return ((from, left), level, cell);
                }
            }
        }
    }

    private List<int> PortalCells(ImaginedFight fight, in SpellLevel level)
    {
        // Beside the cells near the fighters, the portals' own cells, which a cast goes through (D468); and for a level that sets
        // a portal, the cells that line a way up with an enemy beside a portal of the team, as an exit or as an entry.
        var cells = new List<int>();

        if (!HasPortals(fight) && !Glyphs.SetsPortal(level))
            return cells;

        var actor = fight.Actor;

        foreach (var mark in fight.Marks)
        {
            if (mark.Kind is CellMarkKind.Portal)
                cells.Add(mark.Centre);
        }

        if (!Glyphs.SetsPortal(level) || actor.Cell is Combatant.NoCell)
            return cells;

        var from = MapGeometry.PointOf(actor.Cell);

        foreach (var mark in fight.Marks)
        {
            if (mark.Kind is not CellMarkKind.Portal || mark.Team != actor.Team)
                continue;

            var portal = MapGeometry.PointOf(mark.Centre);

            foreach (var enemy in fight.Fighters)
            {
                if (!enemy.IsAlive || enemy.Team == actor.Team || enemy.Cell is Combatant.NoCell)
                    continue;

                var target = MapGeometry.PointOf(enemy.Cell);

                // A cast on the portal at p from c lands on q + (p - c) out of the portal at q: either way, the other portal stands
                // at the enemy's cell less the one's, plus the caster's.
                if (MapGeometry.TryGetCell(new MapPoint(target.X - portal.X + from.X, target.Y - portal.Y + from.Y), out var other))
                    cells.Add(other);
            }
        }

        return cells;
    }

    private List<int> TargetCells(ImaginedFight fight, in SpellLevel level, int most)
    {
        var actor = fight.Actor;

        if (Rules.Throws(level) && Carrying.Carries(fight.Fighters, actor.Id))
            return ThrowCells(fight, level, most);

        var radius = 0;
        var free = (level.Properties & SpellLevelProperties.NeedFreeCell) is not 0;
        var bomb = false;
        var relative = new List<SpellZone>();

        foreach (var effect in _spells.EffectsOf(level))
        {
            var kind = _actions.Of(effect.EffectId).Kind;

            if (effect.Zone.Shape is SpellZoneShape.Relative)
                relative.Add(effect.Zone);

            free |= kind is EffectKind.Summon or EffectKind.Teleport;
            bomb |= kind is EffectKind.Summon && _spells.TryGetBomb(effect.DiceNum, out _);
            radius = Math.Max(radius, effect.Zone.Shape switch
            {
                SpellZoneShape.Point or SpellZoneShape.None or SpellZoneShape.Custom or SpellZoneShape.Relative => 0,
                SpellZoneShape.WholeMap or SpellZoneShape.WholeMapWithTheDead => 0,

                // A fork reaches a row past its size straight ahead (D473), as Trident struck two cells past the cell cast on.
                SpellZoneShape.Fork => Math.Min(effect.Zone.Size + 1, 6),
                _ => Math.Min((int)effect.Zone.Size, 6),
            });
        }

        var cells = new HashSet<int>();

        foreach (var fighter in fight.Fighters)
        {
            if (!fighter.IsAlive || fighter.Cell is Combatant.NoCell)
                continue;

            // A bomb cast on an enemy casts the bomb's instant spell there (9f3).
            if (bomb && fighter.Team != actor.Team)
                cells.Add(fighter.Cell);

            foreach (var zone in relative)
                RelativeCentres(cells, zone, fighter.Cell);

            // A free cell is sought beside a fighter, an enemy to strike or come near, an ally to stand by.
            var around = free ? Math.Max(1, radius) : radius;

            for (var cell = 0; cell < MapData.CellCount; cell++)
            {
                if (fight.Map.IsWalkable(cell) && MapGeometry.Distance(cell, fighter.Cell) <= around && (!free || fight.On(cell) is null))
                    cells.Add(cell);
            }
        }

        return [.. cells
            .OrderBy(cell => Nearest(fight, actor.Team, cell))
            .ThenBy(cell => MapGeometry.Distance(actor.Cell, cell))
            .Take(most)];
    }

    // A relative zone strikes cells far from the cell cast on (D608): the cells to cast on are the fighter's less each pair of
    // coordinates, as written, and turned by each quarter when the zone turns towards the cast.
    private void RelativeCentres(HashSet<int> cells, in SpellZone zone, int fighter)
    {
        var listed = _spells.CellsOf(zone);
        var target = MapGeometry.PointOf(fighter);
        var turns = zone.ForcedDirection is >= 0 and < MapCell.DirectionCount ? 4 : 1;

        for (var index = 0; index + 1 < listed.Length; index += 2)
        {
            var (x, y) = (listed[index], listed[index + 1]);

            for (var turn = 0; turn < turns; turn++)
            {
                if (MapGeometry.TryGetCell(new MapPoint(target.X - x, target.Y - y), out var centre))
                    cells.Add(centre);

                (x, y) = (-y, x);
            }
        }
    }

    private List<int> ThrowCells(ImaginedFight fight, in SpellLevel level, int most)
    {
        // A throw lands where the judge prefers its fighter (D474): an enemy among its own side's foes or into a zone, the cells
        // nearest the enemies, an ally out of their reach, the farthest; half each, in range of where the carrier stands.
        var actor = fight.Actor;
        var cells = new List<int>();

        foreach (var cell in SpellRange.Cells(Rules.Cast(level, fight.Fighters, actor), actor.RangeBonus, actor.Cell))
        {
            if (fight.Map.IsWalkable(cell) && fight.On(cell) is null)
                cells.Add(cell);
        }

        var ordered = cells.OrderBy(cell => Nearest(fight, actor.Team, cell)).ThenBy(cell => MapGeometry.Distance(actor.Cell, cell)).ToList();
        var near = most / 2;

        return [.. ordered.Take(near).Concat(Enumerable.Reverse(ordered).Take(most - near)).Distinct()];
    }


    private sealed record Node(ImaginedFight Fight, ImmutableArray<TacticAction> Actions, double Score, TurnChallenge? Challenge, bool Broken = false)
    {
        // What the worst rolls of the turn's casts would take from each fighter beyond what they are foreseen to (D637).
        public ImmutableDictionary<long, int> Surplus { get; init; } = ImmutableDictionary<long, int>.Empty;
    }

    private sealed record Finalist(ImmutableArray<TacticAction> Actions, ImaginedFight End, double Score, bool Keeps);
}
