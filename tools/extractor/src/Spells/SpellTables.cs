using D3B.Extractor.Code;
using D3B.Extractor.Effects;
using D3B.Extractor.Items;
using D3B.Extractor.States;
using D3B.Extractor.Texts;
using D3B.Extractor.Unity;

namespace D3B.Extractor.Spells;

/// <summary>The spells of the data folder with their levels: <c>spells.json</c>.</summary>
/// <remarks>
/// Format 7 (the owner, 2026-11-30): every spell, a breed's or a monster's, its levels' rules of casting and their
/// effects with their zones, so that the fight's AI knows what each can cast, at what cost and range, and what it does. A level is written inside its spell, grade 1 first;
/// the 69 levels no spell lists are left out and counted (3.7.14.18).
/// </remarks>
internal static class SpellTables
{
    /// <summary>Reads the spells and their levels from the client, with the description of those of <paramref name="described"/>, the breeds', and writes them into the folder.</summary>
    /// <exception cref="InvalidDataException">The client's spells or levels are not what the extractor measured.</exception>
    public static IReadOnlyList<Spell> Extract(ClientInstall client, TextFiles texts, ClientCode code, IReadOnlyList<Effect> effects, IReadOnlyList<SpellState> states, IReadOnlySet<int> described, DataFolder folder, TextWriter output)
    {
        var levels = ReadLevels(DataTable.ReadById(client, "spelllevels"), code.FlagEnum("SpellLevelFlags"), code.NamedEnum("SpellZoneShape"), code.FlagEnum("EffectInstanceFlags"));
        var (spells, orphans) = ReadSpells(DataTable.ReadById(client, "spells"), levels, texts.Name, code.FlagEnum("SpellFlags"), described);
        var lacking = Checked(spells, effects, states);
        var kept = spells.SelectMany(spell => spell.Levels).ToList();

        folder.Write("spells.json", WriteSpells(spells));

        output.WriteLine($"Spells: {spells.Count:N0} spells, {kept.Count:N0} levels, {kept.Sum(level => level.Effects.Count + level.CriticalEffects.Count):N0} effects, {kept.Sum(level => level.CriticalEffects.Count):N0} of them critical; left out {orphans:N0} levels of no spell; {lacking:N0} states name a level the spells lack");

        return spells;
    }

    /// <summary>Reads the levels by id.</summary>
    /// <exception cref="InvalidDataException">A level sets a flag its enum does not name, an id is held twice, or an effect is not what <see cref="SpellEffects.Read(Fields, int, int, NamedEnum, FlagEnum)"/> accepts.</exception>
    public static IReadOnlyDictionary<int, (int SpellId, int Grade, SpellLevel Level)> ReadLevels(IEnumerable<Fields> records, FlagEnum flags, NamedEnum shapes, FlagEnum effectFlags)
    {
        var levels = new Dictionary<int, (int SpellId, int Grade, SpellLevel Level)>();

        foreach (var record in records)
        {
            var id = record.Int32("id");
            var spell = record.Int32("spellId");
            var criterion = record.String("statesCriterion");
            var level = (spell, record.Int32("grade"), new SpellLevel
            {
                Id = id,
                ApCost = record.Int16("apCost"),
                MinRange = record.Byte("minRange"),
                Range = record.Byte("range"),
                CriticalHitProbability = record.Int16("criticalHitProbability"),
                MaxStack = record.SByte("maxStack"),
                MaxCastPerTurn = record.SByte("maxCastPerTurn"),
                MaxCastPerTarget = record.Byte("maxCastPerTarget"),
                MaxGlobalCastPerTurn = record.Byte("maxGlobalCastPerTurn"),
                MaxGlobalCastPerTarget = record.Byte("maxGlobalCastPerTarget"),
                MinCastInterval = record.Byte("minCastInterval"),
                InitialCooldown = record.SByte("initialCooldown"),
                GlobalCooldown = record.SByte("globalCooldown"),
                MinPlayerLevel = record.Int16("minPlayerLevel"),
                StatesCriterion = criterion.Length is 0 ? null : criterion,
                IgnorePrisonGlyph = record.Boolean("ignorePrisonGlyph"),
                Flags = flags.Names(record.UInt16("m_flags")),
                Effects = SpellEffects.Read(record.Items("effects"), spell, id, shapes, effectFlags),
                CriticalEffects = SpellEffects.Read(record.Items("criticalEffect"), spell, id, shapes, effectFlags),
            });

            if (!levels.TryAdd(id, level))
            {
                throw new InvalidDataException($"The spell levels hold {id} twice.");
            }
        }

        return levels;
    }

    /// <summary>Reads the spells with the levels each lists, the description of those of <paramref name="described"/>, and counts the levels no spell lists.</summary>
    /// <exception cref="InvalidDataException">A spell has no level, lists a level the client lacks, of another spell, out of its grade's order, or one another spell lists, sets a flag its enum does not name, or is described by no text.</exception>
    public static (IReadOnlyList<Spell> Spells, int Orphans) ReadSpells(IEnumerable<Fields> records, IReadOnlyDictionary<int, (int SpellId, int Grade, SpellLevel Level)> levels, Func<long, Text?> name, FlagEnum flags, IReadOnlySet<int> described)
    {
        var listed = new HashSet<int>();
        var spells = records
            .Select(record =>
            {
                var id = record.Int32("id");

                return new Spell
                {
                    Id = id,
                    Name = name(record.Int32("nameId")),
                    Description = described.Contains(id) ? ItemTables.Named("Spell description of spell", id, name(record.Int32("descriptionId"))) : null,
                    Flags = flags.Names((uint)record.Int32("m_flags")),
                    IconId = record.Int16("iconId"),
                    Levels = LevelsOf(id, record.Int32Array("spellLevels"), levels, listed),
                };
            })
            .OrderBy(spell => spell.Id)
            .ToList();

        return (spells, levels.Keys.Count(level => !listed.Contains(level)));
    }

    /// <summary>Gets the levels a spell lists, grade 1 first, and marks them listed.</summary>
    /// <exception cref="InvalidDataException">The spell lists none, a level the client lacks, of another spell or grade, or one already listed.</exception>
    public static IReadOnlyList<SpellLevel> LevelsOf(int spell, IReadOnlyList<int> ids, IReadOnlyDictionary<int, (int SpellId, int Grade, SpellLevel Level)> levels, HashSet<int> listed)
    {
        if (ids.Count is 0)
        {
            throw new InvalidDataException($"Spell {spell} has no level.");
        }

        var kept = new List<SpellLevel>();

        for (var i = 0; i < ids.Count; i++)
        {
            if (!levels.TryGetValue(ids[i], out var level))
            {
                throw new InvalidDataException($"Spell {spell} lists level {ids[i]}, which the client lacks.");
            }

            if (level.SpellId != spell || level.Grade != i + 1)
            {
                throw new InvalidDataException($"Spell {spell} lists level {ids[i]} as its grade {i + 1}, which is grade {level.Grade} of spell {level.SpellId}.");
            }

            if (!listed.Add(ids[i]))
            {
                throw new InvalidDataException($"Level {ids[i]} is listed twice.");
            }

            kept.Add(level.Level);
        }

        return kept;
    }

    /// <summary>Checks the spells' ids and their effects', and counts the states naming a level the spells lack, written as they are.</summary>
    /// <remarks>
    /// On 3.7.14.18, 2 of the 206 states naming a level name one the folder lacks: both lacking in the client's levels,
    /// none among the 69 of no spell left out (measured with a scratch probe of the two tables).
    /// </remarks>
    /// <exception cref="InvalidDataException">A spell's id or an effect's uid is held twice, or an effect is one <paramref name="effects"/> lacks.</exception>
    public static int Checked(IReadOnlyList<Spell> spells, IReadOnlyList<Effect> effects, IReadOnlyList<SpellState> states)
    {
        ItemTables.Unique("spells", spells, spell => spell.Id);

        var known = effects.Select(effect => effect.Id).ToHashSet();
        var all = spells.SelectMany(spell => spell.Levels).SelectMany(level => level.Effects.Concat(level.CriticalEffects)).ToList();

        ItemTables.Unique("spell levels' effects", all, effect => effect.Uid);

        if (all.FirstOrDefault(effect => !known.Contains(effect.EffectId)) is { } unknown)
        {
            throw new InvalidDataException($"A level's effect {unknown.Uid} is effect {unknown.EffectId}, which effects.json lacks.");
        }

        var levels = spells.SelectMany(spell => spell.Levels).Select(level => level.Id).ToHashSet();

        return states.Count(state => state.SpellLevelId is { } level && !levels.Contains(level));
    }

    public static byte[] WriteSpells(IEnumerable<Spell> spells)
    {
        return JsonTable.Write(spells, (json, spell) =>
        {
            json.WriteNumber("id", spell.Id);
            JsonTable.WriteText(json, "name", spell.Name);
            JsonTable.WriteText(json, "description", spell.Description);
            WriteNames(json, "flags", spell.Flags);
            json.WriteNumber("iconId", spell.IconId);
            json.WriteStartArray("levels");

            foreach (var level in spell.Levels)
            {
                json.WriteStartObject();
                json.WriteNumber("id", level.Id);
                json.WriteNumber("apCost", level.ApCost);
                json.WriteNumber("minRange", level.MinRange);
                json.WriteNumber("range", level.Range);
                json.WriteNumber("criticalHitProbability", level.CriticalHitProbability);
                json.WriteNumber("maxStack", level.MaxStack);
                json.WriteNumber("maxCastPerTurn", level.MaxCastPerTurn);
                json.WriteNumber("maxCastPerTarget", level.MaxCastPerTarget);
                json.WriteNumber("maxGlobalCastPerTurn", level.MaxGlobalCastPerTurn);
                json.WriteNumber("maxGlobalCastPerTarget", level.MaxGlobalCastPerTarget);
                json.WriteNumber("minCastInterval", level.MinCastInterval);
                json.WriteNumber("initialCooldown", level.InitialCooldown);
                json.WriteNumber("globalCooldown", level.GlobalCooldown);
                json.WriteNumber("minPlayerLevel", level.MinPlayerLevel);
                json.WriteString("statesCriterion", level.StatesCriterion);
                json.WriteBoolean("ignorePrisonGlyph", level.IgnorePrisonGlyph);
                WriteNames(json, "flags", level.Flags);
                SpellEffects.Write(json, "effects", level.Effects);
                SpellEffects.Write(json, "criticalEffects", level.CriticalEffects);
                json.WriteEndObject();
            }

            json.WriteEndArray();
        });
    }

    private static void WriteNames(System.Text.Json.Utf8JsonWriter json, string name, IReadOnlyList<string> names)
    {
        json.WriteStartArray(name);

        foreach (var value in names)
        {
            json.WriteStringValue(value);
        }

        json.WriteEndArray();
    }
}
