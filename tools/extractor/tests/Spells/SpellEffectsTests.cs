using D3B.Extractor.Code;
using D3B.Extractor.Spells;

namespace D3B.Extractor.Tests.Spells;

public sealed class SpellEffectsTests
{
    internal static readonly NamedEnum Shapes = NamedEnum.From("Test.SpellZoneShape", [("Point", 80), ("Cross", 88), ("Custom", 59)]);
    internal static readonly FlagEnum Flags = FlagEnum.From("Test.EffectInstanceFlags", [("VisibleInTooltip", 1), ("VisibleInBuffUi", 2), ("VisibleInFightLog", 4), ("VisibleOnTerrain", 8), ("GroundMarkVisible", 64)]);

    [Fact]
    public void AnEffectIsReadFieldByFieldWithItsZone()
    {
        var record = new EffectRecord { Duration = -1, Delay = 2, Random = 33.5f, Group = 3, Dispellable = 3, TriggerDuration = 1, Shape = 59, Size = 0, MinSize = 63, Cells = [12, 559] };
        var effect = SpellEffects.Read(EffectRecord.Read(record), 201, 1001, Shapes, Flags);

        Assert.Equal((2776, 98, 13, 18, 0), (effect.Uid, effect.EffectId, effect.DiceNum, effect.DiceSide, effect.Value));
        Assert.Equal((-1, 2, 33.5f, 3, 3, 1), (effect.Duration, effect.Delay, effect.Random, effect.Group, effect.Dispellable, effect.TriggerDuration));
        Assert.Equal(("a,A", "I", 4), (effect.TargetMask, effect.Triggers, effect.ElementId));
        Assert.Equal(["visibleInTooltip", "visibleInBuffUi", "visibleInFightLog", "visibleOnTerrain", "groundMarkVisible"], effect.Flags);
        Assert.Equal(("custom", 0, 63), (effect.Zone.Shape, effect.Zone.Size, effect.Zone.MinSize));
        Assert.Equal([12, 559], effect.Zone.Cells);
        Assert.Equal((10, 4, false, -1, true, false), (effect.Zone.DamageDecreaseStepPercent, effect.Zone.MaxDamageDecreaseApplyCount, effect.Zone.StopAtTarget, effect.Zone.ForcedDirection, effect.Zone.IncludeCarried, effect.Zone.OnlyInSightLine));
    }

    [Fact]
    public void AFieldMeasuredConstantAtAnotherValueIsRefused()
    {
        var baseEffect = Assert.Throws<InvalidDataException>(() => SpellEffects.Read(EffectRecord.Read(new EffectRecord { BaseEffectId = 5 }), 201, 1001, Shapes, Flags));

        Assert.Equal("Level 1001's effect 2776 sets a base effect, a target, a modifier or displayZero, which every effect of 3.7.14.18 leaves unset.", baseEffect.Message);
        Assert.Throws<InvalidDataException>(() => SpellEffects.Read(EffectRecord.Read(new EffectRecord { TargetId = 1 }), 201, 1001, Shapes, Flags));
        Assert.Throws<InvalidDataException>(() => SpellEffects.Read(EffectRecord.Read(new EffectRecord { Modificator = 1 }), 201, 1001, Shapes, Flags));
        Assert.Throws<InvalidDataException>(() => SpellEffects.Read(EffectRecord.Read(new EffectRecord { DisplayZero = true }), 201, 1001, Shapes, Flags));
    }

    [Fact]
    public void AnEffectOfAnotherSpellOrAZoneOfAShapeTheEnumDoesNotNameIsRefused()
    {
        var spell = Assert.Throws<InvalidDataException>(() => SpellEffects.Read(EffectRecord.Read(new EffectRecord { SpellId = 77 }), 201, 1001, Shapes, Flags));
        var shape = Assert.Throws<InvalidDataException>(() => SpellEffects.Read(EffectRecord.Read(new EffectRecord { Shape = 1 }), 201, 1001, Shapes, Flags));

        Assert.Equal("Level 1001's effect 2776 names spell 77, not its level's 201.", spell.Message);
        Assert.Equal("Level 1001's effect 2776 has a zone of shape 1, which Test.SpellZoneShape does not name.", shape.Message);
    }
}
