using System.Collections.Immutable;
using D3B.Bot.Activities;
using D3B.Bot.Characters;
using D3B.Bot.Fights;
using D3B.Bot.Journal;
using D3B.Bot.Localization;
using D3B.Bot.Runtime;
using D3B.Engine.World;

namespace D3B.Studio.Behaviors;

/// <summary>The one activity that runs any behavior: each step, the leaf chosen from the state, then a step of it played (D297).</summary>
/// <remarks>
/// <para>
/// The choice is made again at each step's end. A leaf played to its end and chosen again ends the run, done, unless it
/// repeats; when no state holds, the run waits, a few seconds at a time, for the state, a variable or the time to choose
/// one, as a planning's hours will (D298). On the bot's loop (<see cref="Watch"/>), the
/// events start their rules, and a state marked urgent that comes to hold cuts the step running, as an interruption does (D9).
/// </para>
/// <para>
/// An activity's node delegates to today's activity (D297): while one plays, the behavior speaks for it, its report,
/// statistics, fullness and unloading, interruptions and fights. Out of one, a fight is the AI's, which plays every turn
/// (D301), and an interruption resumes.
/// </para>
/// </remarks>
internal sealed class BehaviorActivity : BotActivity, IDisposable, IBehaviorControl
{
    private static readonly TimeSpan _idleAtMost = TimeSpan.FromSeconds(5);

    private readonly CompiledBehavior _behavior;
    private readonly string _name;
    private readonly IServiceProvider _services;
    private readonly CharacterVariables _characters;
    private readonly SharedVariables _shared;
    private readonly Lock _attaching = new();
    private readonly ImmutableArray<OutlineState> _always;
    private readonly ImmutableArray<OutlineState> _states;

    // What the trace last said of each threshold, which only the bot's loop reads and writes.
    private readonly Dictionary<ActivityWatch, bool> _weighed = [];
    private volatile BotActor? _bot;
    private volatile BehaviorVariables? _variables;
    private volatile StateVisit? _visit;
    private volatile CancellationTokenSource? _cut;
    private volatile bool _idle;
    private volatile bool _stopping;
    private volatile bool _halt;
    private bool _entered;
    private DateTimeOffset _started;

    // Only the bot's loop reads and writes it.
    private BehaviorView? _seen;

    /// <inheritdoc/>
    public override string Name => _name;

    /// <inheritdoc/>
    public override ActivityReport? Report => _visit is { } visit
        ? visit.Current?.Report ?? new ActivityReport { Doing = GameText.Of(BehaviorTexts.Text("Doing"), GameTextValue.Of(visit.State.Name)), Progress = ProgressOf(visit) }
        : null;

    /// <inheritdoc/>
    public override ActivityStatistics? Statistics => _visit?.Current?.Statistics;

    /// <inheritdoc/>
    public override ImmutableArray<ActivityWatch> Watches => _visit?.Current?.Watches ?? [];

    /// <inheritdoc/>
    public override BehaviorOutline? Outline => new(_always, _states, _visit?.State.Id);

    /// <inheritdoc/>
    public override int TeleportChanges => _visit?.Current?.TeleportChanges ?? 1;

    /// <inheritdoc/>
    public override bool UsesTeleports => _visit?.Current?.UsesTeleports ?? true;

    /// <inheritdoc/>
    public override bool BanksByTeleport => _visit?.Current?.BanksByTeleport ?? true;

    /// <inheritdoc/>
    public override bool DepositsAll => _visit?.Current?.DepositsAll ?? false;

    /// <inheritdoc/>
    public override bool FightsItsFights => _visit?.Current?.FightsItsFights ?? true;

    /// <inheritdoc/>
    /// <remarks>The step playing's; out of an activity's node, the client's, for a behavior has no setting of its own.</remarks>
    public override ChallengeReward ChallengeReward => _visit?.Current?.ChallengeReward ?? ChallengeReward.Client;

    /// <inheritdoc/>
    /// <remarks>The step playing's; out of an activity's node, none, for a behavior has no setting of its own.</remarks>
    public override ChallengePlay Challenges => _visit?.Current?.Challenges ?? ChallengePlay.None;

    /// <inheritdoc/>
    public override IReadOnlyList<int> MountRaces => _visit?.Current?.MountRaces ?? [];

    /// <inheritdoc/>
    public override bool CapturesSouls => _visit?.Current?.CapturesSouls ?? false;

    /// <inheritdoc/>
    public override bool FightsAsMule => _visit?.Current?.FightsAsMule ?? false;

    /// <inheritdoc/>
    /// <remarks>
    /// The step playing's: measured on the owner's four harvesters of 25 November, a profile's harvest whose unloading failed was
    /// never restarted, the behavior answering no for every activity, and each idled until the server closed its connection (D519).
    /// </remarks>
    public override bool RestartsAfterFailure => _visit?.Current?.RestartsAfterFailure ?? false;

    /// <inheritdoc/>
    public override DateTimeOffset? WaitingUntil => _visit?.Current?.WaitingUntil;

    /// <inheritdoc/>
    public override int? DungeonInside => _visit?.Current?.DungeonInside;

    /// <inheritdoc/>
    public override bool BanksTheGroup => _visit?.Current?.BanksTheGroup ?? false;

    /// <summary>Gets the activity an activity's node plays now, which the behavior speaks for, if one does.</summary>
    internal BotActivity? Playing => _visit?.Current;

    public BehaviorActivity(CompiledBehavior behavior, string name, IServiceProvider services, CharacterVariables characters, SharedVariables shared)
    {
        _behavior = behavior;
        _name = name;
        _services = services;
        _characters = characters;
        _shared = shared;
        _always = Outlined(behavior.Always);
        _states = Outlined(behavior.States);
    }

    private static ActivityProgress? ProgressOf(StateVisit visit)
    {
        return visit.Place is var (step, total)
            ? new ActivityProgress(GameText.Of(BehaviorTexts.Text("ListStep"), GameTextValue.Number(step + 1), GameTextValue.Number(total)), step, total)
            : null;
    }

    private static ImmutableArray<OutlineState> Outlined(ImmutableArray<CompiledState> states)
    {
        var outlined = ImmutableArray.CreateBuilder<OutlineState>();

        void Add(ImmutableArray<CompiledState> level, int depth)
        {
            foreach (var state in level)
            {
                outlined.Add(new OutlineState(state.Id, NameOf(state), depth, state.IsUrgent));
                Add(state.States, depth + 1);
            }
        }

        Add(states, 0);

        return outlined.ToImmutable();
    }

    private static string NameOf(CompiledState state)
    {
        return state.Name.Length > 0 ? state.Name : state.Id;
    }

    /// <summary>Tells whether a threshold an activity watches holds for the character as it is; unknown without its gauge.</summary>
    internal static bool? Holds(ActivityWatch watch, CharacterState state)
    {
        return watch.Gauge switch
        {
            WatchedGauge.Pods when state.MaxWeight > 0 => state.Weight * 100L >= (long)watch.Threshold * state.MaxWeight,
            WatchedGauge.Life when state is { Life: { } life, MaxLife: > 0 } => life * 100L <= (long)watch.Threshold * state.MaxLife.Value,
            _ => null,
        };
    }

    /// <inheritdoc/>
    public override async Task<bool> StepAsync(BotContext context, CancellationToken cancellationToken)
    {
        ArgumentNullException.ThrowIfNull(context);

        var bot = context.Actor;

        Attach(bot);

        if (_stopping)
            return false;

        _halt = false;

        var leaf = _behavior.Choose(Evaluate(bot, bot.State));

        if (!_entered || leaf != _visit?.State)
            Enter(leaf, bot);

        // Played to its end and chosen again: the behavior is done, as StateTree's is, rather than wait on a state nothing changes.
        if (_visit is { IsFinished: true } finished && !finished.CanPlayAgain(Evaluate(bot, bot.State)))
            return false;

        using var cut = CancellationTokenSource.CreateLinkedTokenSource(cancellationToken);

        _cut = cut;

        try
        {
            if (_visit is not { } visit)
            {
                _idle = true;
                await context.WaitUntilAsync(state => _behavior.Choose(Evaluate(bot, state)) != leaf, _idleAtMost, cut.Token).ConfigureAwait(false);
            }
            else
            {
                if (visit.IsFinished)
                    visit.Restart();

                await visit.StepAsync(context, () => Evaluate(bot, bot.State), this, () => _halt || _stopping, step => TracePlayed(bot, step), cut.Token).ConfigureAwait(false);
            }
        }
        catch (OperationCanceledException) when (cut.IsCancellationRequested && !cancellationToken.IsCancellationRequested)
        {
            TraceCut(bot, TraceOutcome.Interrupted);

            // An urgent state, a variable set, a pause or the run's stop cut the step: what it left open is settled first.
            await Recovery.SettleAsync(context, cancellationToken).ConfigureAwait(false);
        }
        catch (OperationCanceledException)
        {
            // The bot's interruption, a fight or the player's hand, cut it: the activity resumes it once settled.
            TraceCut(bot, TraceOutcome.Interrupted);

            throw;
        }
        catch (Exception) when (TraceCut(bot, TraceOutcome.Failed))
        {
            throw;
        }
        finally
        {
            _cut = null;
            _idle = false;
        }

        return !_stopping;
    }

    /// <inheritdoc/>
    public override WorldPathRules JourneyRules(WorldPathRules rules, CharacterState state)
    {
        ArgumentNullException.ThrowIfNull(rules);
        ArgumentNullException.ThrowIfNull(state);

        return _visit?.Current?.JourneyRules(rules, state) ?? rules;
    }

    /// <inheritdoc/>
    public override bool IsFull(CharacterState state)
    {
        ArgumentNullException.ThrowIfNull(state);

        return _visit?.Current?.IsFull(state) ?? false;
    }

    /// <inheritdoc/>
    public override bool Deposits(InventoryItem stack)
    {
        ArgumentNullException.ThrowIfNull(stack);

        return _visit?.Current?.Deposits(stack) ?? false;
    }

    /// <inheritdoc/>
    public override bool Keeps(InventoryItem stack)
    {
        ArgumentNullException.ThrowIfNull(stack);

        return _visit?.Current?.Keeps(stack) ?? false;
    }

    /// <inheritdoc/>
    public override Task<bool> UnloadAsync(BotContext context, CancellationToken cancellationToken)
    {
        return _visit?.Current?.UnloadAsync(context, cancellationToken) ?? base.UnloadAsync(context, cancellationToken);
    }

    /// <inheritdoc/>
    public override void OnGroupUnloaded()
    {
        _visit?.Current?.OnGroupUnloaded();
    }

    /// <inheritdoc/>
    public override void OnBankRead(BotContext context, OpenStorage bank)
    {
        _visit?.Current?.OnBankRead(context, bank);
    }

    /// <inheritdoc/>
    public override InterruptionResponse OnInterrupted(Interruption reason)
    {
        return _visit?.Current?.OnInterrupted(reason) ?? InterruptionResponse.Resume;
    }

    /// <inheritdoc/>
    public override InterruptionResponse OnFightOver(FightEnd? ending, InterruptionResponse response)
    {
        return _visit?.Current?.OnFightOver(ending, response) ?? response;
    }

    /// <inheritdoc/>
    public override GameText? Describe(Interruption reason)
    {
        return _visit?.Current?.Describe(reason);
    }

    /// <inheritdoc/>
    /// <remarks>The step playing's activity begins anew; the behavior keeps its state and its place in a list (D421, D519).</remarks>
    public override void Restart()
    {
        _visit?.Current?.Restart();
    }

    /// <inheritdoc/>
    public override Task RecoverAsync(BotContext context, Interruption reason, CancellationToken cancellationToken)
    {
        return _visit?.Current?.RecoverAsync(context, reason, cancellationToken) ?? base.RecoverAsync(context, reason, cancellationToken);
    }

    /// <inheritdoc/>
    public override void Watch(BotActor bot)
    {
        ArgumentNullException.ThrowIfNull(bot);

        Attach(bot);
        _visit?.Current?.Watch(bot);

        var view = View(bot, bot.State);
        var before = _seen;

        _seen = view;

        if (before is null || (ReferenceEquals(before.State, view.State) && before.IsConnected == view.IsConnected && before.FightsEnded == view.FightsEnded))
            return;

        Weigh(bot, view.State);

        var evaluation = new Evaluation(view, _variables!);

        if (!_behavior.Rules.IsEmpty)
        {
            var change = new BotChange(before, view);

            foreach (var rule in _behavior.Rules)
                Play(rule, change, evaluation, bot);
        }

        if (_behavior.HasUrgent && !_idle && _cut is { } cut && _behavior.Choose(evaluation) is { IsUrgent: true } urgent && urgent != _visit?.State)
        {
            BehaviorLog.Urgent(bot.Log, bot.Key.CharacterId, _name, urgent.Name);
            Trace(bot, TraceKind.Urgent, TraceOutcome.None, subject: NameOf(urgent));
            _ = cut.CancelAsync();
        }
    }

    /// <inheritdoc/>
    public void Pause()
    {
        _halt = true;
        _bot?.PauseAfterStep();
        _ = _cut?.CancelAsync();
    }

    /// <inheritdoc/>
    public void Stop()
    {
        _stopping = true;
        _ = _cut?.CancelAsync();
    }

    /// <inheritdoc/>
    public void Note(string text)
    {
        if (_bot is { } bot)
            bot.Journal.Add(new NoteEntry(bot.Time.GetUtcNow(), _name, text));
    }

    /// <inheritdoc/>
    public void Dispose()
    {
        if (_variables is { } variables)
            variables.Changed -= OnVariableChanged;

        _visit?.Dispose();
        _visit = null;
    }

    private void Attach(BotActor bot)
    {
        if (_bot is not null)
            return;

        lock (_attaching)
        {
            if (_bot is not null)
                return;

            _started = bot.Time.GetUtcNow();
            _variables = new BehaviorVariables(_behavior.Variables, bot.Key, _characters, _shared);
            _variables.Changed += OnVariableChanged;
            _bot = bot;
        }
    }

    private BehaviorView View(BotActor bot, CharacterState state)
    {
        return new BehaviorView(state, bot.IsConnected, bot.LastEndedFight, bot.LastFightEnd, bot.Time.GetUtcNow(), _started);
    }

    private Evaluation Evaluate(BotActor bot, CharacterState state)
    {
        return new Evaluation(View(bot, state), _variables!);
    }

    private void Enter(CompiledState? leaf, BotActor bot)
    {
        _entered = true;
        _visit?.Dispose();
        _visit = leaf is null ? null : new StateVisit(leaf, _services);
        _weighed.Clear();

        var name = leaf is null ? null : NameOf(leaf);

        if (name is null)
            BehaviorLog.NoState(bot.Log, bot.Key.CharacterId, _name);
        else
            BehaviorLog.StateEntered(bot.Log, bot.Key.CharacterId, _name, name);

        bot.Journal.Add(new StateEnteredEntry(bot.Time.GetUtcNow(), _name, name));
        Trace(bot, name is null ? TraceKind.Waiting : TraceKind.Entered, TraceOutcome.None);
    }

    private void Trace(BotActor bot, TraceKind kind, TraceOutcome outcome, string? subject = null, PlayedStep? step = null, ActivityWatch? watch = null)
    {
        bot.Trace.Add(new TraceEntry(bot.Time.GetUtcNow(), _started, _name, _visit is { } visit ? NameOf(visit.State) : null, kind, outcome)
        {
            Subject = subject,
            Node = step?.Node,
            Doing = step?.Doing,
            Watch = watch,
        });
    }

    private void TracePlayed(BotActor bot, PlayedStep step)
    {
        Trace(bot, TraceKind.Played, step.Done ? TraceOutcome.Done : TraceOutcome.Played, step: step);
    }

    private bool TraceCut(BotActor bot, TraceOutcome outcome)
    {
        if (_visit?.InFlight is { } step)
            Trace(bot, TraceKind.Played, outcome, step: step);

        // A filter that never catches: the step's exception goes on as it was.
        return false;
    }

    // A threshold is said as it comes to hold or stops holding, and once as a state begins, never at each of the bot's moves.
    private void Weigh(BotActor bot, CharacterState state)
    {
        foreach (var watch in Watches)
        {
            if (Holds(watch, state) is not { } holds || (_weighed.TryGetValue(watch, out var was) && was == holds))
                continue;

            _weighed[watch] = holds;
            Trace(bot, TraceKind.Weighed, holds ? TraceOutcome.Holds : TraceOutcome.DoesNotHold, watch: watch);
        }
    }

    private void Play(CompiledRule rule, BotChange change, Evaluation evaluation, BotActor bot)
    {
        try
        {
            if (!rule.Event.Happened(change, rule.EventValues.Resolve(evaluation)!) || rule.When?.Holds(evaluation) == false)
                return;

            Trace(bot, TraceKind.Rule, TraceOutcome.Played, subject: rule.Name);

            var context = new ActionContext(null, evaluation.View, this);

            // Every action of a rule is played at once, which the compiler checked: the way is gone through whole, on the loop.
            for (var step = rule.Entry; step is not null;)
            {
                switch (step)
                {
                    case CompiledStep.Branch branch:
                        step = branch.Condition(evaluation) ? branch.Next : branch.Otherwise;
                        break;
                    case CompiledStep.SetVariable set:
                        evaluation.Variables.Set(set.Variable, set.Value(evaluation));
                        step = set.Next;
                        break;
                    case CompiledStep.Action action:
                        // Applied, not awaited: the bot's loop never blocks on a task (D508).
                        ((IInstantNode)action.Node).Apply(context, action.Values.Resolve(evaluation)!);
                        step = action.Next;
                        break;
                    default:
                        step = null;
                        break;
                }
            }
        }
        catch (Exception exception) when (exception is not OutOfMemoryException)
        {
            BehaviorLog.RuleFailed(bot.Log, bot.Key.CharacterId, _name, rule.Id, exception);
            Trace(bot, TraceKind.Rule, TraceOutcome.Failed, subject: rule.Name);
        }
    }

    private void OnVariableChanged(object? sender, EventArgs e)
    {
        // A leaf waiting for another to be chosen chooses again at once.
        if (_idle)
            _ = _cut?.CancelAsync();
    }
}
