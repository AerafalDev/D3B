using D3B.Extractor.Items;
using D3B.Extractor.States;
using D3B.Extractor.Tests.Unity;
using D3B.Extractor.Texts;
using D3B.Extractor.Unity;
using SkiaSharp;
using static D3B.Extractor.Tests.Unity.Trees;

namespace D3B.Extractor.Tests.States;

public sealed class StateTablesTests
{
    private const int Rgba32 = 4;

    private static readonly Text _heavy = new() { Fr = "Pesanteur", En = "Gravity", De = "Schwerkraft", Es = "Gravedad", Pt = "Gravidade" };
    private static readonly Text _heavyDescription = new() { Fr = "Ne peut pas être déplacé.", En = "Cannot be moved.", De = "Kann nicht bewegt werden.", Es = "No puede ser desplazado.", Pt = "Não pode ser movido." };
    private static readonly Text _drunk = new() { Fr = "Saoul", En = "Drunk", De = "Betrunken", Es = "Borracho", Pt = "Bêbado" };
    private static readonly Text _immobile = new() { Fr = "Inébranlable", En = "Unshakeable", De = "Unerschütterlich", Es = "Inquebrantable", Pt = "Inabalável" };

    private static readonly SpellState _heavyState = new()
    {
        Id = 7,
        Name = _heavy,
        Description = _heavyDescription,
        Flags = ["cantBeMoved", "cantSwitchPosition", "displayTurnRemaining"],
        Effects = [new StateEffect { Id = 18, Name = _immobile }],
        Icon = "stateImmobilization",
        SpellLevelId = null,
    };

    private static readonly SpellState _drunkState = new()
    {
        Id = 8,
        Name = _drunk,
        Description = null,
        Flags = [],
        Effects = [],
        Icon = null,
        SpellLevelId = 14523,
    };

    [Fact]
    public void StatesAreWrittenAsTheAppReadsThem()
    {
        // The app's own tests read the same fixture (src-tauri/src/data/fight/).
        Assert.Equal(Fixture("states.json"), StateTables.WriteStates([_heavyState, _drunkState]));
    }

    [Fact]
    public void AStateIsReadFieldByFieldItsFlagsInTheFoldersOrder()
    {
        var texts = new Dictionary<long, Text> { [65282] = _heavy, [1196031] = _heavyDescription, [1197347] = _immobile, [65341] = _drunk };
        var states = StateTables.ReadStates([StateRecord(8, 65341, 0, "", 14523, [], []), StateRecord(7, 65282, 1196031, "stateImmobilization", 0, ["displayTurnRemaining", "cantSwitchPosition", "cantBeMoved"], [(18, 1197347)])], id => id is 0 ? null : texts[id]);

        Assert.Equal([7, 8], states.Select(state => state.Id));
        Assert.Equal(("Pesanteur", "Ne peut pas être déplacé.", "stateImmobilization", null), (states[0].Name.Fr, states[0].Description?.Fr, states[0].Icon, states[0].SpellLevelId));
        Assert.Equal(["cantBeMoved", "cantSwitchPosition", "displayTurnRemaining"], states[0].Flags);
        Assert.Equal((18, "Inébranlable"), (Assert.Single(states[0].Effects).Id, states[0].Effects[0].Name.Fr));
        Assert.Equal((null, null, 14523), (states[1].Description, states[1].Icon, states[1].SpellLevelId));
        Assert.Empty(states[1].Flags);
    }

    [Fact]
    public void AStateOrItsEffectWithoutANameIsRefused()
    {
        var state = Assert.Throws<InvalidDataException>(() => StateTables.ReadStates([StateRecord(7, 0, 0, "", 0, [], [])], _ => null));
        var effect = Assert.Throws<InvalidDataException>(() => StateTables.ReadStates([StateRecord(7, 65282, 0, "", 0, [], [(18, 0)])], id => id is 65282 ? _heavy : null));

        Assert.Equal("State 7 names text 0.", state.Message);
        Assert.Equal("State 7's effect 18 names text 0.", effect.Message);
    }

    [Fact]
    public void AStateNamingAnIconTheClientLacksIsCountedAndAnotherCaseIsFound()
    {
        // 124 states on 3.7.14.18 name an icon the bundle lacks, 7 one by another case, such as StateEte.
        var lacking = new SpellState { Id = 8, Name = _drunk, Description = null, Flags = [], Effects = [], Icon = "10068", SpellLevelId = null };
        var cased = new SpellState { Id = 9, Name = _drunk, Description = null, Flags = [], Effects = [], Icon = "StateImmobilization", SpellLevelId = null };

        Assert.Equal(1, StateTables.Checked([_heavyState, lacking, cased], ["stateImmobilization"]));
        Assert.Throws<InvalidDataException>(() => StateTables.Checked([_heavyState, _heavyState], []));
    }

    [Theory]
    [InlineData("state Air")]
    [InlineData("state/Air")]
    [InlineData("")]
    public void ATextureWhoseNameIsNoPlainWordFails(string name)
    {
        Assert.Throws<InvalidDataException>(() => StatePictures.CheckName("states.bundle", name, []));
    }

    [Theory]
    [InlineData(25, 64, 64, 1, 1)]
    [InlineData(25, 48, 64, 1, 1)]
    [InlineData(4, 66, 66, 1, 1)]
    public void ATextureOfAShapeMeasuredPasses(int format, int width, int height, int levels, int images)
    {
        StatePictures.CheckShape("stateAir", format, width, height, levels, images);
    }

    [Theory]
    [InlineData(25, 60, 60, 1, 1)]
    [InlineData(25, 64, 48, 1, 1)]
    [InlineData(4, 64, 64, 1, 1)]
    [InlineData(25, 64, 64, 2, 1)]
    [InlineData(25, 64, 64, 1, 2)]
    public void ATextureOfAnotherShapeFails(int format, int width, int height, int levels, int images)
    {
        Assert.Throws<InvalidDataException>(() => StatePictures.CheckShape("stateAir", format, width, height, levels, images));
    }

    [Fact]
    public void TwoTexturesOfOneNameIgnoringCaseFail()
    {
        var names = new HashSet<string>(StringComparer.OrdinalIgnoreCase);

        StatePictures.CheckName("states.bundle", "stateEte", names);

        var error = Assert.Throws<InvalidDataException>(() => StatePictures.CheckName("states.bundle", "StateEte", names));

        Assert.Equal("states.bundle holds two textures named StateEte, ignoring case.", error.Message);
    }

    [Fact]
    public void AnIconTallerThanWideKeepsItsProportionsCentred()
    {
        // The Ecaflip's cards: 48 by 64 px, drawn 24 by 32 in the middle of the icon.
        var texels = Rgba(48, 64, (255, 0, 0, 255));
        using var bitmap = SKBitmap.Decode(IconPictures.Png(texels, Rgba32, 48, 64, StatePictures.Largest));

        Assert.Equal((32, 32), (bitmap.Width, bitmap.Height));
        Assert.Equal(0, bitmap.GetPixel(3, 16).Alpha);
        Assert.Equal(new SKColor(255, 0, 0, 255), bitmap.GetPixel(4, 0));
        Assert.Equal(new SKColor(255, 0, 0, 255), bitmap.GetPixel(27, 31));
        Assert.Equal(0, bitmap.GetPixel(28, 16).Alpha);
    }

    [Fact]
    public void AnIconOf66PxIsScaledTo32AndALargerOneFails()
    {
        // The Jugement's two, RGBA32 at 66 px.
        using var bitmap = SKBitmap.Decode(IconPictures.Png(Rgba(66, 66, (0, 0, 255, 255)), Rgba32, 66, 66, StatePictures.Largest));

        Assert.Equal(new SKColor(0, 0, 255, 255), bitmap.GetPixel(31, 31));
        Assert.Throws<InvalidDataException>(() => IconPictures.Png(Rgba(68, 68, (0, 0, 255, 255)), Rgba32, 68, 68, StatePictures.Largest));
    }

    [Fact]
    public void TheInstalledClientsStatesAreAsMeasured()
    {
        var client = Installed.Client("3.7.14.18");
        var texts = TextFiles.Open(client);
        var states = StateTables.ReadStates(DataTable.ReadById(client, "spellstates"), texts.Name);
        var icons = StatePictures.Read(client);

        // 3.7.14.18, measured for format 7 (docs/data.md): 6,378 states, 1,112 naming an icon, 124 of them one the bundle
        // lacks; 391 icons; 3,031 silent, 26 invulnerable, 22 that cannot be moved; 206 naming a spell level.
        Assert.Equal((6378, 1112, 124), (states.Count, states.Count(state => state.Icon is not null), StateTables.Checked(states, icons.Keys)));
        Assert.Equal(391, icons.Count);
        Assert.Equal((3031, 26, 22), (states.Count(state => state.Flags.Contains("isSilent")), states.Count(state => state.Flags.Contains("invulnerable")), states.Count(state => state.Flags.Contains("cantBeMoved"))));
        Assert.Equal(206, states.Count(state => state.SpellLevelId is not null));
    }

    // A state's record as the client lays it out (3.7.14.18), the fields the extractor leaves out left out.
    private static Fields StateRecord(int id, int nameId, int descriptionId, string icon, int spellLevelId, string[] flags, (int Id, int NameId)[] effects)
    {
        var tree = TypeTree.Build("SpellStateData",
        [
            Node(0, "SpellStateData", "Base"),
            Node(1, "int", "id", 4),
            Node(1, "int", "nameId", 4),
            Node(1, "int", "descriptionId", 4),
            .. StateTables.Flags.Select((flag, index) => Node(1, "UInt8", flag, 1, align: index == StateTables.Flags.Count - 1)),
            Node(1, "vector", "effects"),
            Array(2, align: true),
            Node(3, "int", "size", 4),
            Node(3, "SpellStateEffect", "data"),
            Node(4, "int", "id", 4),
            Node(4, "int", "nameId", 4),
            .. Trees.String(1, "icon"),
            Node(1, "int", "spellLevelId", 4),
        ]);
        var bytes = new ObjectBytes();

        bytes.Int32(id);
        bytes.Int32(nameId);
        bytes.Int32(descriptionId);

        foreach (var flag in StateTables.Flags)
        {
            bytes.Byte(flags.Contains(flag) ? (byte)1 : (byte)0);
        }

        bytes.Align();
        bytes.Int32(effects.Length);

        foreach (var (effect, name) in effects)
        {
            bytes.Int32(effect);
            bytes.Int32(name);
        }

        bytes.String(icon);
        bytes.Int32(spellLevelId);

        var data = bytes.ToArray();
        var reader = new ObjectReader(data, tree);
        var fields = Fields.Read(ref reader, 0, tree.Name);

        reader.ExpectEnd();

        return fields;
    }

    private static byte[] Rgba(int width, int height, (byte Red, byte Green, byte Blue, byte Alpha) texel)
    {
        return [.. Enumerable.Repeat<byte[]>([texel.Red, texel.Green, texel.Blue, texel.Alpha], width * height).SelectMany(bytes => bytes)];
    }

    private static byte[] Fixture(string name)
    {
        return File.ReadAllBytes(Path.Combine(AppContext.BaseDirectory, "fixtures", "states", name));
    }
}
