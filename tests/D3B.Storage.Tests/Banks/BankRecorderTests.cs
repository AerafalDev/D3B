using System.Collections.Immutable;
using D3B.Bot.Banks;
using D3B.Bot.Characters;
using D3B.Data.Tests;
using D3B.Storage.Banks;
using Microsoft.Extensions.DependencyInjection;

namespace D3B.Storage.Tests.Banks;

public sealed class BankRecorderTests : IDisposable
{
    private readonly TemporaryDirectory _directory = new();

    public void Dispose()
    {
        _directory.Dispose();
    }

    private static OpenStorage Holding(params (int ItemId, int Quantity)[] stacks)
    {
        return new OpenStorage(0) { Stacks = stacks.Select((stack, uid) => new StorageItem(uid, stack.ItemId, stack.Quantity)).ToImmutableSortedDictionary(stack => stack.Uid, stack => stack) };
    }

    [Fact]
    public async Task WhatEachAccountsBankHeldWhenLastReadIsKnownFromTheNextRunsStart()
    {
        var path = _directory.Combine("d3b.db");
        var start = new DateTimeOffset(2026, 12, 3, 21, 0, 0, TimeSpan.Zero);

        await using (var first = await new TestStorage(path).StartedAsync())
        {
            var ledger = first.Services.GetRequiredService<BankLedger>();

            ledger.Seen(7, Holding((303, 4), (303, 3), (468, 1)), start);
            ledger.Seen(8, Holding(), start);
            await first.Services.GetRequiredService<BankRecorder>().WrittenAsync();

            // Read again: the last read stands.
            ledger.Seen(7, Holding((303, 10)), start.AddMinutes(5));
            await first.Services.GetRequiredService<BankRecorder>().WrittenAsync();
        }

        await using var next = await new TestStorage(path).StartedAsync();
        var known = next.Services.GetRequiredService<BankLedger>();

        Assert.True(known.TryGet(7, out var mine));
        Assert.Equal(new Dictionary<int, long> { [303] = 10 }, mine.Items);
        Assert.Equal(start.AddMinutes(5), mine.At);
        Assert.True(known.TryGet(8, out var empty));
        Assert.Empty(empty.Items);
        Assert.Contains(next.Log.GetSnapshot(), record => record.Message.Contains(", 2 banks", StringComparison.Ordinal));
    }
}
