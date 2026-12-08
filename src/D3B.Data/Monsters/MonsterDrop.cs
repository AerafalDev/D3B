using System.Runtime.InteropServices;

namespace D3B.Data.Monsters;

/// <summary>An item a monster drops, from the client's <c>MonstersDataRoot</c>: its chance at each of the monster's grades, and the condition it drops under (D616).</summary>
/// <remarks>
/// <para>
/// A chance is a percent. Client 3.8.2.5 lists one per grade, for monsters of 1 to 20 grades, and on 772 of 13,899 drops more
/// than the monster has; its least and greatest chance and their grades only repeat that list. The chances are kept in
/// <see cref="DropCatalog.Chances"/>, read through <see cref="DropCatalog.ChanceAt"/>. The client's <c>count</c>, its
/// coefficients by server type and its flags on bonuses are left out.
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

    /// <summary>Gets the index of its chance at grade 1 in <see cref="DropCatalog.Chances"/>.</summary>
    public int FirstChance { get; init; }

    /// <summary>Gets how many grades the client lists a chance for, the next ones following the first.</summary>
    public byte ChanceCount { get; init; }

    /// <summary>Gets the index of its condition's text in <see cref="DropCatalog.Criteria"/>, or <see cref="NoCriterion"/>.</summary>
    public int Criterion { get; init; }
}
