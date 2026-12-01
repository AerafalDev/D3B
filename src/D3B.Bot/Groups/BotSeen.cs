using D3B.Bot.Characters;
using D3B.Bot.Runtime;

namespace D3B.Bot.Groups;

/// <summary>A bot as it was seen when a decision was made, so that a wait begun after the decision misses no change made since (D437).</summary>
/// <param name="Bot">The bot.</param>
/// <param name="State">Its state then.</param>
/// <param name="IsConnected">Whether a game connection played it then.</param>
/// <param name="IsPaused">Whether it was paused then.</param>
internal sealed record BotSeen(BotActor Bot, CharacterState State, bool IsConnected, bool IsPaused)
{
    /// <summary>Sees a bot now: its connection and pause first, then its state.</summary>
    public static BotSeen Of(BotActor bot)
    {
        return new BotSeen(bot, bot.State, bot.IsConnected, bot.IsPaused);
    }

    // A follower joins its master's fight once the server said it is open (D471, D475).
    private static bool IsOpen(CharacterState state)
    {
        return state.Fight?.IsOpen == true;
    }

    /// <summary>Tells whether anything of the bot changed since it was seen: its state, whatever of it, its connection or its pause.</summary>
    public bool Changed(BotActor now)
    {
        return !ReferenceEquals(now.State, State) || now.IsConnected != IsConnected || now.IsPaused != IsPaused;
    }

    /// <summary>Tells whether the bot moved or its group's part changed since it was seen: its map, its placing, its walk, its haven bag, its party, a member's fight, its fighting, its fight's number, its fight said open or no longer, its connection or its pause.</summary>
    public bool Moved(BotActor now)
    {
        var state = now.State;

        return state.MapId != State.MapId || state.Cell is null != State.Cell is null || state.HavenBagOwnerId != State.HavenBagOwnerId
            || state.Party != State.Party || state.Invitation != State.Invitation || state.IsFighting != State.IsFighting
            || state.PartyFight != State.PartyFight || state.Fight?.FightId != State.Fight?.FightId || state.Path != State.Path || IsOpen(state) != IsOpen(State)
            || now.IsConnected != IsConnected || now.IsPaused != IsPaused;
    }
}
