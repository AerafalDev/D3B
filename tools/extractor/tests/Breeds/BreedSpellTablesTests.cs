using D3B.Extractor.Breeds;
using D3B.Extractor.Tests.Unity;
using D3B.Extractor.Unity;
using static D3B.Extractor.Tests.Unity.Trees;

namespace D3B.Extractor.Tests.Breeds;

public sealed class BreedSpellTablesTests
{
    private static readonly SpellVariant _iop = new() { Id = 33, BreedId = 8, SpellIds = [201, 202] };
    private static readonly SpellVariant _everyone = new() { Id = 481, BreedId = 19, SpellIds = [32763, 413] };

    // The fixture names the spells of the spells' fixture, which the app checks; that 32763 has no name or description,
    // which the extractor refuses for a breed's spell, the app does not check.
    private static readonly SpellVariant _fixture = new() { Id = 33, BreedId = 8, SpellIds = [201, 32763] };

    private static readonly SpellBomb _bomb = new() { Id = 3112, ChainReactionSpellId = 13457, ExplodSpellId = 13455, WallId = 2, InstantSpellId = 13456, ComboCoeff = 0 };
    private static readonly SpellBombWall _wall = new() { Id = 2, SpellId = 13458, Color = 16711680, Linear = true, MinHop = 1, MaxHop = 7 };

    [Fact]
    public void VariantsBombsAndWallsAreWrittenAsTheAppReadsThem()
    {
        // The app's own tests read the same fixtures (src-tauri/src/data/fight/).
        Assert.Equal(Fixture("spell-variants.json"), BreedSpellTables.WriteVariants([_fixture]));
        Assert.Equal(Fixture("spell-bombs.json"), BreedSpellTables.WriteBombs([_bomb]));
        Assert.Equal(Fixture("spell-bomb-walls.json"), BreedSpellTables.WriteWalls([_wall]));
    }

    [Fact]
    public void AVariantIsReadAsAPairAndRefusedOtherwise()
    {
        var variant = Assert.Single(BreedSpellTables.ReadVariants([VariantRecord(33, 8, [201, 202])]));
        var three = Assert.Throws<InvalidDataException>(() => BreedSpellTables.ReadVariants([VariantRecord(33, 8, [201, 202, 203])]));

        Assert.Equal((33, 8), (variant.Id, variant.BreedId));
        Assert.Equal([201, 202], variant.SpellIds);
        Assert.Equal("Variant 33 holds 3 spells, where the extractor reads a pair.", three.Message);
    }

    [Fact]
    public void TheVariantsSpellsAreTheirsAndARepeatedOrLackingSpellIsRefused()
    {
        Assert.Equal([201, 202, 32763, 413], BreedSpellTables.Checked([_iop, _everyone], new HashSet<int> { 201, 202, 413, 32763 }));

        var lacking = Assert.Throws<InvalidDataException>(() => BreedSpellTables.Checked([_iop], new HashSet<int> { 201 }));
        var twice = Assert.Throws<InvalidDataException>(() => BreedSpellTables.Checked([_iop, new SpellVariant { Id = 34, BreedId = 8, SpellIds = [202, 203] }], new HashSet<int> { 201, 202, 203 }));

        Assert.Equal("Variant 33 names spell 202, which spells.json lacks.", lacking.Message);
        Assert.Equal("Spell 202 is in two variants.", twice.Message);
    }

    [Fact]
    public void TheBombsAndWallsReferencesTheClientLacksAreCounted()
    {
        var lacking = new SpellBomb { Id = 3103, ChainReactionSpellId = 2759, ExplodSpellId = 13455, WallId = 1, InstantSpellId = 13456, ComboCoeff = 100 };

        Assert.Equal(0, BreedSpellTables.Lacking([_bomb], [_wall], new HashSet<int> { 13455, 13456, 13457, 13458 }));
        Assert.Equal(3, BreedSpellTables.Lacking([_bomb, lacking], [_wall], new HashSet<int> { 13455, 13456, 13457 }));
    }

    [Theory]
    [InlineData("sort_12572", 12572)]
    [InlineData("sort_0", 0)]
    public void ASpellIconsNameIsItsNumber(string name, int icon)
    {
        Assert.Equal(icon, SpellPictures.IconOf(name));
    }

    [Theory]
    [InlineData("12572")]
    [InlineData("sort_")]
    [InlineData("sort_012")]
    [InlineData("spell_12")]
    public void ANameOfAnotherShapeIsNoSpellIcon(string name)
    {
        Assert.Null(SpellPictures.IconOf(name));
    }

    [Fact]
    public void TheInstalledClientsBreedsSpellsAreAsMeasured()
    {
        var client = Installed.Client("3.7.14.18");
        var variants = BreedSpellTables.ReadVariants(DataTable.ReadById(client, "spellvariants"));
        var bombs = BreedSpellTables.ReadBombs(DataTable.ReadById(client, "spellbombs"));
        var walls = BreedSpellTables.ReadWalls(DataTable.ReadById(client, "spellbombwalls"));
        var spells = DataTable.ReadById(client, "spells").ToDictionary(spell => spell.Int32("id"), spell => (int)spell.Int16("iconId"));
        var named = BreedSpellTables.Checked(variants, spells.Keys.ToHashSet());
        var icons = SpellPictures.Read(client, named.Select(spell => spells[spell]).ToHashSet());

        // 3.7.14.18, measured for format 7 (docs/data.md): 431 variants, 22 for each of the 19 breeds and 13 of breed 19,
        // every character's; 862 spells, each with its icon; 10 bombs and 8 walls, 12 of their references lacking.
        Assert.Equal((431, 862, 862), (variants.Count, named.Count, icons.Count));
        Assert.Equal(13, variants.Count(variant => variant.BreedId is 19));
        Assert.Equal((10, 8, 12), (bombs.Count, walls.Count, BreedSpellTables.Lacking(bombs, walls, spells.Keys.ToHashSet())));
    }

    private static Fields VariantRecord(int id, int breed, int[] spells)
    {
        var tree = TypeTree.Build("SpellVariantData", [Node(0, "SpellVariantData", "Base"), Node(1, "int", "id", 4), Node(1, "int", "breedId", 4), .. Vector(1, "spellIds", "int", 4)]);
        var bytes = new ObjectBytes();

        bytes.Int32(id);
        bytes.Int32(breed);
        bytes.Int32(spells.Length);

        foreach (var spell in spells)
        {
            bytes.Int32(spell);
        }

        var data = bytes.ToArray();
        var reader = new ObjectReader(data, tree);
        var fields = Fields.Read(ref reader, 0, tree.Name);

        reader.ExpectEnd();

        return fields;
    }

    private static byte[] Fixture(string name)
    {
        return File.ReadAllBytes(Path.Combine(AppContext.BaseDirectory, "fixtures", "breeds", name));
    }
}
