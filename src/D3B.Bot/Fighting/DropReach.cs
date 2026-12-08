namespace D3B.Bot.Fighting;

/// <summary>How a monster living in the world drops an item, which the profile editor and the journal say of a goal (D615).</summary>
public enum DropReach
{
    /// <summary>No monster that lives in a sub-area drops it, or only at no chance.</summary>
    None,

    /// <summary>Only under conditions a bot cannot answer, such as a quest's or the server's codes: counted at their chance, said.</summary>
    Conditional,

    /// <summary>Under no condition, or one a bot answers, such as a level.</summary>
    Plain,
}
