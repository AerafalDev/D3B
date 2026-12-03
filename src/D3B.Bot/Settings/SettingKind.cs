namespace D3B.Bot.Settings;

/// <summary>What a setting holds, which says how the app edits it and how it is checked (D98).</summary>
/// <remarks>
/// The kinds are D3B's: each has its editor in the app, and the game's kinds a picker reading the pack, named in the app's
/// language. A kind of the game is one value or several (<see cref="SettingDefinition.IsList"/>).
/// </remarks>
public enum SettingKind
{
    /// <summary>On or off: a <see cref="bool"/>.</summary>
    Flag,

    /// <summary>A whole number between two bounds: an <see cref="int"/>.</summary>
    Number,

    /// <summary>A text of bounded length: a <see cref="string"/>.</summary>
    Text,

    /// <summary>One of an enumeration's values, or several, each named in the app's language.</summary>
    Choice,

    /// <summary>A profession of the game, by its id.</summary>
    Job,

    /// <summary>An area of the world, by its id.</summary>
    Area,

    /// <summary>A sub-area of the world, by its id, which may be sought within an area.</summary>
    SubArea,

    /// <summary>A resource a profession gathers, by its item's id, which may be sought within a profession.</summary>
    Resource,

    /// <summary>An item of the game, by its id, which the setting may restrict to some types, such as food (D148).</summary>
    Item,

    /// <summary>A monster of the game, by its id, which may be sought within a super race (D236).</summary>
    Monster,

    /// <summary>A family of monsters, a race as the bestiary names them, such as the bouftous, by its id; its super race groups it (D247).</summary>
    MonsterFamily,

    /// <summary>A cell of the map a node plays on, by its number, picked on the map's own cells (D121, D377); between 0 and the last cell of a map.</summary>
    Cell,
    /// <summary>An NPC of the map a node plays on, by its id in the client's tables, picked among those the bots learned there (D298, D384).</summary>
    Npc,

    /// <summary>The replies given to an NPC, by their ids in the client's tables, the n-th to the n-th question, picked among those the bots saw offered (D298, D384).</summary>
    NpcReply,

    /// <summary>A route of the project, by its id, picked among the project's routes and never typed (D298, D386); an empty text when none is picked.</summary>
    Route,

    /// <summary>A zone of the project, by its id, picked among the project's zones and never typed (D415); an empty text when none is picked.</summary>
    Zone,

    /// <summary>A list of steps of the project, played as a step of another, by its behavior's id, picked among the project's lists and never typed (D421); an empty text when none is picked.</summary>
    Sequence,

    /// <summary>A character of the accounts page, by its account's id and its own (<see cref="Characters.CharacterKey.ToId"/>), picked among the characters D3B knows and never typed, such as a follower's master (D437); an empty text when none is picked.</summary>
    Character,

    /// <summary>A type of item of the game, such as a wood or an amulet, by its id: one that holds an item (D552).</summary>
    ItemType,

    /// <summary>A dungeon of the game, by its id in the client's table, its level the least it lets in from (D520).</summary>
    Dungeon,

    /// <summary>Items of the game, each with an amount between 1 and the setting's most, such as a fight's goals (D605): always a list of <see cref="ItemAmount"/>.</summary>
    ItemAmount,
}
