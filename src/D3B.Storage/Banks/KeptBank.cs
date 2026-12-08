namespace D3B.Storage.Banks;

/// <summary>What an account's bank held when a bot last read it, which a fight for items counts its goals in (D613).</summary>
public sealed class KeptBank
{
    /// <summary>Gets the account.</summary>
    public long AccountId { get; init; }

    /// <summary>Gets or sets how many of each item it held, as a JSON object from the item's id to its count.</summary>
    public string Items { get; set; } = "{}";

    /// <summary>Gets or sets when a bot read it.</summary>
    public DateTimeOffset ReadAt { get; set; }
}
