using D3B.Extractor.Items;
using D3B.Extractor.Tests.Spells;
using D3B.Extractor.Tests.Unity;
using D3B.Extractor.Texts;
using D3B.Extractor.Unity;
using static D3B.Extractor.Tests.Unity.Trees;

namespace D3B.Extractor.Tests.Items;

public sealed class ItemTablesTests
{
    private static readonly Text _wheat = new() { Fr = "Blé", En = "Wheat", De = "Weizen", Es = "Trigo", Pt = "Trigo" };
    private static readonly Text _wood = new() { Fr = "Bois", En = "Wood", De = "Holz", Es = "Madera", Pt = "Madeira" };
    private static readonly Item _wheatItem = new()
    {
        Id = 289,
        Name = _wheat,
        TypeId = 34,
        Level = 1,
        IconId = 42011,
        Criterion = "PJ>79,99",
        Effects = [new ItemEffect { EffectId = 96, BaseEffectId = 96, DiceNum = 8, DiceSide = 10, Value = 0 }, new ItemEffect { EffectId = 205, BaseEffectId = 14, DiceNum = 1, DiceSide = 0, Value = 0 }],
        Weapon = null,
    };

    // Not a weapon in the game: the fixture's second item carries a blow so that the app reads one.
    private static readonly Item _woodItem = new()
    {
        Id = 303,
        Name = _wood,
        TypeId = 38,
        Level = 1,
        IconId = 0,
        Criterion = null,
        Effects = [],
        Weapon = new Weapon { ApCost = 3, MinRange = 1, Range = 1, CastInLine = false, CastInDiagonal = false, CastTestLos = true, CriticalHitProbability = 30, CriticalHitBonus = 5, MaxCastPerTurn = 1 },
    };

    private static readonly ItemType _cereal = new() { Id = 34, Name = new Text { Fr = "Céréale", En = "Cereal", De = "Getreide", Es = "Cereal", Pt = "Cereal" }, CategoryId = 2, SuperTypeId = 9, RawZone = null };
    private static readonly ItemType _woodType = new() { Id = 38, Name = _wood, CategoryId = 2, SuperTypeId = 2, RawZone = "T1,10,1" };

    [Fact]
    public void ItemsAreWrittenAsTheAppReadsThem()
    {
        // The app's own tests read the same fixtures (src-tauri/src/data/items/).
        Assert.Equal(Fixture("items.json"), ItemTables.WriteItems([_wheatItem, _woodItem]));
    }

    [Fact]
    public void ItemTypesAreWrittenAsTheAppReadsThem()
    {
        Assert.Equal(Fixture("item-types.json"), ItemTables.WriteTypes([_cereal, _woodType]));
    }

    [Fact]
    public void ItemsOfTheClientsTypesAreKept()
    {
        var (items, skipped) = ItemTables.Kept([_wheatItem, _woodItem], [_cereal, _woodType]);

        Assert.Equal([289, 303], items.Select(item => item.Id));
        Assert.Equal(0, skipped);
    }

    [Fact]
    public void AnItemOfATypeTheClientLacksIsLeftOutAndCounted()
    {
        var (items, skipped) = ItemTables.Kept([_wheatItem, _woodItem], [_woodType]);

        Assert.Equal([303], items.Select(item => item.Id));
        Assert.Equal(1, skipped);
    }

    [Fact]
    public void AnItemOrATypeIdHeldTwiceFails()
    {
        var items = Assert.Throws<InvalidDataException>(() => ItemTables.Kept([_woodItem, _woodItem], [_woodType]));
        var types = Assert.Throws<InvalidDataException>(() => ItemTables.Kept([_woodItem], [_woodType, _woodType]));

        Assert.Equal(("The items hold 303 twice.", "The item types hold 38 twice."), (items.Message, types.Message));
    }

    [Fact]
    public void ARecordNamedTextZeroFails()
    {
        Assert.Same(_wood, ItemTables.Named("Item", 303, _wood));

        var failure = Assert.Throws<InvalidDataException>(() => ItemTables.Named("Item type", 264, null));

        Assert.Equal("Item type 264 names text 0.", failure.Message);
    }

    // An item's effect as every one of 3.7.14.18 is laid out: the keyring's first key.
    private static readonly EffectRecord _keyring = new() { EffectId = 814, BaseEffectId = 331, DiceNum = 11174, DiceSide = 0, Flags = 15, Uid = 0, SpellId = -1, Element = -1, TargetMask = "", Triggers = "", Shape = 67, Size = 1, IncludeCarried = false };

    public static TheoryData<string> Unlike =>
    [
        "m_flags", "effectUid", "targetMask", "duration", "random", "group", "dispellable", "delay", "triggers", "effectElement",
        "spellId", "effectTriggerDuration", "displayZero", "zoneDescr.shape", "zoneDescr.param1", "zoneDescr.param2",
        "zoneDescr.cellIds", "zoneDescr.isStopAtTarget", "zoneDescr.includeCarried",
    ];

    [Fact]
    public void AnItemsEffectIsReadFromTheRegistry()
    {
        var registry = new Dictionary<long, Fields> { [7] = EffectRecord.Read(_keyring) };
        var effect = ItemTables.EffectOf(10207, 7, registry);

        Assert.Equal((814, 331, 11174, 0, 0), (effect.EffectId, effect.BaseEffectId, effect.DiceNum, effect.DiceSide, effect.Value));
        Assert.Equal("Item 10207 names effect 9, which the table's registry lacks.", Assert.Throws<InvalidDataException>(() => ItemTables.EffectOf(10207, 9, registry)).Message);
    }

    [Theory]
    [MemberData(nameof(Unlike))]
    public void AnItemsEffectUnlikeEveryOneIsRefusedByItsField(string field)
    {
        var record = field switch
        {
            "m_flags" => Like(flags: 79),
            "effectUid" => Like(uid: 7),
            "targetMask" => Like(mask: "a"),
            "duration" => Like(duration: 1),
            "random" => Like(random: 1),
            "group" => Like(group: 1),
            "dispellable" => Like(dispellable: 2),
            "delay" => Like(delay: 1),
            "triggers" => Like(triggers: "I"),
            "effectElement" => Like(element: 0),
            "spellId" => Like(spell: 201),
            "effectTriggerDuration" => Like(triggerDuration: 1),
            "displayZero" => Like(displayZero: true),
            "zoneDescr.shape" => Like(shape: 80),
            "zoneDescr.param1" => Like(size: 2),
            "zoneDescr.param2" => Like(minSize: 1),
            "zoneDescr.cellIds" => Like(cells: [12]),
            "zoneDescr.isStopAtTarget" => Like(stop: true),
            _ => Like(carried: true),
        };
        var registry = new Dictionary<long, Fields> { [8] = EffectRecord.Read(record) };
        var error = Assert.Throws<InvalidDataException>(() => ItemTables.EffectOf(10207, 8, registry));

        Assert.Equal($"Item 10207's effect 8 sets {field} unlike every item effect of 3.7.14.18: the extractor needs updating.", error.Message);
    }

    [Fact]
    public void AWeaponsBlowIsReadFieldByField()
    {
        var tree = TypeTree.Build("WeaponData",
        [
            Node(0, "WeaponData", "Base"),
            Node(1, "int", "criticalHitBonus", 4),
            Node(1, "int", "minRange", 4),
            Node(1, "int", "criticalHitProbability", 4),
            Node(1, "int", "range", 4),
            Node(1, "int", "apCost", 4),
            Node(1, "int", "maxCastPerTurn", 4),
            Node(1, "UInt8", "castInLine", 1),
            Node(1, "UInt8", "castInDiagonal", 1),
            Node(1, "UInt8", "castTestLos", 1, align: true),
        ]);
        var bytes = new ObjectBytes();

        foreach (var value in (ReadOnlySpan<int>)[5, 1, 30, 6, 4, 2])
        {
            bytes.Int32(value);
        }

        bytes.Byte(1);
        bytes.Byte(0);
        bytes.Byte(1);
        bytes.Align();

        var data = bytes.ToArray();
        var reader = new ObjectReader(data, tree);
        var weapon = ItemTables.WeaponOf(Fields.Read(ref reader, 0, tree.Name));

        Assert.Equal((4, 1, 6, true, false, true), (weapon.ApCost, weapon.MinRange, weapon.Range, weapon.CastInLine, weapon.CastInDiagonal, weapon.CastTestLos));
        Assert.Equal((30, 5, 2), (weapon.CriticalHitProbability, weapon.CriticalHitBonus, weapon.MaxCastPerTurn));
    }

    [Fact]
    public void TheInstalledClientsItemsEffectsAndWeaponsAreAsMeasured()
    {
        var client = Installed.Client("3.7.14.18");
        var texts = TextFiles.Open(client);
        var (rows, registry) = DataTable.ReadWithRegistry(client, "items");
        var items = ItemTables.ReadItems(DataTable.ById("items", rows), texts, registry);
        var types = ItemTables.ReadTypes(DataTable.ReadById(client, "itemtypes"), texts);
        var effects = DataTable.ReadById(client, "effects").Select(effect => effect.Int32("id")).ToHashSet();
        var all = items.SelectMany(item => item.Effects).ToList();

        // 3.7.14.18, measured for format 7 (docs/data.md): 45,173 effects on 12,392 items, 95 of an effect the client
        // lacks; the keyring's 106 keys; 769 weapons of the 13 types of super type 2, each with its zone, and 2 other types
        // with one, the soul stones (83) and the nets (99).
        Assert.Equal((45173, 12392, 95), (all.Count, items.Count(item => item.Effects.Count > 0), all.Count(effect => !effects.Contains(effect.EffectId))));
        Assert.Equal(106, items.Single(item => item.Id == 10207).Effects.Count(effect => effect.EffectId == 814));
        Assert.Equal(769, items.Count(item => item.Weapon is not null));
        Assert.Equal(13, types.Count(type => type.SuperTypeId == 2));
        Assert.Equal(15, types.Count(type => type.RawZone is not null));
    }

    [Fact]
    public void TheInstalledClientsItemsAreKeptButTheOneOfAMissingType()
    {
        var client = Installed.Client("3.7.13.17");
        var texts = TextFiles.Open(client);
        var types = ItemTables.ReadTypes(DataTable.ReadById(client, "itemtypes"), texts);
        var (items, skipped) = ItemTables.Kept(ItemTables.ReadItems(DataTable.ById("items", DataTable.ReadWithRegistry(client, "items").Rows), texts, DataTable.ReadWithRegistry(client, "items").Registry), types);

        // 3.7.13.17, the study of the items of 2026-11-14: 21,622 items, 34,569 of type 264, which the client lacks.
        Assert.Equal((21_621, 1, 236), (items.Count, skipped, types.Count));
        Assert.DoesNotContain(items, item => item.Id == 34_569);
        Assert.Equal(items.Select(item => item.Id).Order(), items.Select(item => item.Id));
    }

    private static EffectRecord Like(byte flags = 15, int uid = 0, string mask = "", sbyte duration = 0, float random = 0, short group = 0, byte dispellable = 1, byte delay = 0, string triggers = "", sbyte element = -1, int spell = -1, int triggerDuration = 0, bool displayZero = false, byte shape = 67, byte size = 1, byte minSize = 0, int[]? cells = null, bool stop = false, bool carried = false)
    {
        return new EffectRecord
        {
            EffectId = _keyring.EffectId,
            Flags = flags,
            Uid = uid,
            TargetMask = mask,
            Duration = duration,
            Random = random,
            Group = group,
            Dispellable = dispellable,
            Delay = delay,
            Triggers = triggers,
            Element = element,
            SpellId = spell,
            TriggerDuration = triggerDuration,
            DisplayZero = displayZero,
            Shape = shape,
            Size = size,
            MinSize = minSize,
            Cells = cells ?? [],
            StopAtTarget = stop,
            IncludeCarried = carried,
        };
    }

    private static byte[] Fixture(string name)
    {
        return File.ReadAllBytes(Path.Combine(AppContext.BaseDirectory, "fixtures", "items", name));
    }
}
