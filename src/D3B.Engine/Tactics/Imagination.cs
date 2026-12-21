using System.Collections.Immutable;
using D3B.Data.Monsters;
using D3B.Data.Spells;
using D3B.Engine.Criteria;
using D3B.Engine.Effects;
using D3B.Engine.Fights;
using D3B.Engine.Maps;
using static D3B.Engine.Tactics.ImaginedFighters;

namespace D3B.Engine.Tactics;

/// <summary>What an action does to an imagined fight: a walk with its tackles, a cast with what its effects are foreseen to do.</summary>
/// <remarks>
/// <para>
/// A walk takes the MP and AP <see cref="FightMoves"/> says the path keeps. A cast spends its AP, counts in the caster's
/// history, then applies what <see cref="SpellEffects"/> foresees, in the level's order, each effect at the middle of its
/// range: damage taken from a shield first, then from life, a fighter dying at none; a steal healing its caster half; heals
/// up to the most life; shields; pushes and pulls along their line, stopped by what blocks them and hurting by the cells
/// left (<see cref="EffectFormulas.PushDamage"/>); swaps; boosts and deboosts, the AP and MP of the fighter playing at once
/// and the others' for their next turn; states set and removed; a spell's buffs dispelled; kills. An effect its mask only
/// maybe selects counts half, as does one of a random group, and one waiting for a trigger, such as a poison, counts half of
/// its damage. A critical hit is weighed by its chance (D207): what the level's effects give in life, damage, heals, shields
/// and characteristics, counts its share of a normal cast and of a critical hit; a push, a swap or a state, the normal
/// cast's alone. A boost, a deboost or a state that lasts is kept with its rounds (<see cref="ImaginedFight.Buffs"/>), which
/// the judge weighs over the turns it lasts (D209), and held by its fighter (<see cref="Combatant.Buffs"/>): one past its
/// level's stacks replaces the oldest of its spell and effect, as the server does (D227). The effects on a free cell, a
/// teleport of the caster and a summon, come from the level itself, the foreseen effects reaching only fighters.
/// </para>
/// <para>
/// A spell an effect casts at once on a fighter its mask surely selects is cast in turn, by whom and where
/// <see cref="EffectActions.CasterOf"/> says, its effects foreseen on the fight as the effects before left it, as deep as
/// a Zobal's masks chain them (D227): a mask takes the other masks' states off, puts its own on, then dispels the other
/// masks' buffs, each step reading the states the step before left. Such a spell's own critical hit is not weighed.
/// </para>
/// <para>
/// A Rogue's bombs (<see cref="Bombs"/>, 9f3): a bomb set off explodes with the bombs its chain reaches, each raised by their
/// combos summed; a bomb thrown on a fighter casts its instant spell there; a wall casts its spell on any fighter a cast or
/// a walk leaves on it, whether the wall came or the fighter did, and a push stops on the first wall cell it meets. Every
/// move counts, a push, a pull, a push to a cell, a teleport, a swap, a walk or a bomb moved.
/// </para>
/// <para>
/// Marks on cells (<see cref="Glyphs"/>, 9f4): a cast sets the glyphs its effects set; a glyph-aura casts its spell on the
/// fighters it covers as it comes, and on one a cast or a walk brings into it. As a fighter's turn begins
/// (<see cref="TurnStarted"/>), its author's marks whose time is out go, then each glyph struck as a turn begins and each
/// bombs' wall covering its cell casts its spell on it alone; as its turn ends (<see cref="TurnEnded"/>), each glyph struck as
/// a turn ends does.
/// </para>
/// <para>
/// Carrying (<see cref="Carrying"/>, D474): a carry takes the fighter it surely reaches off its cell, its caster's, unless its
/// states keep it from being carried (<see cref="CastRules.StatesLetCarry"/>, D483); a throw cast
/// on a free cell lands the fighter its caster carries there before its effects, so that those of mask <c>K</c> reach it, then
/// ends the carry.
/// </para>
/// <para>Built once per pack and shared, from any thread.</para>
/// </remarks>
public sealed class Imagination
{
    private const double Maybe = 0.5;

    // Measured (D224): a Zobal's mask casts the spell that takes the masks' states off, which casts the grade that does it,
    // three deep; a spell casting itself stops here.
    private const int MostCastDepth = 4;

    // Summons the search imagines take ids no server gives: the server's are small negative numbers (client.md).
    private const long FirstImaginedSummon = -100_000;

    // A push "without damage", as a Roublard's Botte's: measured (9f4), its target hurt by nothing as it was stopped.
    private const int HarmlessPush = 1103;

    // A level sets one mark an effect: a Féca's glyph sets two, a monster's four (9f4).
    private const int MostMarksACast = 8;

    [ThreadStatic]
    private static List<ForeseenEffect>[]? _foreseen;

    private readonly SpellCatalog _spells;
    private readonly MonsterCatalog _monsters;
    private readonly EffectActions _actions;
    private readonly SpellEffects _effects;
    private readonly Bombs _bombs;
    private readonly Glyphs _glyphs;
    private readonly CastRules _rules;

    /// <summary>Initializes a new instance of the <see cref="Imagination"/> class.</summary>
    /// <param name="spells">The pack's spells.</param>
    /// <param name="monsters">The pack's monsters, for summons.</param>
    /// <param name="actions">What each effect does.</param>
    /// <param name="effects">What casts are foreseen to do.</param>
    /// <param name="bombs">The Rogue's bombs, their explosions and walls.</param>
    /// <param name="glyphs">The marks spells set on cells.</param>
    /// <param name="rules">The rules of a cast, for whom a push moves.</param>
    public Imagination(SpellCatalog spells, MonsterCatalog monsters, EffectActions actions, SpellEffects effects, Bombs bombs, Glyphs glyphs, CastRules rules)
    {
        ArgumentNullException.ThrowIfNull(spells);
        ArgumentNullException.ThrowIfNull(monsters);
        ArgumentNullException.ThrowIfNull(actions);
        ArgumentNullException.ThrowIfNull(effects);
        ArgumentNullException.ThrowIfNull(bombs);
        ArgumentNullException.ThrowIfNull(glyphs);
        ArgumentNullException.ThrowIfNull(rules);

        _spells = spells;
        _monsters = monsters;
        _actions = actions;
        _effects = effects;
        _bombs = bombs;
        _glyphs = glyphs;
        _rules = rules;
    }

    private static int Expected(in ForeseenEffect effect, double share)
    {
        var middle = (effect.Value.Min + effect.Value.Max) / 2.0 * share;

        if (!effect.IsCertain)
            middle *= Maybe;

        if (effect.IsRandom)
            middle *= Maybe;

        return (int)Math.Round(middle, MidpointRounding.AwayFromZero);
    }

    /// <summary>Gets the fight once the fighter playing walked to a cell it reaches.</summary>
    /// <param name="fight">The fight before.</param>
    /// <param name="cell">The cell, among those <see cref="FightMoves.Reachable"/> gives.</param>
    /// <param name="left">The MP and AP it keeps there.</param>
    /// <returns>The fight after the walk, a bombs' wall it ends on cast on it.</returns>
    public ImaginedFight Walked(ImaginedFight fight, int cell, (int MovementPoints, int ActionPoints) left)
    {
        ArgumentNullException.ThrowIfNull(fight);

        // A walk that ends on an open portal comes out of the last of its chain, the two closed until a turn begins (D492).
        var (at, through) = Portals.Moved(fight.Marks, fight.Fighters, fight.Actor, cell);
        var walked = fight.With(fight.Actor with { Cell = at, MovementPoints = left.MovementPoints, ActionPoints = left.ActionPoints });

        if (at != cell)
            walked = walked with { Marks = through };

        if (!_bombs.Any(walked.Fighters) && !HasAura(walked.Marks) && !Glyphs.TrapCells(walked.Marks).Contains(at))
            return walked;

        var fighters = new List<Combatant>(walked.Fighters);
        var buffs = new List<ImaginedBuff>();
        var kept = walked.Buffs;
        var marks = new Ground(walked.Marks, walked.Round);

        Walled(walked.Map, fighters, fight.Fighters, buffs, ref kept, marks);
        Entered(walked.Map, fighters, fight.Fighters, marks, buffs, ref kept);
        Trapped(walked.Map, fighters, fight.Fighters, buffs, ref kept, marks);
        ForgelanceLance.Recovered(fighters, fight.Fighters);

        return walked with { Fighters = [.. fighters], Buffs = buffs.Count is 0 ? kept : kept.AddRange(buffs), Marks = marks.Result };
    }

    /// <summary>Gets the fight once the fighter playing cast a level on a cell, which the rules allow.</summary>
    /// <param name="fight">The fight before.</param>
    /// <param name="level">The level, of the pack's spells.</param>
    /// <param name="cell">The cell cast on.</param>
    /// <returns>The fight after the cast, as foreseen.</returns>
    public ImaginedFight Cast(ImaginedFight fight, in SpellLevel level, int cell)
    {
        ArgumentNullException.ThrowIfNull(fight);

        var caster = fight.Actor;
        var cost = CastRules.Modified(level, caster).ApCost;

        // A cast on an open portal lands where the portals send it (D468), the rules having checked it so.
        var through = _rules.Passage(fight.Marks, fight.Fighters, caster, level, cell);
        var at = through?.Target ?? cell;
        var target = fight.On(at);
        var fighters = new List<Combatant>(fight.Fighters.Length + 1);
        var buffs = new List<ImaginedBuff>();
        var kept = fight.Buffs;
        var marks = new Ground(fight.Marks, fight.Round);

        fighters.AddRange(fight.Fighters);

        var casterIndex = IndexOf(fighters, caster.Id);

        fighters[casterIndex] = caster with { ActionPoints = Math.Max(0, caster.ActionPoints - cost) };

        // A throw lands its carried on the cell first, still carried, so that its effects there reach it as K names it; the carry
        // ends once they are done (D474).
        var thrown = target is null && _rules.Throws(level) ? Carrying.CarriedBy(fighters, caster.Id) : -1;

        if (thrown >= 0)
            fighters[thrown] = fighters[thrown] with { Cell = at };

        Effects(fight.Map, fighters, casterIndex, level, at, EffectFormulas.CriticalChance(level, caster), buffs, ref kept, marks, 0, through: through);

        if (thrown >= 0)
            (fighters[casterIndex], fighters[thrown]) = Carrying.Released(fighters[casterIndex], fighters[thrown]);

        OnCell(fight.Map, fighters, casterIndex, level, at, buffs, ref kept, marks);

        if (BringsLance(level))
            fighters[casterIndex] = ForgelanceLance.Thrown(fighters[casterIndex]);

        Marked(fight.Map, fighters, casterIndex, level, at, buffs, ref kept, marks, 0);
        ThroughPortals(fighters, fight.Fighters, marks);

        Walled(fight.Map, fighters, fight.Fighters, buffs, ref kept, marks);
        Entered(fight.Map, fighters, fight.Fighters, marks, buffs, ref kept);
        Trapped(fight.Map, fighters, fight.Fighters, buffs, ref kept, marks);
        Departed(fighters, fight.Fighters);
        ForgelanceLance.Recovered(fighters, fight.Fighters);

        return fight with
        {
            Fighters = [.. fighters],
            History = fight.History.Cast(level.SpellId, target?.Id, fight.Round),
            Buffs = buffs.Count is 0 ? kept : kept.AddRange(buffs),
            Marks = marks.Result,
            StruckBySide = StruckBySide(fight.StruckBySide, fight.Fighters, fighters, caster),
        };
    }

    /// <summary>Gets the most life, shield first, a cast may take from each fighter it reaches: every blow at its highest roll, as a critical hit when the level may land one.</summary>
    /// <param name="fight">The fight before the cast.</param>
    /// <param name="level">The level, of the pack's spells.</param>
    /// <param name="cell">The cell cast on.</param>
    /// <returns>The most taken, by fighter; a fighter no blow reaches is not in it.</returns>
    /// <remarks>
    /// <see cref="Cast"/> foresees the middle of each roll, a critical hit weighed by its chance: a blow it foresees leaving a
    /// fighter alive kills it on a high roll or a critical hit (D637). An effect its mask only maybe selects, one drawn among
    /// others, and one waiting for a trigger, such as a poison, count whole. The spells an effect casts, bombs and glyphs, stay
    /// at what <see cref="Cast"/> foresees of them.
    /// </remarks>
    public ImmutableDictionary<long, int> MostTaken(ImaginedFight fight, in SpellLevel level, int cell)
    {
        ArgumentNullException.ThrowIfNull(fight);

        var caster = fight.Actor;
        var through = _rules.Passage(fight.Marks, fight.Fighters, caster, level, cell);
        var at = through?.Target ?? cell;
        var foreseen = new List<ForeseenEffect>();
        var normal = Taken(fight, caster, level, at, critical: false, foreseen, through);

        if (EffectFormulas.CriticalChance(level, caster) <= 0)
            return normal;

        var critical = Taken(fight, caster, level, at, critical: true, foreseen, through);

        foreach (var (id, most) in normal)
        {
            if (most > critical.GetValueOrDefault(id))
                critical = critical.SetItem(id, most);
        }

        return critical;
    }

    private ImmutableDictionary<long, int> Taken(ImaginedFight fight, Combatant caster, in SpellLevel level, int at, bool critical, List<ForeseenEffect> foreseen, PortalPassage? through)
    {
        var taken = ImmutableDictionary<long, int>.Empty;

        foreseen.Clear();
        _effects.Foresee(fight.Map, fight.Fighters, caster, level, at, critical, foreseen, through: through);

        foreach (var effect in foreseen)
        {
            if (effect.Action.Kind is EffectKind.Damage or EffectKind.Steal or EffectKind.FixedDamage && effect.Value.Max > 0)
                taken = taken.SetItem(effect.TargetId, taken.GetValueOrDefault(effect.TargetId) + effect.Value.Max);
        }

        foreseen.Clear();

        return taken;
    }

    /// <summary>Gets the fight as a fighter's turn begins: its marks whose time is out gone, then the glyphs and bombs' walls on its cell struck on it; a Forgelance's lance stays where it lies (D498).</summary>
    /// <param name="fight">The fight.</param>
    /// <param name="fighterId">The fighter whose turn begins.</param>
    /// <param name="round">The round its turn is in, which tells its marks whose time is out.</param>
    /// <returns>The fight once they struck; the same when nothing did.</returns>
    public ImaginedFight TurnStarted(ImaginedFight fight, long fighterId, int round)
    {
        ArgumentNullException.ThrowIfNull(fight);

        var struck = Struck(fight, fighterId, CellMarkKind.TurnStart, walls: true);

        // Measured (9f4): the server took a glyph back as its author's turn began, after the glyphs struck that author. A portal
        // stays the whole fight, the server naming no end for it (D468).
        // A portal a fighter went through opens again as any turn begins, as the references reopen it (D3, D492). A trap stays
        // until it is set off (D493).
        var kept = Portals.Reopened(struck.Marks.RemoveAll(mark => mark.AuthorId == fighterId && mark.EndRound <= round && mark.Kind is not (CellMarkKind.Portal or CellMarkKind.Trap)));

        return kept == struck.Marks ? struck : struck with { Marks = kept };
    }

    /// <summary>Gets the fight as a fighter's turn ends: the glyphs struck as a turn ends that cover its cell, struck on it.</summary>
    /// <param name="fight">The fight.</param>
    /// <param name="fighterId">The fighter whose turn ends.</param>
    /// <returns>The fight once they struck; the same when nothing did.</returns>
    public ImaginedFight TurnEnded(ImaginedFight fight, long fighterId)
    {
        ArgumentNullException.ThrowIfNull(fight);

        return Struck(fight, fighterId, CellMarkKind.TurnEnd, walls: false);
    }

    private static void ThroughPortals(List<Combatant> fighters, ImmutableArray<Combatant> before, Ground ground)
    {
        // Measured on 3.7.14.18 (D492): a fighter a push or a pull left on an open portal came out of the last of its chain, 200
        // slides of 224; one a cast moved otherwise is taken as one.
        if (!ground.Marks.Exists(mark => mark.Kind is CellMarkKind.Portal))
            return;

        var marks = ground.Result;
        var was = marks;

        for (var index = 0; index < before.Length && index < fighters.Count; index++)
        {
            var moved = fighters[index];

            if (moved.Id != before[index].Id || !moved.IsAlive || moved.Cell is Combatant.NoCell || moved.Cell == before[index].Cell)
                continue;

            var (cell, after) = Portals.Moved(marks, fighters, moved with { Cell = before[index].Cell }, moved.Cell);

            fighters[index] = moved with { Cell = cell };
            marks = after;
        }

        if (marks != was)
            ground.Replace(marks);
    }

    private static bool HasAura(IEnumerable<CellMark> marks)
    {
        foreach (var mark in marks)
        {
            if (mark.Kind is CellMarkKind.Aura)
                return true;
        }

        return false;
    }

    private ImaginedFight Struck(ImaginedFight fight, long fighterId, CellMarkKind kind, bool walls)
    {
        var target = fight.Find(fighterId);

        if (target is not { IsAlive: true } || target.Cell is Combatant.NoCell)
            return fight;

        var cell = target.Cell;
        var any = false;

        foreach (var mark in fight.Marks)
            any |= mark.Kind == kind && mark.Covers(cell);

        List<BombWallCell>? wallCells = null;

        if (walls && _bombs.Any(fight.Fighters) && !_bombs.IsBomb(target, out _))
        {
            _bombs.Walls(fight.Map, fight.Fighters, wallCells = []);
            any |= wallCells.Exists(wall => wall.Cell == cell);
        }

        if (!any)
            return fight;

        var fighters = new List<Combatant>(fight.Fighters);
        var buffs = new List<ImaginedBuff>();
        var kept = fight.Buffs;
        var marks = new Ground(fight.Marks, fight.Round);

        foreach (var mark in fight.Marks)
        {
            if (mark.Kind == kind && mark.Covers(cell))
                Strike(fight.Map, fighters, mark, fighterId, buffs, ref kept, marks);
        }

        var at = wallCells?.FindIndex(wall => wall.Cell == cell) ?? -1;

        if (at >= 0)
            StrikeWall(fight.Map, fighters, wallCells![at], cell, buffs, ref kept, marks, fighterId);

        ForgelanceLance.Recovered(fighters, fight.Fighters);

        return fight with { Fighters = [.. fighters], Buffs = buffs.Count is 0 ? kept : kept.AddRange(buffs), Marks = marks.Result };
    }

    private void Strike(FightMap map, List<Combatant> fighters, CellMark mark, long fighterId, List<ImaginedBuff> buffs, ref ImmutableArray<ImaginedBuff> kept, Ground marks)
    {
        // Measured (9f4): the glyph's spell, cast by its author on its middle, its effects on the fighter it struck alone.
        var author = IndexOf(fighters, mark.AuthorId);
        var index = IndexOf(fighters, fighterId);

        if (author < 0 || index < 0 || !fighters[author].IsAlive || !fighters[index].IsAlive || !_glyphs.TryGetLevel(mark, out var level))
            return;

        // A spell of one cell's zone reaches the fighter only on its own cell, as the references cast it (D3).
        var on = Reaches(map, fighters, fighters[author], level, mark.Centre, fighterId) ? mark.Centre : fighters[index].Cell;

        Effects(map, fighters, author, level, on, 0, buffs, ref kept, marks, 1, fighterId);
    }

    private bool Reaches(FightMap map, List<Combatant> fighters, Combatant caster, in SpellLevel level, int cell, long fighterId)
    {
        var foreseen = Foreseen(MostCastDepth);

        foreseen.Clear();
        _effects.Foresee(map, fighters, caster, level, cell, false, foreseen);

        var reaches = foreseen.Exists(effect => effect.TargetId == fighterId);

        foreseen.Clear();

        return reaches;
    }

    private void Marked(FightMap map, List<Combatant> fighters, int casterIndex, in SpellLevel level, int cell, List<ImaginedBuff> buffs, ref ImmutableArray<ImaginedBuff> kept, Ground marks, int depth)
    {
        if (!_glyphs.Sets(level))
            return;

        var set = new List<CellMark>();
        var first = 0;

        // The search's marks take ids below the server's, which count up from 1.
        foreach (var mark in marks.Marks)
            first = Math.Min(first, mark.Id);

        _glyphs.Set(map, fighters, fighters[casterIndex], level, cell, marks.Round, first - MostMarksACast, set);

        foreach (var mark in set)
        {
            marks.Place(mark);

            if (mark.Kind is not CellMarkKind.Aura || depth >= MostCastDepth || !_glyphs.TryGetLevel(mark, out var aura))
                continue;

            // A glyph-aura casts its spell on its middle as it comes, its zone and masks choosing the fighters it covers.
            Effects(map, fighters, casterIndex, aura, mark.Centre, 0, buffs, ref kept, marks, depth + 1);
        }
    }

    private void Entered(FightMap map, List<Combatant> fighters, ImmutableArray<Combatant> before, Ground marks, List<ImaginedBuff> buffs, ref ImmutableArray<ImaginedBuff> kept)
    {
        // A fighter a cast or a walk brought into a glyph-aura takes its spell, as one there as it came did.
        if (!HasAura(marks.Marks))
            return;

        // A mark's spell may set or trigger marks: those there as the fighters came strike.
        var auras = marks.Marks.FindAll(mark => mark.Kind is CellMarkKind.Aura);

        for (var index = 0; index < fighters.Count; index++)
        {
            var fighter = fighters[index];

            if (!fighter.IsAlive || fighter.Cell is Combatant.NoCell || before.FirstOrDefault(other => other.Id == fighter.Id) is not { } was || was.Cell == fighter.Cell)
                continue;

            foreach (var mark in auras)
            {
                if ((was.Cell is Combatant.NoCell || !mark.Covers(was.Cell)) && mark.Covers(fighter.Cell))
                    Strike(map, fighters, mark, fighter.Id, buffs, ref kept, marks);
            }
        }
    }

    private void Trapped(FightMap map, List<Combatant> fighters, ImmutableArray<Combatant> before, List<ImaginedBuff> buffs, ref ImmutableArray<ImaginedBuff> kept, Ground marks)
    {
        // As the references trigger a trap (D3, D493): a fighter a walk, a slide or a teleport brings onto its cells sets it
        // off, its author casting its spell on its middle, its zone choosing whom it strikes; it goes as it does. A fighter its
        // spell moves onto another trap sets that one off in turn.
        for (var trap = NextTrap(fighters, before, marks); trap is not null; trap = NextTrap(fighters, before, marks))
        {
            marks.Remove(trap);

            var author = IndexOf(fighters, trap.AuthorId);

            if (author >= 0 && fighters[author].IsAlive && _glyphs.TryGetLevel(trap, out var level))
                Effects(map, fighters, author, level, trap.Centre, 0, buffs, ref kept, marks, 1);
        }
    }

    private static CellMark? NextTrap(List<Combatant> fighters, ImmutableArray<Combatant> before, Ground marks)
    {
        foreach (var mark in marks.Marks)
        {
            if (mark.Kind is not CellMarkKind.Trap)
                continue;

            foreach (var fighter in fighters)
            {
                if (!fighter.IsAlive || fighter.Cell is Combatant.NoCell || !mark.Covers(fighter.Cell))
                    continue;

                var was = before.FirstOrDefault(other => other.Id == fighter.Id);

                if (was is null || was.Cell is Combatant.NoCell || !mark.Covers(was.Cell))
                    return mark;
            }
        }

        return null;
    }

    private static List<ForeseenEffect> Foreseen(int depth)
    {
        // A spell an effect casts is foreseen while its caster's effects are still applied: a list for each depth.
        var lists = _foreseen ??= new List<ForeseenEffect>[MostCastDepth + 1];

        return lists[depth] ??= [];
    }

    private static Combatant Held(Combatant target, in SpellLevel level, in ForeseenEffect effect, int value, long casterId)
    {
        return effect.Duration is 0 ? target : target with { Buffs = target.Buffs.Add(new HeldBuff(level.SpellId, effect.EffectId, value, CasterId: casterId)) };
    }

    private static void Forget(List<ImaginedBuff> buffs, ref ImmutableArray<ImaginedBuff> kept, long fighterId, int spellId, int characteristic, int change)
    {
        // The search's lasting buffs of a spell on a fighter go with what took them back, an earlier cast's as this one's.
        bool Matches(ImaginedBuff buff)
        {
            return buff.FighterId == fighterId && (spellId is 0 || buff.SpellId == spellId) && buff.Characteristic == characteristic && buff.Change == change;
        }

        buffs.RemoveAll(Matches);

        if (kept.Any(Matches))
            kept = kept.RemoveAll(Matches);
    }

    private static void Lasting(List<ImaginedBuff> buffs, Combatant caster, Combatant target, in ForeseenEffect effect, int characteristic, int change, int spellId)
    {
        if (effect.Duration is not 0 && change is not 0)
            buffs.Add(new ImaginedBuff(caster.Id, target.Id, characteristic, change, effect.Duration, spellId));
    }

    private void Effects(FightMap map, List<Combatant> fighters, int casterIndex, in SpellLevel level, int cell, double chance, List<ImaginedBuff> buffs, ref ImmutableArray<ImaginedBuff> kept, Ground marks, int depth, long? only = null, PortalPassage? through = null)
    {
        var foreseen = Foreseen(depth);
        var caster = fighters[casterIndex];

        foreseen.Clear();

        // Measured (9f4): a mark struck the fighter whole, three glyphs of rings of 2 and 3 cells dealing 120 where their
        // zones' decrease foresaw 86.
        _effects.Foresee(map, fighters, caster, level, cell, false, foreseen, whole: only is not null, through);

        var normal = foreseen.Count;

        if (chance > 0)
            _effects.Foresee(map, fighters, caster, level, cell, true, foreseen, whole: only is not null, through);

        for (var index = 0; index < foreseen.Count; index++)
        {
            var effect = foreseen[index];
            var critical = index >= normal;

            if ((critical && !InLife(effect.Action.Kind)) || (only is { } struck && effect.TargetId != struck))
                continue;

            if (effect.Action.Kind is EffectKind.CastSpell)
                CastBy(map, fighters, casterIndex, effect, cell, buffs, ref kept, marks, depth);
            else if (effect.Action.Kind is EffectKind.Detonate)
                Detonate(map, fighters, effect, buffs, ref kept, marks, depth);
            else if (effect.Action.Kind is EffectKind.TriggerRunes or EffectKind.TriggerGlyphs)
                Triggered(map, fighters, casterIndex, level, effect, cell, buffs, ref kept, marks, depth);
            else
                Apply(map, fighters, casterIndex, effect, cell, critical ? chance : InLife(effect.Action.Kind) ? 1 - chance : 1, level, buffs, ref kept, marks, through?.Exit);
        }

        foreseen.Clear();
    }

    private void CastBy(FightMap map, List<Combatant> fighters, int casterIndex, in ForeseenEffect effect, int cell, List<ImaginedBuff> buffs, ref ImmutableArray<ImaginedBuff> kept, Ground marks, int depth)
    {
        // A spell cast at once on a fighter the mask surely selects; one a trigger waits for, drawn, or only maybe cast is not.
        if (!effect.IsImmediate || !effect.IsCertain || effect.IsRandom || depth >= MostCastDepth)
            return;

        var targetIndex = IndexOf(fighters, effect.TargetId);

        if (targetIndex < 0 || !fighters[targetIndex].IsAlive || !_spells.TryGetLevel(effect.Value.Min, effect.Grade, out var level))
            return;

        var who = EffectActions.CasterOf(effect.EffectId);
        var by = who is SpellCaster.TargetOnItself or SpellCaster.TargetOnCell or SpellCaster.TargetOnCaster ? targetIndex : casterIndex;
        var at = who switch
        {
            SpellCaster.TargetOnItself or SpellCaster.CasterOnTarget => fighters[targetIndex].Cell,
            SpellCaster.TargetOnCell or SpellCaster.CasterOnCell => cell,
            _ => fighters[casterIndex].Cell,
        };

        if (!fighters[by].IsAlive)
            return;

        var on = at is Combatant.NoCell ? cell : at;

        Effects(map, fighters, by, level, on, 0, buffs, ref kept, marks, depth + 1);

        // Measured in the pack (D493): a Huppermage's spell sets its rune through the spell it casts, its own effect drawing it.
        Marked(map, fighters, by, level, on, buffs, ref kept, marks, depth + 1);
    }

    private void Triggered(FightMap map, List<Combatant> fighters, int casterIndex, in SpellLevel level, in ForeseenEffect effect, int cell, List<ImaginedBuff> buffs, ref ImmutableArray<ImaginedBuff> kept, Ground marks, int depth)
    {
        // As the references trigger them (D3, D493): a trigger of one cell, the caster's marks covering the cell cast on; of a
        // larger zone, those whose middle it covers. Each casts its spell by its author on its middle, a rune going first.
        if (!effect.IsImmediate || !effect.IsCertain || depth >= MostCastDepth || marks.Marks.Count is 0 || !TryGetTrigger(level, effect, out var trigger))
            return;

        var caster = fighters[casterIndex];
        var runes = effect.Action.Kind is EffectKind.TriggerRunes;
        var point = trigger.Zone.Shape is SpellZoneShape.Point;
        var zone = point ? default : ZoneCells.Of(trigger.Zone, _spells.CellsOf(trigger.Zone), map, CastRules.OccupiedBy(fighters), caster.Cell is Combatant.NoCell ? cell : caster.Cell, cell);
        var struck = new List<CellMark>();

        foreach (var mark in marks.Marks)
        {
            var kind = runes ? mark.Kind is CellMarkKind.Rune : mark.Kind is CellMarkKind.TurnStart or CellMarkKind.TurnEnd && _glyphs.CastsFrom(trigger.Value, mark.SpellId);

            if (mark.AuthorId == caster.Id && kind && (point ? mark.Covers(cell) : zone.Contains(mark.Centre)))
                struck.Add(mark);
        }

        foreach (var mark in struck)
        {
            if (runes)
                marks.Remove(mark);

            var author = IndexOf(fighters, mark.AuthorId);

            if (author >= 0 && fighters[author].IsAlive && _glyphs.TryGetLevel(mark, out var cast))
                Effects(map, fighters, author, cast, mark.Centre, 0, buffs, ref kept, marks, depth + 1);
        }
    }

    private bool TryGetTrigger(in SpellLevel level, in ForeseenEffect effect, out SpellEffect trigger)
    {
        foreach (var raw in _spells.EffectsOf(level))
        {
            if (raw.EffectId == effect.EffectId && raw.Value == effect.Value.Min && (raw.Properties & SpellEffectProperties.ForClientOnly) is 0)
            {
                trigger = raw;

                return true;
            }
        }

        trigger = default;

        return false;
    }

    private void Detonate(FightMap map, List<Combatant> fighters, in ForeseenEffect effect, List<ImaginedBuff> buffs, ref ImmutableArray<ImaginedBuff> kept, Ground marks, int depth)
    {
        // A bomb surely set off at once explodes, then the bombs its chain reaction reaches, each raised by the combos of all.
        if (!effect.IsImmediate || !effect.IsCertain || effect.IsRandom || depth >= MostCastDepth)
            return;

        var chain = new List<int>();

        _bombs.Chain(map, fighters, IndexOf(fighters, effect.TargetId), chain);

        var combo = 0;

        foreach (var index in chain)
            combo += Bombs.ComboOf(fighters[index]);

        foreach (var index in chain)
        {
            var bomb = fighters[index];

            if (!bomb.IsAlive || !_bombs.IsBomb(bomb, out var kind) || !_bombs.TryGetLevel(kind.ExplosionSpellId, bomb.Grade ?? 1, out var level))
                continue;

            fighters[index] = bomb with { Characteristics = bomb.Characteristics.SetItem(FightCharacteristic.BombComboBonus, combo) };
            Effects(map, fighters, index, level, bomb.Cell, 0, buffs, ref kept, marks, depth + 1);

            // Measured (9f3): every bomb that exploded died of it, as its explosion's last effects say.
            if (fighters[index].IsAlive)
                fighters[index] = fighters[index] with { Life = 0, IsAlive = false, Cell = Combatant.NoCell };
        }
    }

    private void Walled(FightMap map, List<Combatant> fighters, ImmutableArray<Combatant> before, List<ImaginedBuff> buffs, ref ImmutableArray<ImaginedBuff> kept, Ground marks)
    {
        // Measured (9f3): a wall cast its spell on the fighter it came onto as a bomb came, and on those a push left on it. So
        // it does here on any fighter a cast or a walk left on a wall: a wall that came, or a cell of one the fighter came to.
        if (!_bombs.Any(fighters))
            return;

        var walls = new List<BombWallCell>();

        _bombs.Walls(map, fighters, walls);

        if (walls.Count is 0)
            return;

        var earlier = new List<BombWallCell>();

        _bombs.Walls(map, before, earlier);

        for (var index = 0; index < fighters.Count; index++)
        {
            var fighter = fighters[index];
            var at = fighter.IsAlive && fighter.Cell is not Combatant.NoCell && !_bombs.IsBomb(fighter, out _) ? walls.FindIndex(wall => wall.Cell == fighter.Cell) : -1;

            if (at < 0)
                continue;

            var was = before.FirstOrDefault(other => other.Id == fighter.Id);

            // Measured (9f4): a fighter a Botte moved from a wall's cell onto another wall's was not struck again, 3 times; one
            // a push brought onto a wall from outside was.
            if (was is not null && was.Cell is not Combatant.NoCell && earlier.Exists(wall => wall.Cell == was.Cell))
                continue;

            StrikeWall(map, fighters, walls[at], fighter.Cell, buffs, ref kept, marks);
        }
    }

    private void StrikeWall(FightMap map, List<Combatant> fighters, BombWallCell wall, int cell, List<ImaginedBuff> buffs, ref ImmutableArray<ImaginedBuff> kept, Ground marks, long? only = null)
    {
        var summoner = IndexOf(fighters, wall.SummonerId);

        if (summoner < 0 || !fighters[summoner].IsAlive || !_bombs.TryGetLevel(wall.SpellId, wall.Grade, out var level))
            return;

        // The references lend a wall's bombs' combo to their summoner as it strikes (D3), as an explosion's raises it.
        var combo = fighters[summoner].Characteristic(FightCharacteristic.BombComboBonus);

        fighters[summoner] = fighters[summoner] with { Characteristics = fighters[summoner].Characteristics.SetItem(FightCharacteristic.BombComboBonus, combo + wall.Combo) };
        Effects(map, fighters, summoner, level, cell, 0, buffs, ref kept, marks, 1, only);
        fighters[summoner] = fighters[summoner] with { Characteristics = fighters[summoner].Characteristics.SetItem(FightCharacteristic.BombComboBonus, combo) };
    }

    private void Apply(FightMap map, List<Combatant> fighters, int casterIndex, in ForeseenEffect effect, int cell, double share, in SpellLevel level, List<ImaginedBuff> buffs, ref ImmutableArray<ImaginedBuff> kept, Ground marks, int? exit = null)
    {
        var index = IndexOf(fighters, effect.TargetId);

        if (index < 0)
            return;

        var target = fighters[index];
        var value = Expected(effect, share);

        if (!effect.IsImmediate)
        {
            // A buff waiting for its trigger, such as a poison at the target's turn, hurts later, if it ever triggers.
            if (effect.Action.Kind is EffectKind.Damage or EffectKind.Steal or EffectKind.FixedDamage)
                fighters[index] = Hurt(target, (int)(value * Maybe));

            return;
        }

        switch (effect.Action.Kind)
        {
            case EffectKind.Damage or EffectKind.FixedDamage:
                fighters[index] = Hurt(target, value);
                break;
            case EffectKind.Steal:
                fighters[index] = Hurt(target, value);
                fighters[casterIndex] = Healed(fighters[casterIndex], value / 2);
                break;
            case EffectKind.Heal or EffectKind.FixedHeal or EffectKind.PercentHeal:
                fighters[index] = Healed(target, value);
                break;
            case EffectKind.Shield or EffectKind.LifeShield or EffectKind.LevelShield:
                fighters[index] = target with { Characteristics = target.Characteristics.SetItem(FightCharacteristic.Shield, target.Characteristic(FightCharacteristic.Shield) + value) };
                break;
            // A move happens or not: one the mask only maybe selects, such as a Botte's push of another Roublard's bombs, moves no
            // one (9f4), where its half rounded to a whole cell.
            case EffectKind.Push when effect.IsCertain:
                Slide(map, fighters, casterIndex, index, cell, value, away: true, across: Across(level, effect.EffectId), harmless: effect.EffectId is HarmlessPush, from: exit, marks: marks);
                break;
            case EffectKind.Pull when effect.IsCertain:
                Slide(map, fighters, casterIndex, index, cell, value, away: false, across: Across(level, effect.EffectId), from: exit, marks: marks);
                break;

            // The references move the caster as the fighter reached would pull or push it (D3): towards it, stopping beside it,
            // or away from it, a caster stopped short taking a push's damage as it would push itself.
            case EffectKind.CasterPulled when effect.IsCertain && index != casterIndex && target.Cell is not Combatant.NoCell:
                Slide(map, fighters, index, casterIndex, target.Cell, value, away: false, marks: marks);
                break;
            case EffectKind.CasterPushed when effect.IsCertain && index != casterIndex && target.Cell is not Combatant.NoCell:
                Slide(map, fighters, index, casterIndex, target.Cell, value, away: true, itself: true, marks: marks);
                break;
            case EffectKind.Swap when target.IsAlive && fighters[casterIndex].Cell is not Combatant.NoCell:
                {
                    var from = fighters[casterIndex].Cell;

                    fighters[casterIndex] = fighters[casterIndex] with { Cell = target.Cell };
                    fighters[index] = target with { Cell = from };

                    break;
                }

            case EffectKind.Boost when effect.Action.Characteristic > 0:
                fighters[index] = Held(Changed(Stacked(target, level, effect, buffs, ref kept), effect.Action.Characteristic, value), level, effect, value, fighters[casterIndex].Id);
                Lasting(buffs, fighters[casterIndex], target, effect, effect.Action.Characteristic, value, level.SpellId);
                break;
            case EffectKind.Deboost when effect.Action.Characteristic > 0:
                fighters[index] = Held(Changed(Stacked(target, level, effect, buffs, ref kept), effect.Action.Characteristic, -value), level, effect, value, fighters[casterIndex].Id);
                Lasting(buffs, fighters[casterIndex], target, effect, effect.Action.Characteristic, -value, level.SpellId);
                break;
            case EffectKind.StateSet when !target.HasState(effect.Value.Min):
                fighters[index] = Held(target with { States = target.States.Add(effect.Value.Min) }, level, effect, effect.Value.Min, fighters[casterIndex].Id);
                Lasting(buffs, fighters[casterIndex], target, effect, 0, effect.Value.Min, level.SpellId);
                break;
            case EffectKind.StateRemoved when target.HasState(effect.Value.Min):
                fighters[index] = Unstated(target, effect.Value.Min, buffs, ref kept);
                break;
            case EffectKind.DispelSpell:
                fighters[index] = Dispelled(target, effect.Value.Min, buffs, ref kept);
                break;
            case EffectKind.SpellModifier when ModifierOf(level, effect.EffectId, effect.Value.Min) is { } modifier:
                fighters[index] = target with
                {
                    Modifiers = target.Modifiers.Add(modifier),
                    Buffs = effect.Duration is 0 ? target.Buffs : target.Buffs.Add(new HeldBuff(level.SpellId, effect.EffectId, modifier.SpellId, modifier.Value, fighters[casterIndex].Id)),
                };
                break;
            // A share is a factor, not an amount: one only maybe given is left out rather than halved.
            // Held by its spell, so that a dispel takes it back with the spell's other buffs (D496), even with no rounds of its own:
            // the pack's Saoul gives its share so, waiting for damage, and each swap to drunk added one more where Sobre's dispel
            // took none back (D503).
            case EffectKind.ReceivedDamageShare when effect.IsCertain && !effect.IsRandom && effect.Value.Min > 0:
                target = Stacked(target, level, effect, buffs, ref kept);
                fighters[index] = target with
                {
                    ReceivedDamageShares = target.ReceivedDamageShares.Add(effect.Value.Min),
                    Buffs = target.Buffs.Add(new HeldBuff(level.SpellId, effect.EffectId, effect.Value.Min, CasterId: fighters[casterIndex].Id)),
                };
                break;
            case EffectKind.ReceivedDamageReduction when effect.IsCertain && !effect.IsRandom:
                target = Stacked(target, level, effect, buffs, ref kept);
                fighters[index] = effect.Duration is 0
                    ? target with { ReceivedDamageReduction = target.ReceivedDamageReduction + EffectFormulas.Reduction(effect.Value.Min, target.Level) }
                    : target with
                    {
                        ReceivedDamageReduction = target.ReceivedDamageReduction + EffectFormulas.Reduction(effect.Value.Min, target.Level),
                        Buffs = target.Buffs.Add(new HeldBuff(level.SpellId, effect.EffectId, effect.Value.Min, effect.Value.Min, fighters[casterIndex].Id)),
                    };
                break;
            case EffectKind.Kill:
                fighters[index] = target with { Life = 0, IsAlive = false, Cell = Combatant.NoCell };
                break;
            case EffectKind.Carry when effect.IsCertain && index != casterIndex && fighters[casterIndex].Cell is not Combatant.NoCell && Carrying.CanBeCarried(fighters, target) && _rules.StatesLetCarry(target) && !Carrying.Carries(fighters, fighters[casterIndex].Id):
                (fighters[casterIndex], fighters[index]) = Carrying.Carry(fighters[casterIndex], target);
                break;
        }
    }

    private Combatant Stacked(Combatant target, in SpellLevel level, in ForeseenEffect effect, List<ImaginedBuff> buffs, ref ImmutableArray<ImaginedBuff> kept)
    {
        // Measured (D224): a mask cast again, of 1 stack, had the server end its earlier boosts before giving them anew.
        if (effect.Duration is 0 || level.MaxStack <= 0)
            return target;

        var count = 0;
        var oldest = -1;

        for (var index = 0; index < target.Buffs.Length; index++)
        {
            if (target.Buffs[index].SpellId == level.SpellId && target.Buffs[index].EffectId == effect.EffectId && count++ is 0)
                oldest = index;
        }

        if (count < level.MaxStack)
            return target;

        var held = target.Buffs[oldest];

        Forget(buffs, ref kept, target.Id, level.SpellId, effect.Action.Characteristic, effect.Action.Kind is EffectKind.Deboost ? -held.Value : held.Value);

        return Undone(target, held) with { Buffs = target.Buffs.RemoveAt(oldest) };
    }

    private Combatant Unstated(Combatant target, int state, List<ImaginedBuff> buffs, ref ImmutableArray<ImaginedBuff> kept)
    {
        Forget(buffs, ref kept, target.Id, 0, 0, state);

        return target with
        {
            States = target.States.Remove(state),
            Buffs = target.Buffs.RemoveAll(held => held.Value == state && _actions.Of(held.EffectId).Kind is EffectKind.StateSet),
        };
    }

    private Combatant Dispelled(Combatant target, int spellId, List<ImaginedBuff> buffs, ref ImmutableArray<ImaginedBuff> kept)
    {
        // Measured (D224): a Zobal's new mask dispels the old one's buffs, whose states and characteristics go with them.
        var dispelled = target;

        foreach (var held in target.Buffs)
        {
            if (held.SpellId == spellId)
                dispelled = Undone(dispelled, held);
        }

        foreach (var buff in buffs.Concat(kept).Where(buff => buff.FighterId == target.Id && buff.SpellId == spellId).ToList())
            Forget(buffs, ref kept, target.Id, spellId, buff.Characteristic, buff.Change);

        return ReferenceEquals(dispelled, target) ? target : dispelled with { Buffs = target.Buffs.RemoveAll(held => held.SpellId == spellId) };
    }

    private Combatant Undone(Combatant target, HeldBuff held)
    {
        var action = _actions.Of(held.EffectId);

        return action.Kind switch
        {
            EffectKind.Boost when action.Characteristic > 0 => Changed(target, action.Characteristic, -held.Value),
            EffectKind.Deboost when action.Characteristic > 0 => Changed(target, action.Characteristic, held.Value),
            EffectKind.StateSet when !target.Buffs.Any(other => other != held && other.Value == held.Value && _actions.Of(other.EffectId).Kind is EffectKind.StateSet) => target with { States = target.States.Remove(held.Value) },
            EffectKind.SpellModifier => target with { Modifiers = target.Modifiers.Remove(new SpellModifier((SpellModifierKind)held.EffectId, held.Value, held.Parameter)) },

            // A reduction names its points by its parameter, as the server's buff of 105 does.
            EffectKind.ReceivedDamageShare => target with { ReceivedDamageShares = target.ReceivedDamageShares.Remove(held.Value) },
            EffectKind.ReceivedDamageReduction => target with { ReceivedDamageReduction = Math.Max(0, target.ReceivedDamageReduction - EffectFormulas.Reduction(held.Parameter, target.Level)) },
            _ => target,
        };
    }

    private bool Across(in SpellLevel level, int effectId)
    {
        // Measured (9f4): a Bombarde's pushes along its line across the cast, and an Espingole's, went the way it was cast, from
        // the caster to the cell cast on, 6 of 6, wherever on the line the target stood.
        foreach (var effect in _spells.EffectsOf(level))
        {
            if (effect.EffectId == effectId)
                return effect.Zone.Shape is SpellZoneShape.PerpendicularLine or SpellZoneShape.DiagonalPerpendicularLine;
        }

        return false;
    }

    private void Slide(FightMap map, List<Combatant> fighters, int casterIndex, int index, int cell, int cells, bool away, bool upTo = false, bool across = false, bool harmless = false, int? from = null, bool itself = false, Ground? marks = null)
    {
        var target = fighters[index];
        var caster = fighters[casterIndex];

        // A cast through portals pushes and pulls from the portal it came out of, as the references move it (D468).
        var source = from ?? caster.Cell;

        if (!target.IsAlive || target.Cell is Combatant.NoCell || cells <= 0 || !_rules.CanBePushed(target))
            return;

        // Measured (9f3): the 2 pushes that met a bombs' wall stopped on its first cell; a bomb pushed went through.
        List<BombWallCell>? walls = null;

        if (_bombs.Any(fighters) && !_bombs.IsBomb(target, out _))
            _bombs.Walls(map, fighters, walls = []);

        // As the references slide a fighter (D3, D493): a trap stops it on its first cell, which triggers it.
        var traps = marks is null ? default : Glyphs.TrapCells(marks.Marks);

        var at = MapGeometry.PointOf(target.Cell);
        var origin = target.Cell == cell && source is not Combatant.NoCell ? MapGeometry.PointOf(source) : MapGeometry.PointOf(cell);
        var (x, y) = across && source is not Combatant.NoCell && source != cell
            ? (away ? Along(MapGeometry.PointOf(source), MapGeometry.PointOf(cell)) : Along(MapGeometry.PointOf(cell), MapGeometry.PointOf(source)))
            : away ? Along(origin, at) : Along(at, origin);

        if ((x, y) == (0, 0))
            return;

        // Measured (D289): a push moves its target as far as its cells, a step along a diagonal of the coordinates as far as
        // two, as the distance counts it: the 13 pushes of 2 cells along one moved a step, 3 of them with the next cell free,
        // none dealing push damage. A pull of a cell along one moved a step, 3 times. Such a step passes between two cells'
        // corners, which must both be free: the 17 that moved had both free, the 8 that did not one taken.
        var diagonal = x is not 0 && y is not 0;
        var step = (away || upTo) && diagonal ? 2 : 1;
        var used = 0;
        var blocked = false;
        var stopper = -1;
        var position = target.Cell;

        while (used + step <= cells)
        {
            var here = MapGeometry.PointOf(position);
            var next = new MapPoint(here.X + x, here.Y + y);

            // A pull stops beside the cell it pulls towards, a push to a cell on it; anything else stops it short.
            if (!MapGeometry.TryGetCell(next, out var nextCell) || !IsFree(map, fighters, nextCell) || (!away && !upTo && nextCell == cell)
                || (diagonal && !(IsFree(map, fighters, new MapPoint(here.X + x, here.Y)) && IsFree(map, fighters, new MapPoint(here.X, here.Y + y)))))
            {
                blocked = true;
                stopper = MapGeometry.TryGetCell(next, out var stopped) && map.IsWalkable(stopped) ? fighters.FindIndex(fighter => fighter.IsAlive && fighter.Cell == stopped) : -1;

                break;
            }

            position = nextCell;
            used += step;

            if ((walls is not null && walls.Exists(wall => wall.Cell == nextCell)) || traps.Contains(nextCell))
                break;
        }

        fighters[index] = target with { Cell = position };

        if (away && !harmless && blocked && walls?.Exists(wall => wall.Cell == position) is not true && !traps.Contains(position))
        {
            // Measured on the captures of 3.7.14.18: a caster its own cast moved away and stopped short took the push damage of
            // its own level and bonus, not those of the fighter it moved away from.
            var pusher = itself ? target : caster;

            fighters[index] = Hurt(fighters[index], EffectFormulas.PushDamage(cells - used, pusher, pusher.Level, target));

            // Measured on the 213 captures of 3.7.14.18 (D485): the fighter right behind took half the push damage the formula
            // gives against itself, 932 times in 1,012 on the caster's other side, 692 in 756 on its own; a push into an ally
            // struck it unforeseen.
            if (stopper >= 0 && stopper != index)
                fighters[stopper] = Hurt(fighters[stopper], EffectFormulas.PushDamage(cells - used, pusher, pusher.Level, fighters[stopper]) / 2);
        }
    }

    private void OnCell(FightMap map, List<Combatant> fighters, int casterIndex, in SpellLevel level, int cell, List<ImaginedBuff> buffs, ref ImmutableArray<ImaginedBuff> kept, Ground marks)
    {
        // Of summons drawn at random, such as a Xélor's 80 and 20 in a hundred, the likeliest alone comes (9f2).
        var drawn = 0f;

        foreach (var effect in _spells.EffectsOf(level))
        {
            if (_actions.Of(effect.EffectId).Kind is EffectKind.Summon)
                drawn = Math.Max(drawn, effect.Random);
        }

        foreach (var effect in _spells.EffectsOf(level))
        {
            var kind = _actions.Of(effect.EffectId).Kind;

            if (effect.Delay is not 0 || (effect.Properties & SpellEffectProperties.ForClientOnly) is not 0)
                continue;

            // Measured (D489): an effect on a free cell asks its caster's conditions still, Épilogue bringing no lance while one was out.
            if (_rules.MaskOf(effect).CasterAllows(fighters[casterIndex], fighters) is CriterionAnswer.False)
                continue;

            // Measured (9f3): a bomb cast on a fighter does not come, its caster casting the bomb's instant spell there instead.
            if (kind is EffectKind.Summon && !IsFree(map, fighters, cell) && _spells.TryGetBomb(effect.DiceNum, out var bomb)
                && _bombs.TryGetLevel(bomb.InstantSpellId, effect.DiceSide, out var instant))
            {
                Effects(map, fighters, casterIndex, instant, cell, 0, buffs, ref kept, marks, 1);

                continue;
            }

            if (!IsFree(map, fighters, cell))
                continue;

            if (kind is EffectKind.Summon && effect.Random < drawn)
                continue;

            if (kind is EffectKind.Teleport)
                fighters[casterIndex] = fighters[casterIndex] with { Cell = cell };
            else if (kind is EffectKind.PushToCell)
                PushedTo(map, fighters, casterIndex, cell, marks);
            else if (kind is EffectKind.Summon && Summoned(fighters, fighters[casterIndex], effect, cell) is ({ } summoned, var starting))
            {
                fighters.Add(summoned);

                // Measured (9f4): each bomb cast its grade's starting spell as it came, which gave its summoner a buff raising
                // its kind's spell by 1 AP while the bomb lived.
                if (starting is not MonsterGrade.NoStartingSpell && _spells.TryGetLevel(starting, out var start))
                    Effects(map, fighters, fighters.Count - 1, start, cell, 0, buffs, ref kept, marks, 1);
            }
        }
    }

    private void PushedTo(FightMap map, List<Combatant> fighters, int casterIndex, int cell, Ground marks)
    {
        // Measured (9f3): a Roublabot's Poussette, cast in line on a free cell, pushed the first fighter on that line to it.
        var caster = fighters[casterIndex];

        if (caster.Cell is Combatant.NoCell || caster.Cell == cell)
            return;

        var from = MapGeometry.PointOf(caster.Cell);
        var to = MapGeometry.PointOf(cell);
        var (x, y) = Towards(from, to);

        if (x is not 0 && y is not 0)
            return;

        for (var step = 1; step < MapGeometry.Distance(caster.Cell, cell); step++)
        {
            if (!MapGeometry.TryGetCell(new MapPoint(from.X + (x * step), from.Y + (y * step)), out var on))
                return;

            var index = fighters.FindIndex(fighter => fighter.IsAlive && fighter.Cell == on);

            if (index >= 0)
            {
                Slide(map, fighters, casterIndex, index, cell, MapGeometry.Distance(on, cell), away: false, upTo: true, marks: marks);

                return;
            }
        }
    }

    private (Combatant? Summon, int StartingLevelId) Summoned(List<Combatant> fighters, Combatant caster, in SpellEffect effect, int cell)
    {
        // Measured (D195): a summon's monster and grade are the effect's dice; its characteristics, its summoner's share (9f2).
        var monsterId = effect.DiceNum;

        if (!_monsters.TryGetMonster(monsterId, out var monster) || !_monsters.TryGetGrade(monsterId, Math.Clamp(effect.DiceSide, 1, Math.Max(1, (int)monster.GradeCount)), out var grade))
            return (null, MonsterGrade.NoStartingSpell);

        return (Summons.Of(caster, monster, grade, FirstImaginedSummon - fighters.Count, cell), grade.StartingSpellLevelId);
    }

    private SpellModifier? ModifierOf(in SpellLevel level, int effectId, int spellId)
    {
        // A spell modifier names the spell it changes by its first die and how much by its value, as the server gives it. A
        // level may hold one effect id for many spells, as the Forgelance's lance gives 13 their range (D489): the effect
        // foreseen names its spell by its roll, the first die.
        SpellModifier? first = null;

        foreach (var effect in _spells.EffectsOf(level))
        {
            if (effect.EffectId != effectId)
                continue;

            if (effect.DiceNum == spellId)
                return new SpellModifier((SpellModifierKind)effectId, effect.DiceNum, effect.Value);

            first ??= new SpellModifier((SpellModifierKind)effectId, effect.DiceNum, effect.Value);
        }

        return first;
    }

    private bool BringsLance(in SpellLevel level)
    {
        foreach (var effect in _spells.EffectsOf(level))
        {
            if (effect.DiceNum == ForgelanceLance.Monster && _actions.Of(effect.EffectId).Kind is EffectKind.Summon)
                return true;
        }

        return false;
    }

    private static ImmutableDictionary<long, double> StruckBySide(ImmutableDictionary<long, double> struck, ImmutableArray<Combatant> before, List<Combatant> after, Combatant caster)
    {
        // What a cast took from the caster's side but itself, a zone, a push into an ally or a bomb's explosion: measured on the
        // owner's group runs (D485), the characters' casts took 13,600 life from the other characters in 4,240 fights.
        for (var index = 0; index < before.Length; index++)
        {
            var was = before[index];

            if (!was.IsAlive || was.Team != caster.Team || was.Id == caster.Id)
                continue;

            var now = after[index];
            var lost = JudgeTurns.Effective(was) - (now.IsAlive ? JudgeTurns.Effective(now) : 0);

            if (lost > 0)
                struck = struck.SetItem(was.Id, struck.GetValueOrDefault(was.Id) + lost);
        }

        return struck;
    }

    private void Departed(List<Combatant> fighters, ImmutableArray<Combatant> before)
    {
        // Measured (9f4): as a bomb died, the server took back the buff it had given its summoner as it came.
        for (var index = 0; index < fighters.Count; index++)
        {
            var dead = fighters[index];

            if (dead.IsAlive || !before.Any(other => other.Id == dead.Id && other.IsAlive))
                continue;

            for (var other = 0; other < fighters.Count; other++)
            {
                var held = fighters[other];

                if (!held.IsAlive || !held.Buffs.Any(buff => buff.CasterId == dead.Id))
                    continue;

                foreach (var buff in held.Buffs.Where(buff => buff.CasterId == dead.Id))
                    held = Undone(held, buff);

                fighters[other] = held with { Buffs = held.Buffs.RemoveAll(buff => buff.CasterId == dead.Id) };
            }
        }
    }

    // The marks on the fight's cells as one action leaves them, the round telling when the marks it sets go.
    private sealed class Ground
    {
        private readonly ImmutableArray<CellMark> _before;
        private bool _changed;

        public Ground(ImmutableArray<CellMark> marks, int round)
        {
            _before = marks;
            Marks = [.. marks];
            Round = round;
        }

        public List<CellMark> Marks { get; }

        public int Round { get; }

        public ImmutableArray<CellMark> Result => _changed ? [.. Marks] : _before;

        public void Place(CellMark mark)
        {
            // A team keeps four portals, a fifth taking the oldest's place (D468); a rune takes the place of one on its cell, as
            // the references set it (D3, D493).
            if (mark.Kind is CellMarkKind.Portal)
            {
                var placed = Portals.Placed([.. Marks], mark);

                Marks.Clear();
                Marks.AddRange(placed);
            }
            else
            {
                if (mark.Kind is CellMarkKind.Rune)
                    Marks.RemoveAll(other => other.Kind is CellMarkKind.Rune && other.Centre == mark.Centre);

                Marks.Add(mark);
            }

            _changed = true;
        }

        public void Remove(CellMark mark)
        {
            _changed |= Marks.Remove(mark);
        }

        public void Replace(ImmutableArray<CellMark> marks)
        {
            Marks.Clear();
            Marks.AddRange(marks);
            _changed = true;
        }
    }
}
