namespace D3B.Bot.Settings;

/// <summary>An item of the game and an amount of it, such as a goal of a fight for items (D605).</summary>
public readonly record struct ItemAmount
{
    /// <summary>Gets the item, by its id.</summary>
    public int ItemId { get; init; }

    /// <summary>Gets the amount.</summary>
    public int Amount { get; init; }

    /// <summary>Initializes a new instance of the <see cref="ItemAmount"/> struct.</summary>
    /// <param name="itemId">The item, by its id.</param>
    /// <param name="amount">The amount.</param>
    public ItemAmount(int itemId, int amount)
    {
        ItemId = itemId;
        Amount = amount;
    }
}
