using D3B.Extractor.Code;
using D3B.Extractor.Effects;
using D3B.Extractor.Spells;
using D3B.Extractor.States;
using D3B.Extractor.Tests.Unity;
using D3B.Extractor.Texts;
using D3B.Extractor.Unity;
using static D3B.Extractor.Tests.Unity.Trees;

namespace D3B.Extractor.Tests.Spells;

public sealed class SpellTablesTests
{
    private static readonly Text _pression = new() { Fr = "Pression", En = "Pressure", De = "Druck", Es = "Presión", Pt = "Pressão" };
    private static readonly Text _pressionDescription = new() { Fr = "Occasionne des dommages Terre.", En = "Deals Earth damage.", De = "Verursacht Erdschaden.", Es = "Causa daños de tierra.", Pt = "Causa dano de Terra." };

    private static readonly FlagEnum _spellFlags = FlagEnum.From("Test.SpellFlags", [("VerboseCast", 1), ("BypassSummoningLimit", 2)]);
    private static readonly FlagEnum _levelFlags = FlagEnum.From("Test.SpellLevelFlags", [("CastInLine", 1), ("CastTestLos", 4), ("PlayAnimation", 512)]);

    private static readonly SpellEffect _waterDamage = new()
    {
        Uid = 2776,
        EffectId = 96,
        DiceNum = 13,
        DiceSide = 18,
        Value = 0,
        Duration = 0,
        Delay = 0,
        Random = 0,
        Group = 0,
        Dispellable = 1,
        TargetMask = "a,A",
        Triggers = "I",
        ElementId = 3,
        TriggerDuration = 0,
        Flags = ["visibleInTooltip", "visibleInFightLog"],
        Zone = new SpellZone { Shape = "cross", Size = 1, MinSize = 0, Cells = [], DamageDecreaseStepPercent = 10, MaxDamageDecreaseApplyCount = 4, StopAtTarget = false, ForcedDirection = -1, IncludeCarried = true, OnlyInSightLine = false },
    };

    private static readonly SpellEffect _waterCritical = new()
    {
        Uid = 4401,
        EffectId = 96,
        DiceNum = 19,
        DiceSide = 27,
        Value = 0,
        Duration = 0,
        Delay = 0,
        Random = 0,
        Group = 0,
        Dispellable = 1,
        TargetMask = "a,A",
        Triggers = "I",
        ElementId = 4,
        TriggerDuration = 0,
        Flags = ["visibleInTooltip"],
        Zone = new SpellZone { Shape = "point", Size = 1, MinSize = 0, Cells = [], DamageDecreaseStepPercent = 10, MaxDamageDecreaseApplyCount = 4, StopAtTarget = false, ForcedDirection = -1, IncludeCarried = true, OnlyInSightLine = false },
    };

    private static readonly SpellEffect _apLoss = new()
    {
        Uid = 9001,
        EffectId = 168,
        DiceNum = 3958,
        DiceSide = 2,
        Value = 0,
        Duration = -1,
        Delay = 1,
        Random = 33.5f,
        Group = 2,
        Dispellable = 3,
        TargetMask = "a",
        Triggers = "I|TB",
        ElementId = -1,
        TriggerDuration = 1,
        Flags = [],
        Zone = new SpellZone { Shape = "custom", Size = 0, MinSize = 63, Cells = [12, 559], DamageDecreaseStepPercent = 0, MaxDamageDecreaseApplyCount = 0, StopAtTarget = true, ForcedDirection = 5, IncludeCarried = false, OnlyInSightLine = true },
    };

    private static readonly SpellLevel _first = new()
    {
        Id = 1001,
        ApCost = 4,
        MinRange = 1,
        Range = 2,
        CriticalHitProbability = 10,
        MaxStack = 0,
        MaxCastPerTurn = 0,
        MaxCastPerTarget = 1,
        MaxGlobalCastPerTurn = 0,
        MaxGlobalCastPerTarget = 0,
        MinCastInterval = 0,
        InitialCooldown = 0,
        GlobalCooldown = 0,
        MinPlayerLevel = 0,
        StatesCriterion = null,
        IgnorePrisonGlyph = false,
        Flags = ["castTestLos", "playAnimation"],
        Effects = [_waterDamage],
        CriticalEffects = [_waterCritical],
    };

    private static readonly SpellLevel _second = new()
    {
        Id = 1002,
        ApCost = 3,
        MinRange = 0,
        Range = 6,
        CriticalHitProbability = -1,
        MaxStack = -1,
        MaxCastPerTurn = 2,
        MaxCastPerTarget = 0,
        MaxGlobalCastPerTurn = 1,
        MaxGlobalCastPerTarget = 1,
        MinCastInterval = 3,
        InitialCooldown = -1,
        GlobalCooldown = 3,
        MinPlayerLevel = 100,
        StatesCriterion = "HS=7105|HS=7106",
        IgnorePrisonGlyph = true,
        Flags = ["castInLine"],
        Effects = [_apLoss],
        CriticalEffects = [],
    };

    private static readonly Spell _spell = new() { Id = 201, Name = _pression, Description = _pressionDescription, Flags = ["verboseCast"], IconId = 201, Levels = [_first, _second] };
    private static readonly SpellLevel _only = new()
    {
        Id = 87625,
        ApCost = 0,
        MinRange = 0,
        Range = 0,
        CriticalHitProbability = 0,
        MaxStack = 0,
        MaxCastPerTurn = 0,
        MaxCastPerTarget = 0,
        MaxGlobalCastPerTurn = 0,
        MaxGlobalCastPerTarget = 0,
        MinCastInterval = 0,
        InitialCooldown = 0,
        GlobalCooldown = 0,
        MinPlayerLevel = 0,
        StatesCriterion = null,
        IgnorePrisonGlyph = false,
        Flags = [],
        Effects = [],
        CriticalEffects = [],
    };

    private static readonly Spell _unnamed = new() { Id = 32763, Name = null, Description = null, Flags = [], IconId = 0, Levels = [_only] };

    [Fact]
    public void SpellsAndTheirLevelsAreWrittenAsTheAppReadsThem()
    {
        // The app's own tests read the same fixture (src-tauri/src/data/fight/).
        Assert.Equal(Fixture("spells.json"), SpellTables.WriteSpells([_spell, _unnamed]));
    }

    [Fact]
    public void ALevelIsReadFieldByField()
    {
        var levels = SpellTables.ReadLevels([LevelRecord(1002, 201, 2, criterion: "HS=7105|HS=7106")], _levelFlags, SpellEffectsTests.Shapes, SpellEffectsTests.Flags);
        var (spell, grade, level) = levels[1002];

        Assert.Equal((201, 2), (spell, grade));
        Assert.Equal((1002, 3, 0, 6, -1, -1), (level.Id, level.ApCost, level.MinRange, level.Range, level.CriticalHitProbability, level.MaxStack));
        Assert.Equal((2, 0, 1, 1, 3, -1, 3, 100), (level.MaxCastPerTurn, level.MaxCastPerTarget, level.MaxGlobalCastPerTurn, level.MaxGlobalCastPerTarget, level.MinCastInterval, level.InitialCooldown, level.GlobalCooldown, level.MinPlayerLevel));
        Assert.Equal(("HS=7105|HS=7106", true), (level.StatesCriterion, level.IgnorePrisonGlyph));
        Assert.Equal(["castInLine"], level.Flags);
        Assert.Equal([2006, 2007], level.Effects.Select(effect => effect.Uid));
        Assert.Equal((5403, "point"), (Assert.Single(level.CriticalEffects).Uid, level.CriticalEffects[0].Zone.Shape));
        Assert.Null(SpellTables.ReadLevels([LevelRecord(1002, 201, 2, criterion: "")], _levelFlags, SpellEffectsTests.Shapes, SpellEffectsTests.Flags)[1002].Level.StatesCriterion);
    }

    [Fact]
    public void ASpellKeepsItsLevelsInGradesOrderAndTheLevelsOfNoSpellAreCounted()
    {
        var levels = SpellTables.ReadLevels([LevelRecord(1002, 201, 2), LevelRecord(1001, 201, 1), LevelRecord(9, 77, 1)], _levelFlags, SpellEffectsTests.Shapes, SpellEffectsTests.Flags);
        var texts = new Dictionary<long, Text> { [64658] = _pression, [618571] = _pressionDescription };
        var (spells, orphans) = SpellTables.ReadSpells([SpellRecord(201, 64658, [1001, 1002])], levels, texts.GetValueOrDefault, _spellFlags, new HashSet<int> { 201 });
        var spell = Assert.Single(spells);
        var (undescribed, _) = SpellTables.ReadSpells([SpellRecord(201, 64658, [1001, 1002])], levels, texts.GetValueOrDefault, _spellFlags, new HashSet<int>());

        Assert.Equal((201, "Pression", "Occasionne des dommages Terre.", 201), (spell.Id, spell.Name?.Fr, spell.Description?.Fr, spell.IconId));
        Assert.Null(undescribed[0].Description);
        Assert.Equal(["verboseCast"], spell.Flags);
        Assert.Equal([1001, 1002], spell.Levels.Select(level => level.Id));
        Assert.Equal(1, orphans);
    }

    [Fact]
    public void ABreedsSpellWithoutADescriptionIsRefused()
    {
        var levels = SpellTables.ReadLevels([LevelRecord(1001, 201, 1)], _levelFlags, SpellEffectsTests.Shapes, SpellEffectsTests.Flags);
        var error = Assert.Throws<InvalidDataException>(() => SpellTables.ReadSpells([SpellRecord(201, 64658, [1001])], levels, id => id is 64658 ? _pression : null, _spellFlags, new HashSet<int> { 201 }));

        Assert.Equal("Spell description of spell 201 names text 0.", error.Message);
    }

    [Fact]
    public void ALevelLackingOfAnotherSpellOutOfOrderOrListedTwiceIsRefused()
    {
        var levels = SpellTables.ReadLevels([LevelRecord(1001, 201, 1), LevelRecord(1002, 201, 2), LevelRecord(9, 77, 1)], _levelFlags, SpellEffectsTests.Shapes, SpellEffectsTests.Flags);

        Assert.Equal("Spell 201 has no level.", Assert.Throws<InvalidDataException>(() => SpellTables.LevelsOf(201, [], levels, [])).Message);
        Assert.Equal("Spell 201 lists level 5, which the client lacks.", Assert.Throws<InvalidDataException>(() => SpellTables.LevelsOf(201, [5], levels, [])).Message);
        Assert.Equal("Spell 201 lists level 9 as its grade 1, which is grade 1 of spell 77.", Assert.Throws<InvalidDataException>(() => SpellTables.LevelsOf(201, [9], levels, [])).Message);
        Assert.Equal("Spell 201 lists level 1002 as its grade 1, which is grade 2 of spell 201.", Assert.Throws<InvalidDataException>(() => SpellTables.LevelsOf(201, [1002, 1001], levels, [])).Message);
        Assert.Equal("Level 1001 is listed twice.", Assert.Throws<InvalidDataException>(() => SpellTables.LevelsOf(201, [1001], levels, [1001])).Message);
    }

    [Fact]
    public void ALevelHeldTwiceIsRefused()
    {
        var error = Assert.Throws<InvalidDataException>(() => SpellTables.ReadLevels([LevelRecord(1001, 201, 1), LevelRecord(1001, 201, 2)], _levelFlags, SpellEffectsTests.Shapes, SpellEffectsTests.Flags));

        Assert.Equal("The spell levels hold 1001 twice.", error.Message);
    }

    [Fact]
    public void AStateNamingALevelTheSpellsLackIsCountedAndASpellHeldTwiceRefused()
    {
        Effect[] effects = [Effect(96), Effect(168)];

        SpellState State(int id, int? level)
        {
            return new SpellState { Id = id, Name = _pression, Description = null, Flags = [], Effects = [], Icon = null, SpellLevelId = level };
        }

        Assert.Equal(1, SpellTables.Checked([_spell], effects, [State(1, 1002), State(2, 4), State(3, null)]));
        Assert.Throws<InvalidDataException>(() => SpellTables.Checked([_spell, _spell], effects, []));
    }

    [Fact]
    public void AnEffectTheEffectsLackOrAnEffectsUidHeldTwiceIsRefused()
    {
        var lacking = Assert.Throws<InvalidDataException>(() => SpellTables.Checked([_spell], [Effect(96)], []));
        var twice = new Spell { Id = 7, Name = null, Description = null, Flags = [], IconId = 0, Levels = [new SpellLevel { Id = 5, ApCost = 0, MinRange = 0, Range = 0, CriticalHitProbability = 0, MaxStack = 0, MaxCastPerTurn = 0, MaxCastPerTarget = 0, MaxGlobalCastPerTurn = 0, MaxGlobalCastPerTarget = 0, MinCastInterval = 0, InitialCooldown = 0, GlobalCooldown = 0, MinPlayerLevel = 0, StatesCriterion = null, IgnorePrisonGlyph = false, Flags = [], Effects = [_apLoss], CriticalEffects = [] }] };

        Assert.Equal("A level's effect 9001 is effect 168, which effects.json lacks.", lacking.Message);
        Assert.Throws<InvalidDataException>(() => SpellTables.Checked([_spell, twice], [Effect(96), Effect(168)], []));
    }

    [Fact]
    public void TheInstalledClientsSpellsAreAsMeasured()
    {
        var client = Installed.Client("3.7.14.18");
        var texts = TextFiles.Open(client);

        using var code = ClientCode.Open(client);

        var levels = SpellTables.ReadLevels(DataTable.ReadById(client, "spelllevels"), code.FlagEnum("SpellLevelFlags"), code.NamedEnum("SpellZoneShape"), code.FlagEnum("EffectInstanceFlags"));
        var (spells, orphans) = SpellTables.ReadSpells(DataTable.ReadById(client, "spells"), levels, texts.Name, code.FlagEnum("SpellFlags"), new HashSet<int>());
        var states = StateTables.ReadStates(DataTable.ReadById(client, "spellstates"), texts.Name);
        var effects = EffectTables.ReadEffects(DataTable.ReadById(client, "effects"), texts.Name, code.NamedEnum("ActionId"));
        var kept = spells.SelectMany(spell => spell.Levels).ToList();

        // 3.7.14.18, measured for format 7 (docs/data.md): 17,006 spells, one without a name, 34,318 levels of which 69 of
        // no spell; 2 states name a level the client lacks; a criterion on states on 2,409 levels kept, 2,411 in all.
        Assert.Equal((17006, 34249, 69), (spells.Count, spells.Sum(spell => spell.Levels.Count), orphans));
        Assert.Equal([32763], spells.Where(spell => spell.Name is null).Select(spell => spell.Id));
        Assert.Equal(2, SpellTables.Checked(spells, effects, states));
        Assert.Equal(2409, kept.Count(level => level.StatesCriterion is not null));

        // Their effects: 126,308, 25,287 of them critical, of 26 shapes; a custom or whole map's zone lists cells on 12,712.
        Assert.Equal((126308, 25287), (kept.Sum(level => level.Effects.Count + level.CriticalEffects.Count), kept.Sum(level => level.CriticalEffects.Count)));
        Assert.Equal(26, kept.SelectMany(level => level.Effects.Concat(level.CriticalEffects)).Select(effect => effect.Zone.Shape).Distinct().Count());
        Assert.Equal(12712, kept.SelectMany(level => level.Effects.Concat(level.CriticalEffects)).Count(effect => effect.Zone.Cells.Count > 0));
    }

    // A level's record as the client lays it out (3.7.14.18), the fields the extractor leaves out left out.
    private static Effect Effect(int id)
    {
        return new Effect { Id = id, Action = null, Description = null, CharacteristicId = 0, Operator = null, CategoryId = 0, ElementId = -1, BonusType = 0, Boost = false, Active = false, UseInFight = true, InPercent = false, Priority = 0, PowerRate = 1, OppositeId = null };
    }

    private static Fields LevelRecord(int id, int spell, int grade, string criterion = "HS=7105|HS=7106")
    {
        var tree = TypeTree.Build("SpellLevelData",
        [
            Node(0, "SpellLevelData", "Base"),
            Node(1, "UInt16", "m_flags", 2, align: true),
            Node(1, "int", "id", 4),
            Node(1, "int", "spellId", 4),
            Node(1, "int", "grade", 4),
            Node(1, "SInt16", "apCost", 2),
            Node(1, "UInt8", "minRange", 1),
            Node(1, "UInt8", "range", 1),
            Node(1, "SInt16", "criticalHitProbability", 2),
            Node(1, "SInt8", "maxStack", 1),
            Node(1, "SInt8", "maxCastPerTurn", 1),
            Node(1, "UInt8", "maxCastPerTarget", 1),
            Node(1, "UInt8", "maxGlobalCastPerTurn", 1),
            Node(1, "UInt8", "maxGlobalCastPerTarget", 1),
            Node(1, "UInt8", "minCastInterval", 1),
            Node(1, "SInt8", "initialCooldown", 1),
            Node(1, "SInt8", "globalCooldown", 1),
            Node(1, "SInt16", "minPlayerLevel", 2),
            .. Trees.String(1, "statesCriterion"),
            Node(1, "UInt8", "ignorePrisonGlyph", 1, align: true),
            .. Effects("effects"),
            .. Effects("criticalEffect"),
        ]);
        var bytes = new ObjectBytes();

        bytes.Raw(BitConverter.GetBytes((ushort)1));
        bytes.Align();
        bytes.Int32(id);
        bytes.Int32(spell);
        bytes.Int32(grade);
        bytes.Raw(BitConverter.GetBytes((short)3));
        bytes.Byte(0);
        bytes.Byte(6);
        bytes.Raw(BitConverter.GetBytes((short)-1));
        bytes.Byte(0xFF);
        bytes.Byte(2);
        bytes.Byte(0);
        bytes.Byte(1);
        bytes.Byte(1);
        bytes.Byte(3);
        bytes.Byte(0xFF);
        bytes.Byte(3);
        bytes.Raw(BitConverter.GetBytes((short)100));
        bytes.String(criterion);
        bytes.Byte(1);
        bytes.Align();
        bytes.Int32(2);
        new EffectRecord { Uid = (id * 2) + 2, SpellId = spell }.Write(bytes);
        new EffectRecord { Uid = (id * 2) + 3, SpellId = spell }.Write(bytes);
        bytes.Int32(1);
        new EffectRecord { Uid = 4401 + id, SpellId = spell, Shape = 80 }.Write(bytes);

        return Read(bytes, tree);
    }

    private static IEnumerable<FlatNode> Effects(string name)
    {
        return [Node(1, "vector", name), Array(2, align: true), Node(3, "int", "size", 4), Node(3, "EffectInstanceDice", "data"), .. EffectRecord.Nodes(4)];
    }

    private static Fields SpellRecord(int id, int nameId, int[] levels)
    {
        var tree = TypeTree.Build("SpellData",
        [
            Node(0, "SpellData", "Base"),
            Node(1, "int", "m_flags", 4),
            Node(1, "int", "id", 4),
            Node(1, "int", "nameId", 4),
            Node(1, "int", "descriptionId", 4),
            Node(1, "SInt16", "iconId", 2, align: true),
            .. Vector(1, "spellLevels", "int", 4),
        ]);
        var bytes = new ObjectBytes();

        bytes.Int32(1);
        bytes.Int32(id);
        bytes.Int32(nameId);
        bytes.Int32(618571);
        bytes.Raw(BitConverter.GetBytes((short)id));
        bytes.Align();
        bytes.Int32(levels.Length);

        foreach (var level in levels)
        {
            bytes.Int32(level);
        }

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
        return File.ReadAllBytes(Path.Combine(AppContext.BaseDirectory, "fixtures", "spells", name));
    }
}
