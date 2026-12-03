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
        Assert.Equal(10f, drops[0].ChanceAt(1));
        Assert.Equal(20f, drops[0].ChanceAt(2));
        Assert.Equal(0f, drops[0].ChanceAt(6));
        Assert.Equal(15f, drops[0].MeanChance(2));
        Assert.True(catalog.DropsOf(TestTables.Bomb).IsEmpty);
        Assert.True(catalog.DropsOf(999).IsEmpty);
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

        Assert.Throws<ArgumentException>(() => new DropCatalog(reversed, catalog.Criteria));
        Assert.Throws<ArgumentException>(() => new DropCatalog(catalog.Drops, catalog.Criteria[1..]));
        Assert.Throws<ArgumentException>(() => new DropCatalog(catalog.Drops, Array.Empty<string>()));
    }
}
