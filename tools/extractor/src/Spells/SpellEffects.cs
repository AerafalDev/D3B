using System.Text.Json;
using D3B.Extractor.Code;
using D3B.Extractor.Unity;

namespace D3B.Extractor.Spells;

/// <summary>Reads and writes the effects of a spell's level and their zones.</summary>
/// <remarks>
/// An effect keeps every field but those the client holds the same on every effect of 3.7.14.18: its base effect,
/// target and modifier 0, <c>displayZero</c> false, its spell its level's; one of them otherwise fails the extraction,
/// as the C# version's did (<c>main:docs/client.md</c>, "Effects of a level"). Its <c>order</c>, the list's own, is
/// left out.
/// </remarks>
internal static class SpellEffects
{
    /// <summary>Reads the effects of a list of a level, such as its <c>effects</c>.</summary>
    /// <param name="records">The list's records.</param>
    /// <param name="spell">The level's spell, which each effect must name.</param>
    /// <param name="level">The level, for errors.</param>
    /// <param name="shapes">The client's <c>SpellZoneShape</c>.</param>
    /// <param name="flags">The client's <c>EffectInstanceFlags</c>.</param>
    /// <exception cref="InvalidDataException">An effect holds a field the extractor measured as constant at another value, names another spell, or a zone of a shape its enum does not name.</exception>
    public static IReadOnlyList<SpellEffect> Read(IEnumerable<Fields> records, int spell, int level, NamedEnum shapes, FlagEnum flags)
    {
        return [.. records.Select(record => Read(record, spell, level, shapes, flags))];
    }

    /// <exception cref="InvalidDataException">The effect is not what the extractor measured.</exception>
    public static SpellEffect Read(Fields record, int spell, int level, NamedEnum shapes, FlagEnum flags)
    {
        var uid = record.Int32("effectUid");

        if (record.Int16("baseEffectId") is not 0 || record.Int16("targetId") is not 0 || record.Int16("modificator") is not 0 || record.Boolean("displayZero"))
        {
            throw new InvalidDataException($"Level {level}'s effect {uid} sets a base effect, a target, a modifier or displayZero, which every effect of 3.7.14.18 leaves unset.");
        }

        if (record.Int32("spellId") != spell)
        {
            throw new InvalidDataException($"Level {level}'s effect {uid} names spell {record.Int32("spellId")}, not its level's {spell}.");
        }

        var zone = record.Nested("zoneDescr");
        var shape = zone.Byte("shape");

        return new SpellEffect
        {
            Uid = uid,
            EffectId = record.UInt16("actionId"),
            DiceNum = record.Int32("diceNum"),
            DiceSide = record.Int32("diceSide"),
            Value = record.Int32("value"),
            Duration = record.SByte("duration"),
            Delay = record.Byte("delay"),
            Random = record.Single("random"),
            Group = record.Int16("group"),
            Dispellable = record.Byte("dispellable"),
            TargetMask = record.String("targetMask"),
            Triggers = record.String("triggers"),
            ElementId = record.SByte("effectElement"),
            TriggerDuration = record.Int32("effectTriggerDuration"),
            Flags = flags.Names(record.Byte("m_flags")),
            Zone = new SpellZone
            {
                Shape = shapes.Find(shape) ?? throw new InvalidDataException($"Level {level}'s effect {uid} has a zone of shape {shape}, which {shapes.Name} does not name."),
                Size = zone.Byte("param1"),
                MinSize = zone.Byte("param2"),
                Cells = zone.Int32Array("cellIds"),
                DamageDecreaseStepPercent = zone.SByte("damageDecreaseStepPercent"),
                MaxDamageDecreaseApplyCount = zone.SByte("maxDamageDecreaseApplyCount"),
                StopAtTarget = zone.Boolean("isStopAtTarget"),
                ForcedDirection = zone.SByte("forcedDirection"),
                IncludeCarried = zone.Boolean("includeCarried"),
                OnlyInSightLine = zone.Boolean("onlyAffectIfInSightLine"),
            },
        };
    }

    /// <summary>Writes a list of effects as an array named <paramref name="name"/>.</summary>
    public static void Write(Utf8JsonWriter json, string name, IReadOnlyList<SpellEffect> effects)
    {
        json.WriteStartArray(name);

        foreach (var effect in effects)
        {
            json.WriteStartObject();
            json.WriteNumber("uid", effect.Uid);
            json.WriteNumber("effectId", effect.EffectId);
            json.WriteNumber("diceNum", effect.DiceNum);
            json.WriteNumber("diceSide", effect.DiceSide);
            json.WriteNumber("value", effect.Value);
            json.WriteNumber("duration", effect.Duration);
            json.WriteNumber("delay", effect.Delay);
            json.WriteNumber("random", effect.Random);
            json.WriteNumber("group", effect.Group);
            json.WriteNumber("dispellable", effect.Dispellable);
            json.WriteString("targetMask", effect.TargetMask);
            json.WriteString("triggers", effect.Triggers);
            json.WriteNumber("elementId", effect.ElementId);
            json.WriteNumber("triggerDuration", effect.TriggerDuration);
            json.WriteStartArray("flags");

            foreach (var flag in effect.Flags)
            {
                json.WriteStringValue(flag);
            }

            json.WriteEndArray();
            WriteZone(json, effect.Zone);
            json.WriteEndObject();
        }

        json.WriteEndArray();
    }

    private static void WriteZone(Utf8JsonWriter json, SpellZone zone)
    {
        json.WriteStartObject("zone");
        json.WriteString("shape", zone.Shape);
        json.WriteNumber("size", zone.Size);
        json.WriteNumber("minSize", zone.MinSize);
        json.WriteStartArray("cells");

        foreach (var cell in zone.Cells)
        {
            json.WriteNumberValue(cell);
        }

        json.WriteEndArray();
        json.WriteNumber("damageDecreaseStepPercent", zone.DamageDecreaseStepPercent);
        json.WriteNumber("maxDamageDecreaseApplyCount", zone.MaxDamageDecreaseApplyCount);
        json.WriteBoolean("stopAtTarget", zone.StopAtTarget);
        json.WriteNumber("forcedDirection", zone.ForcedDirection);
        json.WriteBoolean("includeCarried", zone.IncludeCarried);
        json.WriteBoolean("onlyInSightLine", zone.OnlyInSightLine);
        json.WriteEndObject();
    }
}
