using D3B.Extractor.Code;
using D3B.Extractor.Items;
using D3B.Extractor.Texts;
using D3B.Extractor.Unity;

namespace D3B.Extractor.Effects;

/// <summary>The effects and the characteristics of the data folder: <c>effects.json</c> and <c>characteristics.json</c>.</summary>
/// <remarks>
/// Format 7's base, which the spells, the states and the items name (the owner, 2026-11-30): an effect keeps what says
/// what it does, so that the fight workstream classes each spell in Rust (damage, heal, boost, summon) for the fight
/// AI's settings. Its icon and how the tooltips and sets display it are left out.
/// </remarks>
internal static class EffectTables
{
    /// <summary>Reads the effects and the characteristics from the client and writes them into the folder.</summary>
    /// <exception cref="InvalidDataException">The client's effects or characteristics are not what the extractor measured.</exception>
    public static IReadOnlyList<Effect> Extract(ClientInstall client, TextFiles texts, ClientCode code, DataFolder folder, TextWriter output)
    {
        var effects = ReadEffects(DataTable.ReadById(client, "effects"), texts.Name, code.NamedEnum("ActionId"));
        var characteristics = ReadCharacteristics(DataTable.ReadById(client, "characteristics"), texts.Find);
        var unknown = Checked(effects, characteristics);

        folder.Write("effects.json", WriteEffects(effects));
        folder.Write("characteristics.json", WriteCharacteristics(characteristics));

        output.WriteLine($"Effects: {effects.Count:N0} effects, {effects.Count(effect => effect.Action is null):N0} of an action the client's code does not name, {unknown:N0} naming a characteristic the client lacks; {characteristics.Count:N0} characteristics, {characteristics.Count(characteristic => characteristic.Name is null):N0} without a name");

        return effects;
    }

    /// <exception cref="InvalidDataException">An effect's operator is not one the extractor measured.</exception>
    public static IReadOnlyList<Effect> ReadEffects(IEnumerable<Fields> records, Func<long, Text?> name, NamedEnum actions)
    {
        return
        [
            .. records
                .Select(record =>
                {
                    var id = record.Int32("id");
                    var opposite = record.Int32("oppositeId");

                    return new Effect
                    {
                        Id = id,
                        Action = actions.Find(id),
                        Description = name(record.Int32("descriptionId")),
                        CharacteristicId = record.Int32("characteristic"),
                        Operator = OperatorOf(id, record.String("characteristicOperator")),
                        CategoryId = record.Int32("category"),
                        ElementId = record.Int32("elementId"),
                        BonusType = record.SByte("bonusType"),
                        Boost = record.Boolean("boost"),
                        Active = record.Boolean("active"),
                        UseInFight = record.Boolean("useInFight"),
                        InPercent = record.Boolean("isInPercent"),
                        Priority = record.Int32("effectPriority"),
                        PowerRate = record.Single("effectPowerRate"),
                        OppositeId = opposite is 0 ? null : opposite,
                    };
                })
                .OrderBy(effect => effect.Id),
        ];
    }

    /// <summary>Reads the characteristics, whose name is <see langword="null"/> where a language lacks it.</summary>
    /// <exception cref="InvalidDataException">A characteristic has no keyword.</exception>
    public static IReadOnlyList<Characteristic> ReadCharacteristics(IEnumerable<Fields> records, Func<long, Text?> find)
    {
        return
        [
            .. records
                .Select(record =>
                {
                    var id = record.Int32("id");
                    var keyword = record.String("keyword");

                    return keyword.Length is 0
                        ? throw new InvalidDataException($"Characteristic {id} has no keyword.")
                        : new Characteristic { Id = id, Keyword = keyword, Name = find(record.Int32("nameId")), CategoryId = record.Int32("categoryId") };
                })
                .OrderBy(characteristic => characteristic.Id),
        ];
    }

    /// <summary>Checks the references the app relies on, and counts the effects naming a characteristic the client lacks, written as they are.</summary>
    /// <remarks>On 3.7.14.18, effects 146, 149 and 333 name characteristic 38, 4041 and 4042 name 197, and 4055 names 200, which the client lacks.</remarks>
    /// <exception cref="InvalidDataException">An id or a keyword is held twice, or an effect's opposite is missing.</exception>
    public static int Checked(IReadOnlyList<Effect> effects, IReadOnlyList<Characteristic> characteristics)
    {
        var effectIds = ItemTables.Unique("effects", effects, effect => effect.Id);
        var characteristicIds = ItemTables.Unique("characteristics", characteristics, characteristic => characteristic.Id);

        if (characteristics.GroupBy(characteristic => characteristic.Keyword, StringComparer.Ordinal).FirstOrDefault(group => group.Count() > 1) is { } twice)
        {
            throw new InvalidDataException($"The characteristics hold keyword {twice.Key} twice.");
        }

        if (effects.FirstOrDefault(effect => effect.OppositeId is { } opposite && !effectIds.Contains(opposite)) is { } orphan)
        {
            throw new InvalidDataException($"Effect {orphan.Id}'s opposite is effect {orphan.OppositeId}, which the client lacks.");
        }

        return effects.Count(effect => !characteristicIds.Contains(effect.CharacteristicId));
    }

    public static byte[] WriteEffects(IEnumerable<Effect> effects)
    {
        return JsonTable.Write(effects, (json, effect) =>
        {
            json.WriteNumber("id", effect.Id);
            json.WriteString("action", effect.Action);
            JsonTable.WriteText(json, "description", effect.Description);
            json.WriteNumber("characteristicId", effect.CharacteristicId);
            json.WriteString("operator", effect.Operator);
            json.WriteNumber("categoryId", effect.CategoryId);
            json.WriteNumber("elementId", effect.ElementId);
            json.WriteNumber("bonusType", effect.BonusType);
            json.WriteBoolean("boost", effect.Boost);
            json.WriteBoolean("active", effect.Active);
            json.WriteBoolean("useInFight", effect.UseInFight);
            json.WriteBoolean("inPercent", effect.InPercent);
            json.WriteNumber("priority", effect.Priority);
            json.WriteNumber("powerRate", effect.PowerRate);

            if (effect.OppositeId is { } opposite)
            {
                json.WriteNumber("oppositeId", opposite);
            }
            else
            {
                json.WriteNull("oppositeId");
            }
        });
    }

    public static byte[] WriteCharacteristics(IEnumerable<Characteristic> characteristics)
    {
        return JsonTable.Write(characteristics, (json, characteristic) =>
        {
            json.WriteNumber("id", characteristic.Id);
            json.WriteString("keyword", characteristic.Keyword);
            JsonTable.WriteText(json, "name", characteristic.Name);
            json.WriteNumber("categoryId", characteristic.CategoryId);
        });
    }

    /// <exception cref="InvalidDataException">The operator is none of <c>+</c>, <c>-</c> and <c>/</c>.</exception>
    private static string? OperatorOf(int effect, string text)
    {
        return text switch
        {
            "" => null,
            "+" or "-" or "/" => text,
            _ => throw new InvalidDataException($"Effect {effect} changes its characteristic by '{text}', where the extractor knows +, - and /."),
        };
    }
}
