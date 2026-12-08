using D3B.Data.Monsters;

namespace D3B.Data.Tests.Monsters;

public sealed class DropCatalogTests
{
    [Fact]
    public void AMonstersDropsAreFoundWithTheirChancesByGrade()
    {
        var catalog = TestTables.Drops();

        var drops = catalog.DropsOf(31).ToArray();

        Assert.Equal([TestTables.Hide, TestTables.QuestPaw], drops.Select(drop => drop.ItemId));
        Assert.Equal(10f, catalog.ChanceAt(drops[0], 1));
        Assert.Equal(20f, catalog.ChanceAt(drops[0], 2));
        Assert.Equal(0f, catalog.ChanceAt(drops[0], 3));
        Assert.Equal(15f, catalog.MeanChance(drops[0], 2));
        Assert.True(catalog.DropsOf(TestTables.Bomb).IsEmpty);
        Assert.True(catalog.DropsOf(999).IsEmpty);
    }

    [Fact]
    public void AChanceIsKeptForEachGradeTheClientLists()
    {
        var catalog = DropCatalog.Of([(7, 1, [10, 20, 30, 40, 50, 60, 70], MonsterDrop.NoCriterion)], new[] { string.Empty });
        var drop = catalog.DropsOf(7)[0];

        Assert.Equal(70f, catalog.ChanceAt(drop, 7));
        Assert.Equal(35f, catalog.MeanChance(drop, 6));
        Assert.Equal(40f, catalog.MeanChance(drop, 7));
        Assert.Equal(35f, catalog.MeanChance(drop, 8));
        Assert.Equal(0f, catalog.MeanChance(drop, 0));
    }

    [Fact]
    public void AnItemNamesTheDropsOfEveryMonsterThatDropsIt()
    {
        var catalog = TestTables.Drops();

        Assert.Equal([31, 64], catalog.DropsOfItem(TestTables.Hide).Select(drop => drop.MonsterId));
        Assert.Empty(catalog.DropsOfItem(1));
    }

    [Fact]
    public void ADropsConditionIsItsTextOrNone()
    {
        var catalog = TestTables.Drops();
        var drops = catalog.DropsOf(31).ToArray();

        Assert.Null(catalog.CriterionOf(drops[0]));
        Assert.Equal("Qa=10", catalog.CriterionOf(drops[1]));
    }

    [Fact]
    public void DropsOutOfOrderOrNamingNoConditionAreRejected()
    {
        var catalog = TestTables.Drops();
        var reversed = catalog.Drops.ToArray().Reverse().ToArray();

        Assert.Throws<ArgumentException>(() => new DropCatalog(reversed, catalog.Chances, catalog.Criteria));
        Assert.Throws<ArgumentException>(() => new DropCatalog(catalog.Drops, catalog.Chances, catalog.Criteria[1..]));
        Assert.Throws<ArgumentException>(() => new DropCatalog(catalog.Drops, catalog.Chances, Array.Empty<string>()));
        Assert.Throws<ArgumentException>(() => new DropCatalog(catalog.Drops, catalog.Chances[1..], catalog.Criteria));
    }
}
