using System.Collections.Concurrent;
using System.Collections.Frozen;
using System.Diagnostics.CodeAnalysis;
using D3B.Bot.Characters;

namespace D3B.Bot.Banks;

/// <summary>What each account's bank held of each item, as a bot last left it: one per host, which every bot shares (D615, D619).</summary>
/// <remarks>
/// <para>
/// A fight for items counts its goals in the bags and the bank. The bank is known only while it is open: each bot tells what it
/// held as it closes, whatever opened it, and that stands for it until a bot next leaves it, what changes it through no
/// connection D3B plays unseen in between. D3B's database keeps it from one run of the host to the next, so that a run whose
/// bags alone miss a goal visits the bank once only for an account no bot left the bank of yet.
/// </para>
/// <para>
/// The bank is the account's, not the character's. An account playing on two servers has two banks, which the bot cannot
/// tell apart, since it does not know the server: the last read stands for both.
/// </para>
/// </remarks>
public sealed class BankLedger
{
    private readonly ConcurrentDictionary<long, KnownBank> _banks = new();

    /// <summary>Raised when a bot read an account's bank, with the account: <see cref="TryGet"/> says what it held.</summary>
    /// <remarks>Raised on the bot's thread: a handler must not wait.</remarks>
    public event Action<long>? Read;

    /// <summary>Remembers what an account's bank holds, as a bot read it while open.</summary>
    /// <param name="accountId">The account.</param>
    /// <param name="storage">The bank, open.</param>
    /// <param name="at">When, by the bot's clock.</param>
    public void Seen(long accountId, OpenStorage storage, DateTimeOffset at)
    {
        ArgumentNullException.ThrowIfNull(storage);

        var items = new Dictionary<int, long>();

        foreach (var stack in storage.Stacks.Values)
            items[stack.ItemId] = items.GetValueOrDefault(stack.ItemId) + stack.Quantity;

        _banks[accountId] = new KnownBank(items.ToFrozenDictionary(), at);
        Read?.Invoke(accountId);
    }

    /// <summary>Takes back what an account's bank held, such as what the database kept, without raising <see cref="Read"/>, unless a bot read it since.</summary>
    /// <param name="accountId">The account.</param>
    /// <param name="items">How many of each item it held.</param>
    /// <param name="at">When a bot read it.</param>
    public void Remember(long accountId, IReadOnlyDictionary<int, long> items, DateTimeOffset at)
    {
        ArgumentNullException.ThrowIfNull(items);

        _banks.TryAdd(accountId, new KnownBank(items.ToFrozenDictionary(), at));
    }

    /// <summary>Finds what an account's bank held when last read.</summary>
    /// <param name="accountId">The account.</param>
    /// <param name="bank">What it held, when a bot read it.</param>
    /// <returns>Whether a bot of the host, in this run or an earlier one, read it.</returns>
    public bool TryGet(long accountId, [NotNullWhen(true)] out KnownBank? bank)
    {
        return _banks.TryGetValue(accountId, out bank);
    }
}
