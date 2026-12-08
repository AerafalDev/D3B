using System.Text.Json;
using System.Threading.Channels;
using D3B.Bot.Banks;
using Microsoft.EntityFrameworkCore;
using Microsoft.Extensions.Hosting;
using Microsoft.Extensions.Logging;

namespace D3B.Storage.Banks;

/// <summary>Keeps what each account's bank held when a bot last read it, so that the next run's fight for items does not visit it again to count its goals (D613).</summary>
/// <remarks>
/// As the sightings' recorder does (D584): read back before the host starts, a bank read queued on the bot's thread and
/// written by the recorder's own loop with what the host knows of it then. A write that fails is logged, and the bots go on
/// knowing the bank until the host stops.
/// </remarks>
internal sealed class BankRecorder : BackgroundService
{
    private readonly IDbContextFactory<StorageContext> _contexts;
    private readonly BankLedger _ledger;
    private readonly ILogger<BankRecorder> _log;
    private readonly Channel<(long AccountId, TaskCompletionSource? Written)> _queue = Channel.CreateUnbounded<(long, TaskCompletionSource?)>(new UnboundedChannelOptions { SingleReader = true });

    public BankRecorder(IDbContextFactory<StorageContext> contexts, BankLedger ledger, ILogger<BankRecorder> log)
    {
        _contexts = contexts;
        _ledger = ledger;
        _log = log;
        _ledger.Read += OnRead;
    }

    /// <summary>Takes back what the database kept.</summary>
    /// <param name="cancellationToken">Stops the read.</param>
    /// <returns>How many banks.</returns>
    public async Task<int> LoadAsync(CancellationToken cancellationToken)
    {
        var context = await _contexts.CreateDbContextAsync(cancellationToken).ConfigureAwait(false);

        await using (context.ConfigureAwait(false))
        {
            var banks = await context.Banks.AsNoTracking().ToListAsync(cancellationToken).ConfigureAwait(false);

            foreach (var bank in banks)
            {
                if (JsonSerializer.Deserialize<Dictionary<int, long>>(bank.Items) is { } items)
                    _ledger.Remember(bank.AccountId, items, bank.ReadAt);
            }

            return banks.Count;
        }
    }

    /// <summary>Waits until every bank read so far is written.</summary>
    /// <returns>A task that completes once written, or failed and logged.</returns>
    internal async Task WrittenAsync()
    {
        var written = new TaskCompletionSource(TaskCreationOptions.RunContinuationsAsynchronously);

        _queue.Writer.TryWrite((0, written));

        await written.Task.ConfigureAwait(false);
    }

    public override void Dispose()
    {
        _ledger.Read -= OnRead;
        base.Dispose();
    }

    protected override async Task ExecuteAsync(CancellationToken stoppingToken)
    {
        var batch = new HashSet<long>();
        var waiting = new List<TaskCompletionSource>();

        while (await _queue.Reader.WaitToReadAsync(stoppingToken).ConfigureAwait(false))
        {
            while (_queue.Reader.TryRead(out var item))
            {
                if (item.Written is { } written)
                    waiting.Add(written);
                else
                    batch.Add(item.AccountId);
            }

            try
            {
                if (batch.Count > 0)
                    await WriteAsync(batch, stoppingToken).ConfigureAwait(false);
            }
            catch (Exception exception) when (exception is not OperationCanceledException)
            {
                StorageLog.BanksFailed(_log, exception);
            }

            batch.Clear();

            foreach (var written in waiting)
                written.SetResult();

            waiting.Clear();
        }
    }

    private void OnRead(long accountId)
    {
        _queue.Writer.TryWrite((accountId, null));
    }

    private async Task WriteAsync(HashSet<long> batch, CancellationToken cancellationToken)
    {
        var context = await _contexts.CreateDbContextAsync(cancellationToken).ConfigureAwait(false);

        await using (context.ConfigureAwait(false))
        {
            var known = await context.Banks.Where(bank => batch.Contains(bank.AccountId)).ToDictionaryAsync(bank => bank.AccountId, cancellationToken).ConfigureAwait(false);

            foreach (var accountId in batch)
            {
                if (!_ledger.TryGet(accountId, out var bank))
                    continue;

                if (!known.TryGetValue(accountId, out var kept))
                    context.Banks.Add(kept = new KeptBank { AccountId = accountId });

                kept.Items = JsonSerializer.Serialize(bank.Items.OrderBy(pair => pair.Key).ToDictionary());
                kept.ReadAt = bank.At;
            }

            await context.SaveChangesAsync(cancellationToken).ConfigureAwait(false);
        }
    }
}
