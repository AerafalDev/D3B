using D3B.Bot.Localization;

namespace D3B.Bot.Journal;

/// <summary>A note an activity writes in the player's language, such as a fight for items' goal met or set aside (D607).</summary>
/// <param name="At">When.</param>
/// <param name="Activity">The activity's name.</param>
/// <param name="Note">What it says, with the game's names it holds, which the app writes in the player's language.</param>
public sealed record ActivityNoteEntry(DateTimeOffset At, string Activity, GameText Note) : JournalEntry(At, 0);
