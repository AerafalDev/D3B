namespace D3B.Bot.Dungeons;

/// <summary>The dungeon activity's settings: which dungeons, and how the character goes there (D520, D524).</summary>
public sealed class DungeonSettings
{
    /// <summary>Gets or sets the dungeons, by their ids in the client's table, entered in turn in this order (D524).</summary>
    public IReadOnlyList<int> Dungeons { get; set; } = [];

    /// <summary>Gets or sets how many runs the activity makes, a dungeon left by its exit each; 0 goes on until no dungeon of the profile can be entered (D526).</summary>
    public int Runs { get; set; }

    /// <summary>Gets or sets the share of its life, in percent, the character regenerates to before each room's fight (D525).</summary>
    public int LifeShare { get; set; } = 80;

    /// <summary>Gets or sets whether the journey to the dungeon's door may teleport to a zaap.</summary>
    public bool UseZaaps { get; set; } = true;

    /// <summary>Gets or sets whether the activity never leaves for the bank on the pods and goes on full, the fights still dropping (D578).</summary>
    public bool GoOnFull { get; set; }

    /// <summary>Gets or sets whether the character keeps the equipment it carries and does not wear through every banking, whatever goes to the bank: amulets to shields, weapons, pets and mounts, Dofus and trophies (D592).</summary>
    /// <remarks>On by default, the owner's choice; a profile stored before reads it on. At a master's group's bank, its followers keep theirs too.</remarks>
    public bool KeepEquipment { get; set; } = true;

    /// <summary>Gets or sets whether the character fights as a mule: placed, ready, each turn ended at once (D579).</summary>
    public bool Mule { get; set; }

    /// <summary>Gets or sets whether a failed or stalled run is put in order and restarted (D519).</summary>
    public bool RestartAfterFailure { get; set; } = true;
}
