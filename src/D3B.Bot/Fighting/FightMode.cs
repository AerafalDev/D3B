namespace D3B.Bot.Fighting;

/// <summary>Which groups the fighting activity attacks (D236).</summary>
public enum FightMode
{
    /// <summary>Every group the settings allow, in the place chosen for the character's level.</summary>
    Automatic,

    /// <summary>The groups holding one of the monsters chosen.</summary>
    Chosen,

    /// <summary>Every group the settings allow, in the places whose monsters drop the most of what the goals still lack, until each goal is met (D605, D606).</summary>
    Items,
}
