using D3B.Data.Spells;
using D3B.Engine.Fights;
using static D3B.Engine.Tests.Fights.TestFights;

namespace D3B.Engine.Tests.Fights;

public sealed class ZoneCellsTests
{
    [Fact]
    public void TwoRelativeZonesOfTheSameShapeKeepTheirOwnEntries()
    {
        var zone = Zone(SpellZoneShape.Relative);

        Assert.Equal(CellSet.Of(Off(1, 0)), ZoneCells.Of(zone, [1, 0], Open(), default, Middle, Middle));
        Assert.Equal(CellSet.Of(Off(0, 1)), ZoneCells.Of(zone, [0, 1], Open(), default, Middle, Middle));
    }
}
