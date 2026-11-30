using D3B.Extractor.Code;
using D3B.Extractor.Effects;
using D3B.Extractor.Tests.Unity;
using D3B.Extractor.Texts;
using D3B.Extractor.Unity;
using static D3B.Extractor.Tests.Unity.Trees;

namespace D3B.Extractor.Tests.Effects;

public sealed class EffectTablesTests
{
    private static readonly Text _water = new() { Fr = "#1{~1~2 à }#2 (dommages Eau)", En = "#1{~1~2 to }#2 (Water damage)", De = "#1{~1~2 bis }#2 (Wasserschaden)", Es = "#1{~1~2 a }#2 (daños de agua)", Pt = "#1{~1~2 a }#2 (dano de Água)" };
    private static readonly Text _ap = new() { Fr = "PA", En = "AP", De = "AP", Es = "PA", Pt = "PA" };

    private static readonly NamedEnum _actions = NamedEnum.From("Test.ActionId", [("CharacterLifePointsLostFromWater", 96), ("CharacterBoostActionPoints", 111), ("CharacterDeboostActionPoints", 168)]);

    private static readonly Effect _waterDamage = new()
    {
        Id = 96,
        Action = "characterLifePointsLostFromWater",
        Description = _water,
        CharacteristicId = 0,
        Operator = null,
        CategoryId = 2,
        ElementId = 3,
        BonusType = 0,
        Boost = false,
        Active = false,
        UseInFight = true,
        InPercent = false,
        Priority = 400,
        PowerRate = 2,
        OppositeId = null,
    };

    private static readonly Effect _apBoost = new()
    {
        Id = 111,
        Action = "characterBoostActionPoints",
        Description = null,
        CharacteristicId = 1,
        Operator = "+",
        CategoryId = 1,
        ElementId = -1,
        BonusType = 1,
        Boost = true,
        Active = true,
        UseInFight = false,
        InPercent = false,
        Priority = 12,
        PowerRate = 0.5f,
        OppositeId = 168,
    };

    private static readonly Effect _apLoss = new()
    {
        Id = 168,
        Action = null,
        Description = null,
        CharacteristicId = 1,
        Operator = "-",
        CategoryId = 1,
        ElementId = -1,
        BonusType = -1,
        Boost = false,
        Active = true,
        UseInFight = false,
        InPercent = true,
        Priority = 13,
        PowerRate = 0.5f,
        OppositeId = 111,
    };

    private static readonly Characteristic _actionPoints = new() { Id = 1, Keyword = "actionPoints", Name = _ap, CategoryId = 2 };
    private static readonly Characteristic _hunter = new() { Id = 109, Keyword = "hunter", Name = null, CategoryId = 1 };

    [Fact]
    public void EffectsAndCharacteristicsAreWrittenAsTheAppReadsThem()
    {
        // The app's own tests read the same fixtures (src-tauri/src/data/fight/).
        Assert.Equal(Fixture("effects.json"), EffectTables.WriteEffects([_waterDamage, _apBoost, _apLoss]));
        Assert.Equal(Fixture("characteristics.json"), EffectTables.WriteCharacteristics([_actionPoints, _hunter]));
    }

    [Fact]
    public void AnEffectIsReadFieldByFieldWithItsActionsName()
    {
        var texts = new Dictionary<long, Text> { [1102896] = _water };
        var effects = EffectTables.ReadEffects([EffectRecord(111, 0, 1, "+", 168), EffectRecord(96, 1102896, 0, "", 0)], id => id is 0 ? null : texts[id], _actions);

        Assert.Equal([96, 111], effects.Select(effect => effect.Id));
        Assert.Equal(("characterLifePointsLostFromWater", "#1{~1~2 à }#2 (dommages Eau)", null, null), (effects[0].Action, effects[0].Description?.Fr, effects[0].Operator, effects[0].OppositeId));
        Assert.Equal((2, 3, 0, false, true), (effects[0].CategoryId, effects[0].ElementId, effects[0].BonusType, effects[0].Boost, effects[0].UseInFight));
        Assert.Equal((1, "+", 168, 1, true, true, 12, 0.5f), (effects[1].CharacteristicId, effects[1].Operator, effects[1].OppositeId, effects[1].BonusType, effects[1].Boost, effects[1].Active, effects[1].Priority, effects[1].PowerRate));
    }

    [Fact]
    public void AnEffectOfAnActionTheCodeDoesNotNameKeepsItsIdWithoutAction()
    {
        // Effects 2048 and 4074 to 4076 on 3.7.14.18.
        var effect = Assert.Single(EffectTables.ReadEffects([EffectRecord(2048, 0, 0, "", 0)], _ => null, _actions));

        Assert.Equal((2048, null), (effect.Id, effect.Action));
    }

    [Fact]
    public void AnOperatorTheExtractorDoesNotKnowIsRefused()
    {
        var error = Assert.Throws<InvalidDataException>(() => EffectTables.ReadEffects([EffectRecord(111, 0, 1, "*", 0)], _ => null, _actions));

        Assert.Equal("Effect 111 changes its characteristic by '*', where the extractor knows +, - and /.", error.Message);
    }

    [Fact]
    public void ACharacteristicIsReadWithItsKeywordAndRefusedWithoutOne()
    {
        var characteristic = Assert.Single(EffectTables.ReadCharacteristics([CharacteristicRecord(1, "actionPoints", 1143880)], id => id is 1143880 ? _ap : null));

        Assert.Equal((1, "actionPoints", "PA", 2), (characteristic.Id, characteristic.Keyword, characteristic.Name?.Fr, characteristic.CategoryId));
        Assert.Throws<InvalidDataException>(() => EffectTables.ReadCharacteristics([CharacteristicRecord(1, "", 1143880)], _ => null));
    }

    [Fact]
    public void AnEffectNamingACharacteristicTheClientLacksIsCountedAndKept()
    {
        // Characteristic 0, the hit points, which the water damage names as none: the fixture's table lacks it.
        Assert.Equal(1, EffectTables.Checked([_waterDamage, _apBoost, _apLoss], [_actionPoints]));
        Assert.Equal(0, EffectTables.Checked([_apBoost, _apLoss], [_actionPoints]));
    }

    [Fact]
    public void AMissingOppositeOrAnIdOrKeywordHeldTwiceIsRefused()
    {
        var orphan = Assert.Throws<InvalidDataException>(() => EffectTables.Checked([_apBoost], [_actionPoints]));
        var keyword = Assert.Throws<InvalidDataException>(() => EffectTables.Checked([_apBoost, _apLoss], [_actionPoints, _hunter, new Characteristic { Id = 2, Keyword = "hunter", Name = null, CategoryId = 1 }]));

        Assert.Equal("Effect 111's opposite is effect 168, which the client lacks.", orphan.Message);
        Assert.Equal("The characteristics hold keyword hunter twice.", keyword.Message);
        Assert.Throws<InvalidDataException>(() => EffectTables.Checked([_waterDamage, _waterDamage], [_actionPoints]));
        Assert.Throws<InvalidDataException>(() => EffectTables.Checked([_waterDamage], [_actionPoints, _actionPoints]));
    }

    [Fact]
    public void TheInstalledClientsEffectsAreAsMeasured()
    {
        var client = Installed.Client("3.7.14.18");
        var texts = TextFiles.Open(client);

        using var code = ClientCode.Open(client);

        var effects = EffectTables.ReadEffects(DataTable.ReadById(client, "effects"), texts.Name, code.NamedEnum("ActionId"));
        var characteristics = EffectTables.ReadCharacteristics(DataTable.ReadById(client, "characteristics"), texts.Find);

        // 3.7.14.18, measured for format 7 (docs/data.md): 884 effects, 4 of an action ActionId does not name, 6 naming a
        // characteristic the client lacks, 27 without a description, 146 with an opposite; 123 characteristics, 2 without a
        // name in every language.
        Assert.Equal((884, 123), (effects.Count, characteristics.Count));
        Assert.Equal([2048, 4074, 4075, 4076], effects.Where(effect => effect.Action is null).Select(effect => effect.Id));
        Assert.Equal((27, 146), (effects.Count(effect => effect.Description is null), effects.Count(effect => effect.OppositeId is not null)));
        Assert.Equal([17, 109], characteristics.Where(characteristic => characteristic.Name is null).Select(characteristic => characteristic.Id));
        Assert.Equal(6, EffectTables.Checked(effects, characteristics));
    }

    // An effect's record as the client lays it out (3.7.14.18), the fields the extractor leaves out left out.
    private static Fields EffectRecord(int id, int descriptionId, int characteristic, string characteristicOperator, int opposite)
    {
        var tree = TypeTree.Build("EffectData",
        [
            Node(0, "EffectData", "Base"),
            Node(1, "int", "id", 4),
            Node(1, "int", "descriptionId", 4),
            Node(1, "int", "characteristic", 4),
            .. Trees.String(1, "characteristicOperator"),
            Node(1, "int", "category", 4),
            Node(1, "int", "elementId", 4),
            Node(1, "SInt8", "bonusType", 1),
            Node(1, "UInt8", "boost", 1),
            Node(1, "UInt8", "active", 1),
            Node(1, "UInt8", "useInFight", 1),
            Node(1, "UInt8", "isInPercent", 1, align: true),
            Node(1, "int", "effectPriority", 4),
            Node(1, "float", "effectPowerRate", 4),
            Node(1, "int", "oppositeId", 4),
        ]);
        var boost = characteristicOperator is "+";
        var bytes = new ObjectBytes();

        bytes.Int32(id);
        bytes.Int32(descriptionId);
        bytes.Int32(characteristic);
        bytes.String(characteristicOperator);
        bytes.Int32(boost ? 1 : 2);
        bytes.Int32(boost ? -1 : 3);
        bytes.Byte(boost ? (byte)1 : (byte)0);
        bytes.Byte(boost ? (byte)1 : (byte)0);
        bytes.Byte(boost ? (byte)1 : (byte)0);
        bytes.Byte(1);
        bytes.Byte(0);
        bytes.Align();
        bytes.Int32(boost ? 12 : 400);
        bytes.Single(boost ? 0.5f : 2);
        bytes.Int32(opposite);

        return Read(bytes, tree);
    }

    private static Fields CharacteristicRecord(int id, string keyword, int nameId)
    {
        var tree = TypeTree.Build("CharacteristicData",
        [
            Node(0, "CharacteristicData", "Base"),
            Node(1, "int", "id", 4),
            .. Trees.String(1, "keyword"),
            Node(1, "int", "nameId", 4),
            Node(1, "int", "categoryId", 4),
        ]);
        var bytes = new ObjectBytes();

        bytes.Int32(id);
        bytes.String(keyword);
        bytes.Int32(nameId);
        bytes.Int32(2);

        return Read(bytes, tree);
    }

    private static Fields Read(ObjectBytes bytes, TypeTree tree)
    {
        var data = bytes.ToArray();
        var reader = new ObjectReader(data, tree);
        var fields = Fields.Read(ref reader, 0, tree.Name);

        reader.ExpectEnd();

        return fields;
    }

    private static byte[] Fixture(string name)
    {
        return File.ReadAllBytes(Path.Combine(AppContext.BaseDirectory, "fixtures", "effects", name));
    }
}
