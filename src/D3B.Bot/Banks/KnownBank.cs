using System.Collections.Frozen;

namespace D3B.Bot.Banks;

/// <summary>What an account's bank held when a bot last read it (D605).</summary>
/// <param name="Items">How many of each item, by item.</param>
/// <param name="At">When.</param>
public sealed record KnownBank(FrozenDictionary<int, long> Items, DateTimeOffset At);
