using D3B.Bot.Banks;
using D3B.Bot.Characters;
using D3B.Bot.Settings;

namespace D3B.Bot.Fighting;

/// <summary>How far a fight for items is from its goals: what the character holds of each goal's item, in its bags and its bank (D615).</summary>
public static class FightGoals
{
    /// <summary>Gets how many of an item the character holds: every stack it carries, worn or not, and what its bank held when last read.</summary>
    /// <param name="itemId">The item.</param>
    /// <param name="state">The character's state.</param>
    /// <param name="bank">What its account's bank held when last read; none, the bags alone.</param>
    /// <returns>How many.</returns>
    public static long Held(int itemId, CharacterState state, KnownBank? bank)
    {
        ArgumentNullException.ThrowIfNull(state);

        var held = bank?.Items.GetValueOrDefault(itemId) ?? 0;

        foreach (var stack in state.Inventory.Values)
        {
            if (stack.ItemId == itemId)
                held += stack.Quantity;
        }

        return held;
    }

    /// <summary>Gets how many of each goal's item the character still lacks.</summary>
    /// <param name="goals">The goals.</param>
    /// <param name="state">The character's state.</param>
    /// <param name="bank">What its account's bank held when last read; none, the bags alone.</param>
    /// <returns>By item, what each goal lacks; 0 for a goal met.</returns>
    public static Dictionary<int, int> Lacking(IReadOnlyList<ItemAmount> goals, CharacterState state, KnownBank? bank)
    {
        ArgumentNullException.ThrowIfNull(goals);

        var lacking = new Dictionary<int, int>();

        foreach (var goal in goals)
            lacking[goal.ItemId] = (int)Math.Max(0, goal.Amount - Held(goal.ItemId, state, bank));

        return lacking;
    }
}
