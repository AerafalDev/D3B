using D3B.Extractor.Code;
using D3B.Extractor.Dungeons;
using D3B.Extractor.Monsters;
using D3B.Extractor.Tests.Unity;
using D3B.Extractor.Texts;
using D3B.Extractor.Unity;
using static D3B.Extractor.Tests.Unity.Trees;

namespace D3B.Extractor.Tests.Dungeons;

public sealed class DungeonTablesTests
{
    private static readonly Text _incarnam = new() { Fr = "Donjon des Bouftous", En = "Gobball Dungeon", De = "Fresssack-Dungeon", Es = "Mazmorra de los Jalatós", Pt = "Masmorra dos Papatudos" };

    // The fixture names the items and monsters of their own fixtures, which the app checks.
    private static readonly Dungeon _dungeon = new()
    {
        Id = 1,
        Name = _incarnam,
        MinLevel = 20,
        OptimalPlayerLevel = 30,
        Difficulty = 2,
        EntranceMapId = 120063489,
        ExitMapId = 120063489,
        RoomMapIds = [121373185, 121374209],
        OnKeyring = true,
        RequiredItems = [(303, 1)],
        BossIds = [47],
    };

    private static readonly Dungeon _expedition = new()
    {
        Id = 150,
        Name = _incarnam,
        MinLevel = 1,
        OptimalPlayerLevel = 10,
        Difficulty = 0,
        EntranceMapId = 7,
        ExitMapId = 8,
        RoomMapIds = [9],
        OnKeyring = false,
        RequiredItems = [],
        BossIds = [],
    };

    [Fact]
    public void DungeonsAreWrittenAsTheAppReadsThem()
    {
        // The app's own tests read the same fixture (src-tauri/src/data/dungeons.rs).
        Assert.Equal(Fixture("dungeons.json"), DungeonTables.WriteDungeons([_dungeon, _expedition]));
    }

    [Fact]
    public void ADungeonIsReadFieldByField()
    {
        var dungeon = Assert.Single(DungeonTables.ReadDungeons([DungeonRecord(752265)], id => id is 752265 ? _incarnam : null));

        Assert.Equal((1, "Donjon des Bouftous", 20, 30, 2), (dungeon.Id, dungeon.Name.Fr, dungeon.MinLevel, dungeon.OptimalPlayerLevel, dungeon.Difficulty));
        Assert.Equal((120063489, 120063490, true), (dungeon.EntranceMapId, dungeon.ExitMapId, dungeon.OnKeyring));
        Assert.Equal([121373185, 121374209], dungeon.RoomMapIds);
        Assert.Equal([(1568, 1)], dungeon.RequiredItems);
        Assert.Equal([147], dungeon.BossIds);
    }

    [Fact]
    public void ADungeonWithoutANameIsRefused()
    {
        var error = Assert.Throws<InvalidDataException>(() => DungeonTables.ReadDungeons([DungeonRecord(0)], _ => null));

        Assert.Equal("Dungeon 1 names text 0.", error.Message);
    }

    [Fact]
    public void TheMapsWithoutAPositionAreCountedAndAnItemOrABossLackingRefused()
    {
        Assert.Equal(0, DungeonTables.Checked([_dungeon], [303], [47], [120063489, 121373185, 121374209]));
        Assert.Equal(2, DungeonTables.Checked([_dungeon], [303], [47], [120063489]));

        var item = Assert.Throws<InvalidDataException>(() => DungeonTables.Checked([_dungeon], [], [47], []));
        var boss = Assert.Throws<InvalidDataException>(() => DungeonTables.Checked([_dungeon], [303], [], []));

        Assert.Equal("Dungeon 1 asks for item 303, which items.json lacks.", item.Message);
        Assert.Equal("Dungeon 1 names boss 47, which monsters.json lacks.", boss.Message);
        Assert.Throws<InvalidDataException>(() => DungeonTables.Checked([_dungeon, _dungeon], [303], [47], []));
    }

    [Fact]
    public void TheInstalledClientsDungeonsAreAsMeasured()
    {
        var client = Installed.Client("3.7.14.18");
        var texts = TextFiles.Open(client);
        var dungeons = DungeonTables.ReadDungeons(DataTable.ReadById(client, "dungeons"), texts.Name);
        var items = DataTable.ReadById(client, "items").ToDictionary(item => item.Int32("id"), item => (int)item.UInt16("typeId"));
        var positions = DataTable.Read(client, "mapsinformation").Select(row => (uint)row.Key).ToList();

        using var code = ClientCode.Open(client);

        // The bosses are checked against the monsters the folder holds, as the extraction does: 6 of a race left out.
        var (monsters, _, _, _) = MonsterTables.Kept(
            MonsterTables.ReadMonsters(DataTable.ReadById(client, "monsters"), texts.Name, code.FlagEnum("MonsterFlags")),
            MonsterTables.ReadRaces(DataTable.ReadById(client, "monsterraces"), texts.Name),
            MonsterTables.ReadSuperRaces(DataTable.ReadById(client, "monstersuperraces"), texts.Name),
            items.Keys,
            DataTable.ReadById(client, "subareas").Select(record => record.Int32Array("monsters")));
        var required = dungeons.SelectMany(dungeon => dungeon.RequiredItems).ToList();

        // 3.7.14.18, measured for format 7 (docs/data.md): 187 dungeons, 107 on the keyring, 133 items required, one of
        // each, 127 of them keys of type 84; 141 bosses; 7 of their 1,137 maps without a position.
        Assert.Equal((187, 107), (dungeons.Count, dungeons.Count(dungeon => dungeon.OnKeyring)));
        Assert.Equal((133, 141), (required.Count, dungeons.Sum(dungeon => dungeon.BossIds.Count)));
        Assert.All(required, item => Assert.Equal(1, item.Quantity));
        Assert.Equal(127, required.Count(item => items[item.ItemId] is 84));
        Assert.Equal(7, DungeonTables.Checked(dungeons, items.Keys, [.. monsters.Select(monster => monster.Id)], positions));
    }

    // A dungeon's record as the client lays it out (3.7.14.18), its achievements and flags of the group search left out.
    private static Fields DungeonRecord(int nameId)
    {
        var tree = TypeTree.Build("DungeonData",
        [
            Node(0, "DungeonData", "Base"),
            Node(1, "int", "id", 4),
            Node(1, "int", "nameId", 4),
            Node(1, "int", "optimalPlayerLevel", 4),
            .. Vector(1, "mapIds", "int", 4),
            Node(1, "int", "entranceMapId", 4),
            Node(1, "int", "exitMapId", 4),
            Node(1, "int", "minLevel", 4),
            Node(1, "int", "difficulty", 4),
            Node(1, "UInt8", "availableOnKeyring", 1, align: true),
            Node(1, "vector", "requiredObjects"),
            Array(2, align: true),
            Node(3, "int", "size", 4),
            Node(3, "DungeonRequiredObject", "data"),
            Node(4, "int", "id", 4),
            Node(4, "int", "quantity", 4),
            .. Vector(1, "bosses", "int", 4),
        ]);
        var bytes = new ObjectBytes();

        bytes.Int32(1);
        bytes.Int32(nameId);
        bytes.Int32(30);
        bytes.Int32(2);
        bytes.Int32(121373185);
        bytes.Int32(121374209);
        bytes.Int32(120063489);
        bytes.Int32(120063490);
        bytes.Int32(20);
        bytes.Int32(2);
        bytes.Byte(1);
        bytes.Align();
        bytes.Int32(1);
        bytes.Int32(1568);
        bytes.Int32(1);
        bytes.Int32(1);
        bytes.Int32(147);

        var data = bytes.ToArray();
        var reader = new ObjectReader(data, tree);
        var fields = Fields.Read(ref reader, 0, tree.Name);

        reader.ExpectEnd();

        return fields;
    }

    private static byte[] Fixture(string name)
    {
        return File.ReadAllBytes(Path.Combine(AppContext.BaseDirectory, "fixtures", "dungeons", name));
    }
}
