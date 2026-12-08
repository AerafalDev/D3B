using System.Collections.Immutable;
using D3B.Bot.Characters;
using D3B.Bot.Fights;
using D3B.Bot.Localization;
using D3B.Bot.Runtime;
using D3B.Engine.World;

namespace D3B.Bot.Activities;

/// <summary>What a bot does over time: steps chosen one after another from the character's state, written by a module (D87, D116).</summary>
/// <remarks>
/// <para>
/// A step is a behavior's worth of work, such as harvesting the nearest resource, going to the next map or banking, chosen
/// from the state as it is when the step starts. The bot runs the steps one after another (<see cref="BotActor.StartActivity"/>),
/// each as a behavior, so an interruption cancels the step in progress: the player acting, the game connection closing,
/// a fight beginning (D88), the host stopping. Once the bot can act again, the activity recovers the character
/// (<see cref="RecoverAsync"/>) and goes on with its next step: since steps start from the state, the activity resumes
/// where the state allows, and keeps no position of its own.
/// </para>
/// <para>
/// Every hook but <see cref="StepAsync"/> has a default, so that an activity overrides only what it needs: when the
/// character is full and how it is unloaded, what each interruption leads to, and how the character is put back in
/// order. An activity may as well decide everything in its steps.
/// </para>
/// </remarks>
public abstract class BotActivity
{
    /// <summary>Gets the activity's name, for the logs.</summary>
    public virtual string Name => GetType().Name;

    /// <summary>Gets what the activity says of itself now, for the app (D131): none by default.</summary>
    /// <remarks>Read from any thread, while the activity runs: an activity replaces its report whole, and never changes one.</remarks>
    public virtual ActivityReport? Report => null;

    /// <summary>Gets what the activity brought so far, in figures D3B keeps (D146): none by default.</summary>
    /// <remarks>Read from any thread, while the activity runs: an activity replaces them whole.</remarks>
    public virtual ActivityStatistics? Statistics => null;

    /// <summary>Gets the thresholds the activity watches, from its settings, such as the pods it unloads at (D325).</summary>
    public virtual ImmutableArray<ActivityWatch> Watches => [];

    /// <summary>Gets the behavior's states and the one playing, when the activity runs a behavior (D325).</summary>
    public virtual BehaviorOutline? Outline => null;

    /// <summary>Gets how many map changes a teleport counts as on the activity's journeys, its banking's included: a zaap is taken only when it saves as many (D167).</summary>
    /// <remarks>1 by default: a zaap as soon as it saves a change, as before.</remarks>
    public virtual int TeleportChanges => 1;

    /// <summary>Gets whether the activity's journeys may teleport to a zaap at all, its banking's included; else every one walks, whatever the zaaps the character knows (D436).</summary>
    /// <remarks>Yes by default, as before.</remarks>
    public virtual bool UsesTeleports => true;

    /// <summary>Gets whether the activity's journeys to the bank may teleport to a zaap, the general banking settings weighed (D405, D436).</summary>
    /// <remarks>As its other journeys by default; a master's group goes to the bank by it (D442).</remarks>
    public virtual bool BanksByTeleport => UsesTeleports;

    /// <summary>Gets the rules the activity's journeys follow, its banking's included, from those the character's state gives: such as the maps they go round (D599).</summary>
    /// <param name="rules">The rules the character's state gives.</param>
    /// <param name="state">The character's state.</param>
    /// <returns>The rules; those given by default, as before.</returns>
    public virtual WorldPathRules JourneyRules(WorldPathRules rules, CharacterState state)
    {
        return rules;
    }

    /// <summary>Gets whether the AI plays the fights that cut the activity's steps, then the activity answers them once over (D198, D202).</summary>
    /// <remarks>None by default: the player plays them, as before step 9, unless the bot's switch has the AI play every fight.</remarks>
    public virtual bool FightsItsFights => false;

    /// <summary>Gets what the challenges of the fights the AI plays give, which it sets during their placement (D438).</summary>
    /// <remarks>The client's by default: nothing is sent, as before.</remarks>
    public virtual ChallengeReward ChallengeReward => ChallengeReward.Client;

    /// <summary>Gets which challenges the AI plays for in the fights it plays (D466).</summary>
    /// <remarks>None by default: the AI plays as before.</remarks>
    public virtual ChallengePlay Challenges => ChallengePlay.None;

    /// <summary>Gets the families of the wild mounts the character tames in the fights the AI plays, by their race's id (D533).</summary>
    /// <remarks>None by default: the AI tames none.</remarks>
    public virtual IReadOnlyList<int> MountRaces => [];

    /// <summary>Gets whether the character captures the archmonsters' souls in the fights the AI plays, casting the capture whenever it can (D565).</summary>
    /// <remarks>No by default: the AI casts no capture.</remarks>
    public virtual bool CapturesSouls => false;

    /// <summary>Gets whether the character fights as a mule in the fights the AI plays: placed as far from the threat as it can, ready, and each of its turns ended at once (D579).</summary>
    /// <remarks>No by default: the AI plays the character's turns. The AI of the host's other bots counts a mule as no fighting ally.</remarks>
    public virtual bool FightsAsMule => false;

    /// <summary>Gets whether the run restarts the activity once it failed or made no progress a while, rather than ending it (D519).</summary>
    /// <remarks>No by default: an activity restarted begins anew (<see cref="Restart"/>), which it must allow. A failure that <see cref="ActivityException.IsFinal"/> still ends it.</remarks>
    public virtual bool RestartsAfterFailure => false;

    /// <summary>Gets until when the activity waits on purpose, such as for its resources to grow back, which the run does not take for no progress (D519).</summary>
    /// <remarks>Read from another thread than the activity's while it runs. None by default.</remarks>
    public virtual DateTimeOffset? WaitingUntil => null;

    /// <summary>Gets the dungeon of the client's table the character is in, by its id, which its followers enter behind it by themselves (D528).</summary>
    /// <remarks>Read from another thread than the activity's while it runs. None by default, and outside a dungeon.</remarks>
    public virtual int? DungeonInside => null;

    /// <summary>Gets whether a master's group banks together under the activity though it watches no pods, each member full as <see cref="IsFull"/> says of it (D529).</summary>
    /// <remarks>No by default: the group banks at the share of pods the activity watches, if any (D442).</remarks>
    public virtual bool BanksTheGroup => false;

    /// <summary>Runs the next step, chosen from the character's state now.</summary>
    /// <param name="context">The step's behavior context.</param>
    /// <param name="cancellationToken">The step's token: an interruption or the activity's stop cancels it.</param>
    /// <returns>Whether the activity goes on: <see langword="false"/> once it is done.</returns>
    public abstract Task<bool> StepAsync(BotContext context, CancellationToken cancellationToken);

    /// <summary>Tells whether the character carries too much to go on, before each step: then the activity unloads it instead.</summary>
    /// <param name="state">The character's state.</param>
    /// <returns>Whether it is full; never, by default.</returns>
    public virtual bool IsFull(CharacterState state)
    {
        ArgumentNullException.ThrowIfNull(state);

        return false;
    }

    /// <summary>Gets whether the activity's banking puts in the bank all the character does not wear, its food too, as a profile's "All but what is worn" says (D459).</summary>
    /// <remarks>A master's group banks its food then, its followers giving theirs; else each keeps the food it eats (D441, D452).</remarks>
    public virtual bool DepositsAll => false;

    /// <summary>Tells whether the activity's banking puts a stack in the bank, such as its loot or all the character does not wear.</summary>
    /// <param name="stack">A stack the character carries and does not wear.</param>
    /// <returns>Whether it does; none, by default.</returns>
    /// <remarks>A master's group banks in one opening what its followers gave and what this says of the master's own (D442).</remarks>
    public virtual bool Deposits(InventoryItem stack)
    {
        ArgumentNullException.ThrowIfNull(stack);

        return false;
    }

    /// <summary>Tells whether the character keeps a stack it does not wear through every banking, its group's too, such as a dungeon's key (D529).</summary>
    /// <param name="stack">A stack the character carries.</param>
    /// <returns>Whether it keeps it; none, by default.</returns>
    /// <remarks>At a master's group's bank, neither the master deposits such a stack nor its followers give one.</remarks>
    public virtual bool Keeps(InventoryItem stack)
    {
        ArgumentNullException.ThrowIfNull(stack);

        return false;
    }

    /// <summary>Unloads the character, such as at its bank, once it is full.</summary>
    /// <param name="context">The unloading's behavior context.</param>
    /// <param name="cancellationToken">The unloading's token.</param>
    /// <returns>Whether the character was unloaded: by default it cannot be, and a full character ends the activity.</returns>
    public virtual Task<bool> UnloadAsync(BotContext context, CancellationToken cancellationToken)
    {
        ArgumentNullException.ThrowIfNull(context);

        return Task.FromResult(false);
    }

    /// <summary>Tells the activity that its master's group's bank took its unloading and banked (D442, D529), as its own unloading would have.</summary>
    public virtual void OnGroupUnloaded()
    {
    }

    /// <summary>Tells the activity what its character's bank holds, read while open once a deposit of its master's group's bank is in (D615).</summary>
    /// <param name="context">The behavior's context.</param>
    /// <param name="bank">The bank, open.</param>
    /// <remarks>Its own unloading reads the bank as it banks: see <see cref="Banks.Banking.BankAsync(BotContext, Func{InventoryItem, bool}, long, bool, Action{OpenStorage}?, CancellationToken)"/>.</remarks>
    public virtual void OnBankRead(BotContext context, OpenStorage bank)
    {
    }

    /// <summary>Tells what an interruption leads to, once it cancelled a step; the host stopping always ends the activity.</summary>
    /// <param name="reason">Why the step stopped.</param>
    /// <returns>
    /// <see cref="InterruptionResponse.Resume"/> by default: the activity waits as long as it must for the bot to act again,
    /// resumed after the player, played again by a new connection of the client, out of the fight, then goes on.
    /// </returns>
    public virtual InterruptionResponse OnInterrupted(Interruption reason)
    {
        return InterruptionResponse.Resume;
    }

    /// <summary>Tells what a fight the AI played for the activity leads to, once over (D198, D202).</summary>
    /// <param name="ending">How the fight ended for the character, or null when it ended unsaid, such as the connection closing.</param>
    /// <param name="response">What <see cref="OnInterrupted"/> answered as the fight cut the step.</param>
    /// <returns>That answer, by default.</returns>
    /// <remarks>Asked only of an activity that fights its own fights (<see cref="FightsItsFights"/>): the run waits for the fight's end before it pauses or stops.</remarks>
    public virtual InterruptionResponse OnFightOver(FightEnd? ending, InterruptionResponse response)
    {
        return response;
    }

    /// <summary>Says what an interruption was, for the bot's journal, once <see cref="OnInterrupted"/> answered it, such as a fight's kind (D144).</summary>
    /// <param name="reason">Why the step stopped.</param>
    /// <returns>What the activity says of it; nothing by default.</returns>
    public virtual GameText? Describe(Interruption reason)
    {
        return null;
    }

    /// <summary>Sees the bot as its loop leaves it after everything it handles, while the activity runs: a behavior's events and urgent states read it (D297).</summary>
    /// <param name="bot">The bot.</param>
    /// <remarks>Called on the bot's loop, which every message of its character goes through: quick, never waiting. Nothing, by default.</remarks>
    public virtual void Watch(BotActor bot)
    {
    }

    /// <summary>Begins the activity anew, once the run put the character back in order after a failure, as if it had just started but for what it counted (D519).</summary>
    /// <remarks>Asked only of an activity that <see cref="RestartsAfterFailure"/>, between two of its steps. Nothing, by default.</remarks>
    public virtual void Restart()
    {
    }

    /// <summary>Puts the character back in order once the bot can act again after an interruption, before the next step.</summary>
    /// <param name="context">The recovery's behavior context.</param>
    /// <param name="reason">Why the step stopped.</param>
    /// <param name="cancellationToken">The recovery's token.</param>
    /// <returns>A task that completes once the character is in order: by default as <see cref="Recovery.SettleAsync"/> leaves it.</returns>
    public virtual Task RecoverAsync(BotContext context, Interruption reason, CancellationToken cancellationToken)
    {
        return Recovery.SettleAsync(context, cancellationToken);
    }
}
