using System.Runtime.InteropServices;

namespace D3B.Data.Monsters;

/// <summary>An item a monster drops, from the client's <c>MonstersDataRoot</c>: its chance at each of the monster's grades, and the condition it drops under (D608).</summary>
/// <remarks>
/// <para>
/// A chance is a percent, measured on 3.7.14.18: 100 on a quarter of the drops, 1 on a tenth, 0 on 707; a monster has at most
/// five grades. The client's <c>count</c>, its coefficients by server type and its flags on bonuses are left out.
/// </para>
/// <para>Unmanaged and packed, as <see cref="MonsterGrade"/>.</para>
/// </remarks>
[StructLayout(LayoutKind.Sequential, Pack = 1)]
public readonly struct MonsterDrop
{
    /// <summary>The <see cref="Criterion"/> of a drop under no condition: the first text of <see cref="DropCatalog.Criteria"/>, empty.</summary>
    public const int NoCriterion = 0;

    /// <summary>Gets the monster that drops it.</summary>
    public int MonsterId { get; init; }

    /// <summary>Gets the item dropped.</summary>
    public int ItemId { get; init; }

    /// <summary>Gets the chance at grade 1, in percent.</summary>
    public float Grade1 { get; init; }

    /// <summary>Gets the chance at grade 2, in percent.</summary>
    public float Grade2 { get; init; }

    /// <summary>Gets the chance at grade 3, in percent.</summary>
    public float Grade3 { get; init; }

    /// <summary>Gets the chance at grade 4, in percent.</summary>
    public float Grade4 { get; init; }

    /// <summary>Gets the chance at grade 5, in percent.</summary>
    public float Grade5 { get; init; }

    /// <summary>Gets the index of its condition's text in <see cref="DropCatalog.Criteria"/>, or <see cref="NoCriterion"/>.</summary>
    public int Criterion { get; init; }

    /// <summary>Gets the chance at a grade.</summary>
    /// <param name="grade">The monster's grade, from 1.</param>
    /// <returns>The chance in percent; 0 at a grade the client lists none for.</returns>
    public float ChanceAt(int grade)
    {
        return grade switch
        {
            1 => Grade1,
            2 => Grade2,
            3 => Grade3,
            4 => Grade4,
            5 => Grade5,
            _ => 0,
        };
    }

    /// <summary>Gets the mean chance over a monster's grades, met as often as each other.</summary>
    /// <param name="grades">How many grades the monster has.</param>
    /// <returns>The mean chance in percent; 0 for a monster of no grade.</returns>
    public float MeanChance(int grades)
    {
        var count = Math.Clamp(grades, 0, 5);
        var sum = 0f;

        for (var grade = 1; grade <= count; grade++)
            sum += ChanceAt(grade);

        return count is 0 ? 0 : sum / count;
    }
}
