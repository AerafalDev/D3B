using System.Collections.Frozen;
using MemoryPack;

namespace D3B.Data.Monsters;

/// <summary>The items the monsters drop, and the conditions they drop under, in the pack since format 18 (D616).</summary>
/// <remarks>
/// The drops are sorted by monster then item and found by binary search, an item a monster lists under two conditions
/// twice; an item's drops are indexed once, when first asked for. A condition is kept as the client writes it, answered by
/// the bot that reads it (D615). The global drops are left out. Loaded once and shared: nothing in it changes.
/// </remarks>
[MemoryPackable]
public sealed partial class DropCatalog
{
    /// <summary>The name of the pack entry holding the catalog.</summary>
    public const string EntryName = "monsters/drops";

    private FrozenDictionary<int, MonsterDrop[]>? _byItem;

    /// <summary>Gets the drops, in ascending order of monster, then of item.</summary>
    public ReadOnlyMemory<MonsterDrop> Drops { get; }

    /// <summary>Gets the chances in percent, each drop's grades in a row from its <see cref="MonsterDrop.FirstChance"/>.</summary>
    public ReadOnlyMemory<float> Chances { get; }

    /// <summary>Gets the conditions' texts, the first empty: that of a drop under none.</summary>
    public ReadOnlyMemory<string> Criteria { get; }

    /// <summary>Initializes a new instance of the <see cref="DropCatalog"/> class.</summary>
    /// <param name="drops">The drops, in ascending order of monster, then of item; an item a monster lists twice, twice.</param>
    /// <param name="chances">The chances, each drop's in a row.</param>
    /// <param name="criteria">The conditions' texts, the first empty, each drop naming one.</param>
    /// <exception cref="ArgumentException">
    /// The drops are out of order, a drop names chances or a text there are not, or the first text is not empty.
    /// </exception>
    [MemoryPackConstructor]
    public DropCatalog(ReadOnlyMemory<MonsterDrop> drops, ReadOnlyMemory<float> chances, ReadOnlyMemory<string> criteria)
    {
        if (criteria.Length is 0 || criteria.Span[0].Length is not 0)
            throw new ArgumentException("The first condition is a drop's under none, an empty text.", nameof(criteria));

        var span = drops.Span;

        for (var i = 0; i < span.Length; i++)
        {
            var drop = span[i];

            // Measured on 3.7.14.18 and 3.8.2.5: a monster may list an item more than once, each under its own condition and chance.
            if (i > 0 && (drop.MonsterId, drop.ItemId).CompareTo((span[i - 1].MonsterId, span[i - 1].ItemId)) < 0)
                throw new ArgumentException($"The drops are not in ascending order of monster, then item: monster {drop.MonsterId}'s item {drop.ItemId} follows monster {span[i - 1].MonsterId}'s item {span[i - 1].ItemId}.", nameof(drops));

            if (drop.Criterion < 0 || drop.Criterion >= criteria.Length)
                throw new ArgumentException($"Monster {drop.MonsterId}'s drop of item {drop.ItemId} names condition {drop.Criterion}, of {criteria.Length}.", nameof(drops));

            if (drop.FirstChance < 0 || drop.FirstChance + drop.ChanceCount > chances.Length)
                throw new ArgumentException($"Monster {drop.MonsterId}'s drop of item {drop.ItemId} names chances {drop.FirstChance} to {drop.FirstChance + drop.ChanceCount}, of {chances.Length}.", nameof(drops));
        }

        Drops = drops;
        Chances = chances;
        Criteria = criteria;
    }

    /// <summary>Lays out drops given with their chances.</summary>
    /// <param name="drops">The drops, in ascending order of monster, then of item: each its monster, item, chance at each grade and condition.</param>
    /// <param name="criteria">The conditions' texts, the first empty, each drop naming one.</param>
    /// <returns>The catalog.</returns>
    /// <exception cref="ArgumentException">
    /// The drops are out of order, a drop lists more than 255 chances or names a text there is not, or the first text is not empty.
    /// </exception>
    public static DropCatalog Of(IReadOnlyList<(int MonsterId, int ItemId, float[] Chances, int Criterion)> drops, ReadOnlyMemory<string> criteria)
    {
        ArgumentNullException.ThrowIfNull(drops);

        var laid = new MonsterDrop[drops.Count];
        var chances = new List<float>();

        for (var i = 0; i < drops.Count; i++)
        {
            var (monsterId, itemId, itemChances, criterion) = drops[i];

            if (itemChances.Length > byte.MaxValue)
                throw new ArgumentException($"Monster {monsterId}'s drop of item {itemId} lists {itemChances.Length} chances, more than {byte.MaxValue}.", nameof(drops));

            laid[i] = new MonsterDrop { MonsterId = monsterId, ItemId = itemId, FirstChance = chances.Count, ChanceCount = (byte)itemChances.Length, Criterion = criterion };
            chances.AddRange(itemChances);
        }

        return new DropCatalog(laid, chances.ToArray(), criteria);
    }

    /// <summary>Gets what a monster drops.</summary>
    /// <param name="monsterId">The monster.</param>
    /// <returns>Its drops, by item; none for a monster that drops nothing.</returns>
    public ReadOnlySpan<MonsterDrop> DropsOf(int monsterId)
    {
        var drops = Drops.Span;
        int low = 0, high = drops.Length;

        // The first drop of the monster: its drops follow one another.
        while (low < high)
        {
            var middle = (low + high) >>> 1;

            if (drops[middle].MonsterId < monsterId)
                low = middle + 1;
            else
                high = middle;
        }

        var end = low;

        while (end < drops.Length && drops[end].MonsterId == monsterId)
            end++;

        return drops[low..end];
    }

    /// <summary>Gets the drops of an item, by the monsters that drop it.</summary>
    /// <param name="itemId">The item.</param>
    /// <returns>Its drops, by monster; none for an item no monster drops.</returns>
    public IReadOnlyList<MonsterDrop> DropsOfItem(int itemId)
    {
        var byItem = _byItem ??= Drops.ToArray().GroupBy(drop => drop.ItemId).ToFrozenDictionary(group => group.Key, group => group.ToArray());

        return byItem.TryGetValue(itemId, out var drops) ? drops : [];
    }

    /// <summary>Gets a drop's chance at a grade.</summary>
    /// <param name="drop">A drop of the catalog.</param>
    /// <param name="grade">The monster's grade, from 1.</param>
    /// <returns>The chance in percent; 0 at a grade the client lists none for.</returns>
    public float ChanceAt(in MonsterDrop drop, int grade)
    {
        return grade >= 1 && grade <= drop.ChanceCount ? Chances.Span[drop.FirstChance + grade - 1] : 0;
    }

    /// <summary>Gets a drop's mean chance over its monster's grades, met as often as each other.</summary>
    /// <param name="drop">A drop of the catalog.</param>
    /// <param name="grades">How many grades the monster has.</param>
    /// <returns>The mean chance in percent, a grade the client lists none for counting 0; 0 for a monster of no grade.</returns>
    public float MeanChance(in MonsterDrop drop, int grades)
    {
        if (grades <= 0)
            return 0;

        var sum = 0f;

        for (var grade = 1; grade <= grades; grade++)
            sum += ChanceAt(drop, grade);

        return sum / grades;
    }

    /// <summary>Gets the condition a drop is under.</summary>
    /// <param name="drop">A drop of the catalog.</param>
    /// <returns>Its text, as the client writes it; <see langword="null"/> for a drop under none.</returns>
    public string? CriterionOf(in MonsterDrop drop)
    {
        return drop.Criterion is MonsterDrop.NoCriterion ? null : Criteria.Span[drop.Criterion];
    }
}
