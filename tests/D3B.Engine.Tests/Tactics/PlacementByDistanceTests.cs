using D3B.Engine.Fights;
using D3B.Engine.Tactics;
using static D3B.Engine.Tests.Fights.TestFights;

namespace D3B.Engine.Tests.Tactics;

/// <summary>The placement by the distance to the enemies alone, which a player may choose instead of the judged one (D620).</summary>
public sealed class PlacementByDistanceTests
{
    private static ImaginedFight Fight(Combatant actor, params Combatant[] others)
    {
        return new ImaginedFight { Map = Open(), Fighters = [actor, .. others], ActorId = actor.Id, Round = 1 };
    }

    [Fact]
    public void TheNearestRuleTakesTheFreeCellNearestAnEnemy()
    {
        var fight = Fight(Caster(Off(-9, 0)), Enemy(-1, Off(2, 0)));

        Assert.Equal(Off(-3, 0), FightTactics.PlaceByDistance(fight, [Off(-8, 0), Off(-3, 0), Off(-5, 0)], nearest: true));
    }

    [Fact]
    public void TheFurthestRuleTakesTheFreeCellFurthestFromTheEnemies()
    {
        var fight = Fight(Caster(Off(-3, 0)), Enemy(-1, Off(2, 0)));

        Assert.Equal(Off(-8, 0), FightTactics.PlaceByDistance(fight, [Off(-5, 0), Off(-8, 0)], nearest: false));
    }

    [Fact]
    public void TheFurthestRuleWeighsTheNearestEnemyOfEachCell()
    {
        // At -8 the enemy at -10 is two cells away; at -4 the nearest of both is six.
        var fight = Fight(Caster(Off(0, 0)), Enemy(-1, Off(2, 0)), Enemy(-2, Off(-10, 0)));

        Assert.Equal(Off(-4, 0), FightTactics.PlaceByDistance(fight, [Off(-8, 0), Off(-4, 0)], nearest: false));
    }

    [Fact]
    public void ACellAnAllyStandsOnIsLeftForTheNextFreeOne()
    {
        var ally = Caster(Off(-3, 0)) with { Id = 2 };
        var fight = Fight(Caster(Off(-9, 0)), ally, Enemy(-1, Off(2, 0)));

        Assert.Equal(Off(-5, 0), FightTactics.PlaceByDistance(fight, [Off(-8, 0), Off(-3, 0), Off(-5, 0)], nearest: true));
    }

    [Fact]
    public void TheCharacterStaysWhereItIsOnATie()
    {
        var fight = Fight(Caster(Off(-3, 0)), Enemy(-1, Off(2, 0)));

        Assert.Equal(Off(-3, 0), FightTactics.PlaceByDistance(fight, [Off(-3, 0), Off(7, 0)], nearest: true));
    }

    [Fact]
    public void TheCharacterStaysWhereItIsWhenNoEnemyIsPlaced()
    {
        var fight = Fight(Caster(Off(-9, 0)));

        Assert.Equal(Off(-9, 0), FightTactics.PlaceByDistance(fight, [Off(-8, 0), Off(-3, 0)], nearest: true));
    }
}
