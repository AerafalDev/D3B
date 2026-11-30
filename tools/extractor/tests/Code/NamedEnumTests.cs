using D3B.Extractor.Code;

namespace D3B.Extractor.Tests.Code;

public sealed class NamedEnumTests
{
    [Fact]
    public void AValueIsItsMembersNameInCamelCaseOrNoneWhenTheEnumNamesNone()
    {
        var actions = NamedEnum.From("Test.ActionId", [("NoOperation", 0), ("CharacterPush", 5), ("Unknown", -1)]);

        Assert.Equal("characterPush", actions.Find(5));
        Assert.Equal("unknown", actions.Find(-1));
        Assert.Equal("noOperation", actions.Find(0));
        Assert.Null(actions.Find(6));
    }

    [Fact]
    public void TwoMembersOfOneValueAreRefused()
    {
        var error = Assert.Throws<InvalidDataException>(() => NamedEnum.From("Test.ActionId", [("CharacterPush", 5), ("Push", 5)]));

        Assert.Equal("Test.ActionId names value 5 twice, characterPush and push.", error.Message);
    }

    [Fact]
    public void TheInstalledClientNamesItsActions()
    {
        var client = Installed.Client();

        using var code = ClientCode.Open(client);

        var actions = code.NamedEnum("ActionId");

        // The fight workstream reads these names in Rust: water damage, a summon, a state set (3.7.14.18).
        Assert.Equal("characterLifePointsLostFromWater", actions.Find(96));
        Assert.Equal("summonCreature", actions.Find(181));
        Assert.Equal("fightSetState", actions.Find(950));
    }
}
