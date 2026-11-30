using D3B.Extractor.Texts;
using D3B.Extractor.Unity;

namespace D3B.Extractor.Items;

/// <summary>The items of the data folder and their types: <c>items.json</c> and <c>item-types.json</c>.</summary>
/// <remarks>
/// The client's <c>items</c> table holds <c>ItemData</c> and <c>WeaponData</c> records, read alike for the fields
/// written here; <c>itemtypes</c> holds <c>ItemTypeData</c> (3.7.13.17, <c>artifacts/studies/items.md</c>). From format
/// 7 an item keeps its effects, its criterion and a weapon's blow, what a fight and the keyring, nets and soul stones
/// need (the owner, 2026-11-30); an item's effects are records of the table's registry, which it names by reference.
/// </remarks>
internal static class ItemTables
{
    /// <summary>Reads the items and their types from the client and writes them into the folder.</summary>
    /// <returns>The items written, which the skills gather.</returns>
    /// <exception cref="InvalidDataException">An item or a type names text 0, or an id is held twice.</exception>
    public static IReadOnlyList<Item> Extract(ClientInstall client, TextFiles texts, IReadOnlyCollection<int> effects, DataFolder folder, TextWriter output)
    {
        var types = ReadTypes(DataTable.ReadById(client, "itemtypes"), texts);
        var (rows, registry) = DataTable.ReadWithRegistry(client, "items");
        var (items, skipped) = Kept(ReadItems(DataTable.ById("items", rows), texts, registry), types);
        var known = effects.ToHashSet();
        var all = items.SelectMany(item => item.Effects).ToList();

        folder.Write("items.json", WriteItems(items));
        folder.Write("item-types.json", WriteTypes(types));

        output.WriteLine($"Items: {items.Count:N0} items, {types.Count:N0} types; left out {skipped:N0} of a type the client lacks; {all.Count:N0} effects, {all.Count(effect => !known.Contains(effect.EffectId)):N0} of an effect the client lacks; {items.Count(item => item.Weapon is not null):N0} weapons");

        return items;
    }

    /// <exception cref="InvalidDataException">An item names text 0, or an effect the registry lacks or not as <see cref="EffectOf"/> measured.</exception>
    public static IReadOnlyList<Item> ReadItems(IEnumerable<Fields> records, TextFiles texts, IReadOnlyDictionary<long, Fields> registry)
    {
        return
        [
            .. records
                .Select(record =>
                {
                    var id = record.Int32("id");

                    return new Item
                    {
                        Id = id,
                        Name = Named("Item", id, texts.Name(record.UInt32("nameId"))),
                        TypeId = record.UInt16("typeId"),
                        Level = record.Byte("level"),
                        IconId = record.Int32("iconId"),
                        Criterion = record.String("criterions") is { Length: > 0 } criterion ? criterion : null,
                        Effects = [.. record.Items("possibleEffects").Select(reference => EffectOf(id, reference.Int64("rid"), registry))],
                        Weapon = record.Has("apCost") ? WeaponOf(record) : null,
                    };
                })
                .OrderBy(item => item.Id),
        ];
    }

    /// <exception cref="InvalidDataException">A type names text 0.</exception>
    public static IReadOnlyList<ItemType> ReadTypes(IEnumerable<Fields> records, TextFiles texts)
    {
        return
        [
            .. records
                .Select(record =>
                {
                    var id = record.Int32("id");

                    var zone = record.String("rawZone");

                    return new ItemType { Id = id, Name = Named("Item type", id, texts.Name(record.Int32("nameId"))), CategoryId = record.Int32("categoryId"), SuperTypeId = record.Int32("superTypeId"), RawZone = zone.Length is 0 ? null : zone };
                })
                .OrderBy(type => type.Id),
        ];
    }

    /// <summary>Reads an item's effect from the registry.</summary>
    /// <exception cref="InvalidDataException">The registry lacks it, or a field the extractor measured as constant holds another value.</exception>
    public static ItemEffect EffectOf(int item, long reference, IReadOnlyDictionary<long, Fields> registry)
    {
        if (!registry.TryGetValue(reference, out var effect))
        {
            throw new InvalidDataException($"Item {item} names effect {reference}, which the table's registry lacks.");
        }

        var zone = effect.Nested("zoneDescr");
        (string Field, bool Holds)[] constants =
        [
            ("m_flags", effect.Byte("m_flags") is 15),
            ("effectUid", effect.Int32("effectUid") is 0),
            ("order", effect.Int32("order") is 0),
            ("targetId", effect.Int16("targetId") is 0),
            ("targetMask", effect.String("targetMask").Length is 0),
            ("duration", effect.SByte("duration") is 0),
            ("random", effect.Single("random") is 0),
            ("group", effect.Int16("group") is 0),
            ("modificator", effect.Int16("modificator") is 0),
            ("dispellable", effect.Byte("dispellable") is 1),
            ("delay", effect.Byte("delay") is 0),
            ("triggers", effect.String("triggers").Length is 0),
            ("effectElement", effect.SByte("effectElement") is -1),
            ("spellId", effect.Int32("spellId") is -1),
            ("effectTriggerDuration", effect.Int32("effectTriggerDuration") is 0),
            ("displayZero", !effect.Boolean("displayZero")),
            ("zoneDescr.shape", zone.Byte("shape") is 67),
            ("zoneDescr.param1", zone.Byte("param1") is 1),
            ("zoneDescr.param2", zone.Byte("param2") is 0),
            ("zoneDescr.cellIds", zone.Int32Array("cellIds").Length is 0),
            ("zoneDescr.damageDecreaseStepPercent", zone.SByte("damageDecreaseStepPercent") is 10),
            ("zoneDescr.maxDamageDecreaseApplyCount", zone.SByte("maxDamageDecreaseApplyCount") is 4),
            ("zoneDescr.isStopAtTarget", !zone.Boolean("isStopAtTarget")),
            ("zoneDescr.forcedDirection", zone.SByte("forcedDirection") is -1),
            ("zoneDescr.includeCarried", !zone.Boolean("includeCarried")),
            ("zoneDescr.onlyAffectIfInSightLine", !zone.Boolean("onlyAffectIfInSightLine")),
        ];

        if (constants.FirstOrDefault(constant => !constant.Holds).Field is { } field)
        {
            throw new InvalidDataException($"Item {item}'s effect {reference} sets {field} unlike every item effect of 3.7.14.18: the extractor needs updating.");
        }

        return new ItemEffect { EffectId = effect.UInt16("actionId"), BaseEffectId = effect.Int16("baseEffectId"), DiceNum = effect.Int32("diceNum"), DiceSide = effect.Int32("diceSide"), Value = effect.Int32("value") };
    }

    /// <summary>Reads a weapon's blow.</summary>
    public static Weapon WeaponOf(Fields record)
    {
        return new Weapon
        {
            ApCost = record.Int32("apCost"),
            MinRange = record.Int32("minRange"),
            Range = record.Int32("range"),
            CastInLine = record.Boolean("castInLine"),
            CastInDiagonal = record.Boolean("castInDiagonal"),
            CastTestLos = record.Boolean("castTestLos"),
            CriticalHitProbability = record.Int32("criticalHitProbability"),
            CriticalHitBonus = record.Int32("criticalHitBonus"),
            MaxCastPerTurn = record.Int32("maxCastPerTurn"),
        };
    }

    /// <summary>Leaves out the items of a type the client lacks, and counts them.</summary>
    /// <remarks>Item 34,569 names type 264, which 3.7.13.17 lacks: a test item, left out by the owner's choice of 2026-11-14.</remarks>
    /// <exception cref="InvalidDataException">An item or a type id is held twice, which the app refuses.</exception>
    public static (IReadOnlyList<Item> Items, int Skipped) Kept(IReadOnlyList<Item> items, IReadOnlyList<ItemType> types)
    {
        var known = Unique("item types", types, type => type.Id);

        Unique("items", items, item => item.Id);
        IReadOnlyList<Item> kept = [.. items.Where(item => known.Contains(item.TypeId))];

        return (kept, items.Count - kept.Count);
    }

    /// <summary>Gets the ids of a table's records.</summary>
    /// <exception cref="InvalidDataException">An id is held twice.</exception>
    public static HashSet<int> Unique<T>(string table, IEnumerable<T> records, Func<T, int> id)
    {
        var ids = new HashSet<int>();

        foreach (var record in records)
        {
            if (!ids.Add(id(record)))
            {
                throw new InvalidDataException($"The {table} hold {id(record)} twice.");
            }
        }

        return ids;
    }

    /// <summary>Gets a record's name, which every item, type, job and skill has.</summary>
    /// <exception cref="InvalidDataException">The record names text 0.</exception>
    public static Text Named(string record, int id, Text? name)
    {
        return name ?? throw new InvalidDataException($"{record} {id} names text 0.");
    }

    public static byte[] WriteItems(IEnumerable<Item> items)
    {
        return JsonTable.Write(items, (json, item) =>
        {
            json.WriteNumber("id", item.Id);
            JsonTable.WriteText(json, "name", item.Name);
            json.WriteNumber("typeId", item.TypeId);
            json.WriteNumber("level", item.Level);
            json.WriteNumber("iconId", item.IconId);
            json.WriteString("criterion", item.Criterion);
            json.WriteStartArray("effects");

            foreach (var effect in item.Effects)
            {
                json.WriteStartObject();
                json.WriteNumber("effectId", effect.EffectId);
                json.WriteNumber("baseEffectId", effect.BaseEffectId);
                json.WriteNumber("diceNum", effect.DiceNum);
                json.WriteNumber("diceSide", effect.DiceSide);
                json.WriteNumber("value", effect.Value);
                json.WriteEndObject();
            }

            json.WriteEndArray();

            if (item.Weapon is { } weapon)
            {
                json.WriteStartObject("weapon");
                json.WriteNumber("apCost", weapon.ApCost);
                json.WriteNumber("minRange", weapon.MinRange);
                json.WriteNumber("range", weapon.Range);
                json.WriteBoolean("castInLine", weapon.CastInLine);
                json.WriteBoolean("castInDiagonal", weapon.CastInDiagonal);
                json.WriteBoolean("castTestLos", weapon.CastTestLos);
                json.WriteNumber("criticalHitProbability", weapon.CriticalHitProbability);
                json.WriteNumber("criticalHitBonus", weapon.CriticalHitBonus);
                json.WriteNumber("maxCastPerTurn", weapon.MaxCastPerTurn);
                json.WriteEndObject();
            }
            else
            {
                json.WriteNull("weapon");
            }
        });
    }

    public static byte[] WriteTypes(IEnumerable<ItemType> types)
    {
        return JsonTable.Write(types, (json, type) =>
        {
            json.WriteNumber("id", type.Id);
            JsonTable.WriteText(json, "name", type.Name);
            json.WriteNumber("categoryId", type.CategoryId);
            json.WriteNumber("superTypeId", type.SuperTypeId);
            json.WriteString("rawZone", type.RawZone);
        });
    }
}
