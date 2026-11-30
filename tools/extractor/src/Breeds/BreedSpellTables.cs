using System.Globalization;
using D3B.Extractor.Items;
using D3B.Extractor.Spells;
using D3B.Extractor.Unity;

namespace D3B.Extractor.Breeds;

/// <summary>The breeds' spells of the data folder: <c>spell-variants.json</c>, <c>spell-bombs.json</c>, <c>spell-bomb-walls.json</c> and <c>icons/spells/&lt;iconId&gt;.png</c>.</summary>
/// <remarks>
/// Format 7 (the owner, 2026-11-30): which spells each breed has, in pairs of which a character uses one, so that a
/// fight's settings offer a breed's spells to use or to forbid, with their icons and descriptions; and the Roublard's
/// bombs and walls, a mechanism of their own (D290). A bomb or a wall naming a spell or a wall the client lacks is kept
/// as it is and counted: on 3.7.14.18, bombs 3103, 6737 and 8337 name spells, 3103 and 8337 walls, and wall 12 a spell
/// the client lacks, 12 references.
/// </remarks>
internal static class BreedSpellTables
{
    /// <summary>Reads the variants, the bombs and their walls from the client and writes them into the folder.</summary>
    /// <returns>The variants, whose spells the spells' table describes, and the bombs and walls, which <see cref="ExtractIcons"/> checks.</returns>
    /// <exception cref="InvalidDataException">The client's variants, bombs or walls are not what the extractor measured.</exception>
    public static (IReadOnlyList<SpellVariant> Variants, IReadOnlyList<SpellBomb> Bombs, IReadOnlyList<SpellBombWall> Walls) Extract(ClientInstall client, DataFolder folder)
    {
        var variants = ReadVariants(DataTable.ReadById(client, "spellvariants"));
        var bombs = ReadBombs(DataTable.ReadById(client, "spellbombs"));
        var walls = ReadWalls(DataTable.ReadById(client, "spellbombwalls"));

        ItemTables.Unique("spell bombs", bombs, bomb => bomb.Id);
        ItemTables.Unique("spell bomb walls", walls, wall => wall.Id);
        folder.Write("spell-variants.json", WriteVariants(variants));
        folder.Write("spell-bombs.json", WriteBombs(bombs));
        folder.Write("spell-bomb-walls.json", WriteWalls(walls));

        return (variants, bombs, walls);
    }

    /// <summary>Checks the variants against the spells written, counts the bombs' and walls' references the client lacks, and writes the variants' spells' icons.</summary>
    /// <exception cref="InvalidDataException">A variant names a spell the spells lack, or an icon is not as <see cref="SpellPictures.Read"/> measured.</exception>
    public static void ExtractIcons(ClientInstall client, (IReadOnlyList<SpellVariant> Variants, IReadOnlyList<SpellBomb> Bombs, IReadOnlyList<SpellBombWall> Walls) tables, IReadOnlyList<Spell> spells, DataFolder folder, TextWriter output)
    {
        var (variants, bombs, walls) = tables;
        var byId = spells.ToDictionary(spell => spell.Id);
        var named = Checked(variants, byId.Keys.ToHashSet());
        var icons = SpellPictures.Read(client, named.Select(spell => byId[spell].IconId).ToHashSet());
        var lacking = Lacking(bombs, walls, byId.Keys.ToHashSet());

        foreach (var (icon, png) in icons)
        {
            folder.Write(PathOf(icon), png);
        }

        output.WriteLine($"Breeds' spells: {variants.Count:N0} variants of {variants.Select(variant => variant.BreedId).Distinct().Count():N0} breeds, {named.Count:N0} spells; {icons.Count:N0} icons at {IconPictures.Size} px, {icons.Values.Sum(png => (long)png.Length):N0} bytes; {bombs.Count:N0} bombs, {walls.Count:N0} walls, {lacking:N0} of their references the client lacks");
    }

    /// <summary>The path of a spell's icon in the folder.</summary>
    public static string PathOf(int icon)
    {
        return string.Create(CultureInfo.InvariantCulture, $"icons/spells/{icon}.png");
    }

    /// <exception cref="InvalidDataException">A variant is not a pair of spells.</exception>
    public static IReadOnlyList<SpellVariant> ReadVariants(IEnumerable<Fields> records)
    {
        return
        [
            .. records
                .Select(record =>
                {
                    var id = record.Int32("id");
                    var spells = record.Int32Array("spellIds");

                    return spells.Length is 2
                        ? new SpellVariant { Id = id, BreedId = record.Int32("breedId"), SpellIds = spells }
                        : throw new InvalidDataException($"Variant {id} holds {spells.Length} spells, where the extractor reads a pair.");
                })
                .OrderBy(variant => variant.Id),
        ];
    }

    public static IReadOnlyList<SpellBomb> ReadBombs(IEnumerable<Fields> records)
    {
        return
        [
            .. records
                .Select(record => new SpellBomb
                {
                    Id = record.Int32("id"),
                    ChainReactionSpellId = record.Int32("chainReactionSpellId"),
                    ExplodSpellId = record.Int32("explodSpellId"),
                    WallId = record.Int32("wallId"),
                    InstantSpellId = record.Int32("instantSpellId"),
                    ComboCoeff = record.Int32("comboCoeff"),
                })
                .OrderBy(bomb => bomb.Id),
        ];
    }

    public static IReadOnlyList<SpellBombWall> ReadWalls(IEnumerable<Fields> records)
    {
        return
        [
            .. records
                .Select(record => new SpellBombWall
                {
                    Id = record.Int32("id"),
                    SpellId = record.Int32("spellId"),
                    Color = record.Int32("color"),
                    Linear = record.Boolean("linear"),
                    MinHop = record.Int32("minHop"),
                    MaxHop = record.Int32("maxHop"),
                })
                .OrderBy(wall => wall.Id),
        ];
    }

    /// <summary>Gets the spells the variants name, refused when a spell is named twice or is one <paramref name="spells"/> lacks.</summary>
    /// <exception cref="InvalidDataException">A variant's id is held twice, or a spell is named twice or lacking.</exception>
    public static IReadOnlySet<int> Checked(IReadOnlyList<SpellVariant> variants, IReadOnlySet<int> spells)
    {
        ItemTables.Unique("spell variants", variants, variant => variant.Id);

        var named = new HashSet<int>();

        foreach (var variant in variants)
        {
            foreach (var spell in variant.SpellIds)
            {
                if (!spells.Contains(spell))
                {
                    throw new InvalidDataException($"Variant {variant.Id} names spell {spell}, which spells.json lacks.");
                }

                if (!named.Add(spell))
                {
                    throw new InvalidDataException($"Spell {spell} is in two variants.");
                }
            }
        }

        return named;
    }

    /// <summary>Counts the bombs' spells and walls and the walls' spells the client lacks, kept as they are.</summary>
    public static int Lacking(IReadOnlyList<SpellBomb> bombs, IReadOnlyList<SpellBombWall> walls, IReadOnlySet<int> spells)
    {
        var wallIds = walls.Select(wall => wall.Id).ToHashSet();
        var bombSpells = bombs.SelectMany(bomb => new[] { bomb.ChainReactionSpellId, bomb.ExplodSpellId, bomb.InstantSpellId });

        return bombSpells.Count(spell => !spells.Contains(spell))
            + bombs.Count(bomb => !wallIds.Contains(bomb.WallId))
            + walls.Count(wall => !spells.Contains(wall.SpellId));
    }

    public static byte[] WriteVariants(IEnumerable<SpellVariant> variants)
    {
        return JsonTable.Write(variants, (json, variant) =>
        {
            json.WriteNumber("id", variant.Id);
            json.WriteNumber("breedId", variant.BreedId);
            json.WriteStartArray("spellIds");

            foreach (var spell in variant.SpellIds)
            {
                json.WriteNumberValue(spell);
            }

            json.WriteEndArray();
        });
    }

    public static byte[] WriteBombs(IEnumerable<SpellBomb> bombs)
    {
        return JsonTable.Write(bombs, (json, bomb) =>
        {
            json.WriteNumber("id", bomb.Id);
            json.WriteNumber("chainReactionSpellId", bomb.ChainReactionSpellId);
            json.WriteNumber("explodSpellId", bomb.ExplodSpellId);
            json.WriteNumber("wallId", bomb.WallId);
            json.WriteNumber("instantSpellId", bomb.InstantSpellId);
            json.WriteNumber("comboCoeff", bomb.ComboCoeff);
        });
    }

    public static byte[] WriteWalls(IEnumerable<SpellBombWall> walls)
    {
        return JsonTable.Write(walls, (json, wall) =>
        {
            json.WriteNumber("id", wall.Id);
            json.WriteNumber("spellId", wall.SpellId);
            json.WriteNumber("color", wall.Color);
            json.WriteBoolean("linear", wall.Linear);
            json.WriteNumber("minHop", wall.MinHop);
            json.WriteNumber("maxHop", wall.MaxHop);
        });
    }
}
