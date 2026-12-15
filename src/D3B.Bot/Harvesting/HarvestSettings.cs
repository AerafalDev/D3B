using D3B.Bot.Fights;

namespace D3B.Bot.Harvesting;

/// <summary>The harvesting activity's settings: what it harvests, where, and when it banks (D127, D165 to D167).</summary>
public sealed class HarvestSettings
{
    /// <summary>Gets or sets how the resources are chosen: by profession, or as a list (D165).</summary>
    public HarvestMode Mode { get; set; } = HarvestMode.List;

    /// <summary>Gets or sets the professions whose resources to harvest by profession, <c>Base</c>'s among them, each character's own levels deciding.</summary>
    public IReadOnlyList<int> Jobs { get; set; } = [];

    /// <summary>Gets or sets the resources left out by profession, by their items' ids.</summary>
    public IReadOnlyList<int> Excluded { get; set; } = [];

    /// <summary>Gets or sets which resource of a map is harvested first by profession.</summary>
    public HarvestOrder Order { get; set; } = HarvestOrder.Nearest;

    /// <summary>Gets or sets whether each profession harvests by profession only its current tier and up, its resources below the highest level its level reaches left as if left out, its levels weighed as they rise (D599).</summary>
    /// <remarks>Off by default, so that a profile stored before harvests as it did; <c>Base</c>'s resources have no tier (<see cref="HarvestTiers"/>).</remarks>
    public bool CurrentTierOnly { get; set; }

    /// <summary>Gets or sets whether, with <see cref="CurrentTierOnly"/>, each profession's resources below its current tier are still harvested, but only on the maps the harvest stands on anyway, of its place or of a journey of its tours (D617).</summary>
    /// <remarks>
    /// Off by default, so that a profile stored before harvests as it did. Those resources make no map worth going to, keep no map
    /// back as growing and weigh nothing in the place the activity chooses: no journey goes out of its way for one.
    /// </remarks>
    public bool LowerTiersOnTheWay { get; set; }

    /// <summary>Gets or sets the resources to harvest as a list, by their items' ids, of any profession, the first harvested first on each map.</summary>
    public IReadOnlyList<int> Resources { get; set; } = [];

    /// <summary>Gets or sets how the place is chosen: by the activity, for each character's levels, or as the area and sub-areas (D166).</summary>
    public HarvestPlace Place { get; set; } = HarvestPlace.Chosen;

    /// <summary>Gets or sets how many sub-areas the activity goes through in turn when it chooses the place, drawn from the richest ten it can reach; 1 stays in the richest (D391).</summary>
    public int Rotation { get; set; } = 10;

    /// <summary>Gets or sets whether the place the activity chooses is never above the character's level, so that its monsters do not overwhelm it.</summary>
    public bool SafeLevel { get; set; } = true;

    /// <summary>Gets or sets whether the activity's journeys, to its place, through its tours, to the bank and back, go round the maps of the sub-areas above the character's level and those a group beat it on, crossing the fewest when no other way leads, but for the place's own (D599).</summary>
    public bool SafeJourneys { get; set; } = true;

    /// <summary>Gets or sets the zone of the project to harvest in, by its id, when <see cref="Place"/> is <see cref="HarvestPlace.Zone"/> (D415).</summary>
    public string Zone { get; set; } = "";

    /// <summary>Gets or sets the area to harvest in: alone, its sub-areas where the resources grow.</summary>
    public int? Area { get; set; }

    /// <summary>Gets or sets the sub-areas to harvest in, of any area when no area is chosen.</summary>
    public IReadOnlyList<int> SubAreas { get; set; } = [];

    /// <summary>Gets or sets whether to go through the zone's isolated maps too, last, those reached only far round (D149).</summary>
    public bool IsolatedMaps { get; set; }

    /// <summary>Gets or sets how many map changes a zaap must save to be taken, when <see cref="UseZaaps"/> is on, on every journey (D167).</summary>
    public int ZaapSaving { get; set; } = 5;

    /// <summary>Gets or sets whether the profile banks by its own rules, <see cref="FullAt"/> and its zaaps to the bank, rather than by the general settings' (D405); <see cref="UseZaaps"/> is the profile's whatever this says (D436).</summary>
    public bool OwnBanking { get; set; }

    /// <summary>Gets or sets how full the character is, in percent of its pods, once it banks, when <see cref="OwnBanking"/> is on.</summary>
    public int FullAt { get; set; } = 90;

    /// <summary>Gets or sets whether the character may take a zaap on the profile's journeys, to its place, back and to the bank; else it walks on every one (D436).</summary>
    /// <remarks>On, the journey to the bank also follows the general settings unless <see cref="OwnBanking"/> is on (D405).</remarks>
    public bool UseZaaps { get; set; } = true;

    /// <summary>Gets or sets what goes to the bank.</summary>
    public HarvestDeposit Deposit { get; set; } = HarvestDeposit.Harvest;

    /// <summary>Gets or sets whether the character keeps the equipment it carries and does not wear through every banking, whatever goes to the bank: amulets to shields, weapons, pets and mounts, Dofus and trophies (D592).</summary>
    /// <remarks>On by default, the owner's choice; a profile stored before reads it on. At a master's group's bank, its followers keep theirs too.</remarks>
    public bool KeepEquipment { get; set; } = true;

    /// <summary>Gets or sets where what goes to the bank is deposited (D147).</summary>
    public HarvestDepositPlace DepositTo { get; set; } = HarvestDepositPlace.OwnChest;

    /// <summary>Gets or sets whether the AI plays the fights the harvest meets; else the player does (D235).</summary>
    public bool AiFights { get; set; } = true;

    /// <summary>Gets or sets what the challenges of each fight the AI plays give, set during the placement; the drops unless the profile says otherwise (D438).</summary>
    public ChallengeReward ChallengeReward { get; set; } = ChallengeReward.Drop;

    /// <summary>Gets or sets which challenges the AI plays for while it fights; the easy ones unless the profile says otherwise (D466).</summary>
    public ChallengePlay Challenges { get; set; } = ChallengePlay.Easy;

    /// <summary>Gets or sets whether the character fights as a mule in the fights the AI plays: placed, ready, each turn ended at once (D579).</summary>
    public bool Mule { get; set; }

    /// <summary>Gets or sets the monsters, by id, of which a group must hold one for the harvest to attack it on a map it stands on anyway, of its place or of a journey of its tours, the AI playing the fight; none, the harvest attacks nothing (D604).</summary>
    /// <remarks>Empty by default, so that a profile stored before harvests as it did; only while <see cref="AiFights"/> is on. The journeys to the bank and back stop for no group, nor does any journey go out of its way for one.</remarks>
    public IReadOnlyList<int> AttackMonsters { get; set; } = [];

    /// <summary>Gets or sets the fewest monsters a group the harvest attacks holds (D604).</summary>
    public int AttackLeastMonsters { get; set; } = 1;

    /// <summary>Gets or sets the most monsters a group the harvest attacks holds (D604).</summary>
    public int AttackMostMonsters { get; set; } = 8;

    /// <summary>Gets or sets whether the harvest attacks only the groups the AI expects the character to beat, judged by levels until the server gave its characteristics (D249, D604); on unless the profile says otherwise.</summary>
    public bool AttackOnlyWinnable { get; set; } = true;

    /// <summary>Gets or sets whether the character captures the souls of the archmonsters of the groups the harvest attacks, wearing the smallest soul stone that suffices and casting the capture in the fight, as the hunt does (D565, D604).</summary>
    /// <remarks>On, the empty soul stones it carries stay out of every banking, whatever goes to the bank.</remarks>
    public bool CaptureSouls { get; set; }

    /// <summary>Gets or sets what the activity does once a fight cut one of its steps (D144); a fight the harvest began by its own attack goes on once won, whatever this says (D604).</summary>
    public HarvestAfterFight AfterFight { get; set; } = HarvestAfterFight.Resume;

    /// <summary>Gets or sets what the activity does once a fight the AI played is lost: resumed once the character regained its whole life, the owner's choice (D198, D481).</summary>
    public HarvestAfterFight AfterLostFight { get; set; } = HarvestAfterFight.Resume;

    /// <summary>Gets or sets whether to open each resource bag as soon as a harvest gives one, so that what it holds is banked with the rest (D148).</summary>
    public bool OpenBags { get; set; }

    /// <summary>Gets or sets whether to heal under a share of life (D148).</summary>
    public bool Heal { get; set; }

    /// <summary>Gets or sets the share of its life under which the character heals, in percent: eating until its life is whole, or regenerating back to the share.</summary>
    public int HealBelow { get; set; } = 50;

    /// <summary>Gets or sets the food to eat, by item, the first carried eaten first; none chosen, what the inventory holds that only heals, the smallest heal first; with none left the life regenerates by itself up to the share.</summary>
    public IReadOnlyList<int> Food { get; set; } = [];

    /// <summary>Gets or sets whether the run restarts the activity, once the character is put back in order, after a failure that may pass or ten minutes with nothing done; on unless the profile says otherwise (D519).</summary>
    public bool RestartAfterFailure { get; set; } = true;
}
