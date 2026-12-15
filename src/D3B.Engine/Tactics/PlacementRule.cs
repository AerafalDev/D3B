namespace D3B.Engine.Tactics;

/// <summary>How the fighter playing chooses its cell as the fight starts, among its team's free placement cells (D620).</summary>
public enum PlacementRule
{
    /// <summary>The cell judged best, the damage it may deal from there against the enemies' threat (<see cref="FightTactics.Place"/>, D202, D478).</summary>
    Judged,

    /// <summary>The free cell nearest an enemy.</summary>
    NearestEnemies,

    /// <summary>The free cell whose nearest enemy is furthest.</summary>
    FurthestFromEnemies,
}
