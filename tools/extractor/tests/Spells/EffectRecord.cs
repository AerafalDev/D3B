using D3B.Extractor.Tests.Unity;
using D3B.Extractor.Unity;
using static D3B.Extractor.Tests.Unity.Trees;

namespace D3B.Extractor.Tests.Spells;

/// <summary>An effect of a level as the client lays it out (3.7.14.18), its fields in an order of the test's, each with a value a test may change.</summary>
internal sealed class EffectRecord
{
    public int Uid { get; init; } = 2776;

    public int EffectId { get; init; } = 98;

    public int SpellId { get; init; } = 201;

    public int DiceNum { get; init; } = 13;

    public int DiceSide { get; init; } = 18;

    public int Value { get; init; }

    public float Random { get; init; }

    public short BaseEffectId { get; init; }

    public short TargetId { get; init; }

    public short Modificator { get; init; }

    public short Group { get; init; }

    public byte Flags { get; init; } = 79;

    public byte Dispellable { get; init; } = 1;

    public byte Delay { get; init; }

    public sbyte Duration { get; init; }

    public sbyte Element { get; init; } = 4;

    public bool DisplayZero { get; init; }

    public string TargetMask { get; init; } = "a,A";

    public string Triggers { get; init; } = "I";

    public int TriggerDuration { get; init; }

    public byte Shape { get; init; } = 88;

    public byte Size { get; init; } = 1;

    public byte MinSize { get; init; }

    public int[] Cells { get; init; } = [];

    public bool IncludeCarried { get; init; } = true;

    public bool StopAtTarget { get; init; }

    /// <summary>The nodes of an effect's fields, children of a node at <paramref name="level"/> - 1.</summary>
    public static IEnumerable<FlatNode> Nodes(int level)
    {
        return
        [
            Node(level, "int", "effectUid", 4),
            Node(level, "int", "order", 4),
            Node(level, "int", "spellId", 4),
            Node(level, "int", "effectTriggerDuration", 4),
            Node(level, "int", "value", 4),
            Node(level, "int", "diceNum", 4),
            Node(level, "int", "diceSide", 4),
            Node(level, "float", "random", 4),
            Node(level, "SInt16", "baseEffectId", 2),
            Node(level, "UInt16", "actionId", 2),
            Node(level, "SInt16", "targetId", 2),
            Node(level, "SInt16", "group", 2),
            Node(level, "SInt16", "modificator", 2),
            Node(level, "UInt8", "m_flags", 1),
            Node(level, "UInt8", "dispellable", 1),
            Node(level, "UInt8", "delay", 1),
            Node(level, "SInt8", "duration", 1),
            Node(level, "SInt8", "effectElement", 1),
            Node(level, "UInt8", "displayZero", 1, align: true),
            .. Trees.String(level, "targetMask"),
            .. Trees.String(level, "triggers"),
            Node(level, "SpellZoneDescription", "zoneDescr"),
            .. Vector(level + 1, "cellIds", "int", 4),
            Node(level + 1, "UInt8", "shape", 1),
            Node(level + 1, "UInt8", "param1", 1),
            Node(level + 1, "UInt8", "param2", 1),
            Node(level + 1, "SInt8", "damageDecreaseStepPercent", 1),
            Node(level + 1, "SInt8", "maxDamageDecreaseApplyCount", 1),
            Node(level + 1, "UInt8", "isStopAtTarget", 1),
            Node(level + 1, "SInt8", "forcedDirection", 1),
            Node(level + 1, "UInt8", "includeCarried", 1),
            Node(level + 1, "UInt8", "onlyAffectIfInSightLine", 1, align: true),
        ];
    }

    /// <summary>Reads one effect alone, as the root of its own tree.</summary>
    public static Fields Read(EffectRecord effect)
    {
        var tree = TypeTree.Build("EffectInstanceDice", [Node(0, "EffectInstanceDice", "Base"), .. Nodes(1)]);
        var bytes = new ObjectBytes();

        effect.Write(bytes);

        var data = bytes.ToArray();
        var reader = new ObjectReader(data, tree);
        var fields = Fields.Read(ref reader, 0, tree.Name);

        reader.ExpectEnd();

        return fields;
    }

    /// <summary>Writes the effect's bytes in the order of <see cref="Nodes"/>.</summary>
    public void Write(ObjectBytes bytes)
    {
        bytes.Int32(Uid);
        bytes.Int32(0);
        bytes.Int32(SpellId);
        bytes.Int32(TriggerDuration);
        bytes.Int32(Value);
        bytes.Int32(DiceNum);
        bytes.Int32(DiceSide);
        bytes.Single(Random);
        bytes.Raw(BitConverter.GetBytes(BaseEffectId));
        bytes.Raw(BitConverter.GetBytes((ushort)EffectId));
        bytes.Raw(BitConverter.GetBytes(TargetId));
        bytes.Raw(BitConverter.GetBytes(Group));
        bytes.Raw(BitConverter.GetBytes(Modificator));
        bytes.Byte(Flags);
        bytes.Byte(Dispellable);
        bytes.Byte(Delay);
        bytes.Byte((byte)Duration);
        bytes.Byte((byte)Element);
        bytes.Byte(DisplayZero ? (byte)1 : (byte)0);
        bytes.Align();
        bytes.String(TargetMask);
        bytes.String(Triggers);
        bytes.Int32(Cells.Length);

        foreach (var cell in Cells)
        {
            bytes.Int32(cell);
        }

        bytes.Byte(Shape);
        bytes.Byte(Size);
        bytes.Byte(MinSize);
        bytes.Byte(10);
        bytes.Byte(4);
        bytes.Byte(StopAtTarget ? (byte)1 : (byte)0);
        bytes.Byte(0xFF);
        bytes.Byte(IncludeCarried ? (byte)1 : (byte)0);
        bytes.Byte(0);
        bytes.Align();
    }
}
