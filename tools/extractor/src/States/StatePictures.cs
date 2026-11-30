using AssetsTools.NET.Extra;
using D3B.Extractor.Items;
using D3B.Extractor.Unity;

namespace D3B.Extractor.States;

/// <summary>The states' icons, by name, as PNG files of <see cref="IconPictures.Size"/> px.</summary>
/// <remarks>
/// <c>Content/Picto/Spells/spellstate_assets_all.bundle</c> holds 391 textures named as a state's <c>icon</c> says, one
/// level each: BC7 at 64 px, the Ecaflip's 16 cards BC7 at 48 by 64 px, and the Jugement's two RGBA32 at 66 px
/// (3.7.14.18). Each is drawn whole, its proportions kept, at the items' size.
/// </remarks>
internal static class StatePictures
{
    /// <summary>The largest side of a state's texture: the Jugement's 66 px, scaled by a little less than half.</summary>
    public const int Largest = 66;

    /// <summary>The shapes the extractor measured, a format and two sides: every other fails rather than be guessed at.</summary>
    public static readonly IReadOnlyList<(int Format, int Width, int Height)> Shapes =
    [
        (IconPictures.Bc7Format, 64, 64),
        (IconPictures.Bc7Format, 48, 64),
        (IconPictures.Rgba32Format, 66, 66),
    ];

    /// <summary>Reads every state icon of the client.</summary>
    /// <exception cref="InvalidDataException">A texture is not of a shape <see cref="CheckShape"/> accepts, its name is no plain word, or it is named twice ignoring case.</exception>
    public static SortedDictionary<string, byte[]> Read(ClientInstall client)
    {
        using var bundle = Bundle.Open(Path.Combine(client.StreamingAssets, "Content", "Picto", "Spells", "spellstate_assets_all.bundle"));
        var icons = new SortedDictionary<string, byte[]>(StringComparer.Ordinal);
        var names = new HashSet<string>(StringComparer.OrdinalIgnoreCase);

        foreach (var asset in bundle.Objects(AssetClassID.Texture2D))
        {
            var reader = new ObjectReader(asset.Data, asset.Tree);
            var texture = Fields.Read(ref reader, 0, asset.Tree.Name);
            var name = texture.String("m_Name");

            CheckName(bundle.Path, name, names);

            var (format, width, height) = (texture.Int32("m_TextureFormat"), texture.Int32("m_Width"), texture.Int32("m_Height"));

            CheckShape(name, format, width, height, texture.Int32("m_MipCount"), texture.Int32("m_ImageCount"));

            var stream = texture.Nested("m_StreamData");
            var texels = bundle.ReadStream(stream.String("path"), checked((long)stream.UInt64("offset")), checked((int)stream.UInt32("size")));

            icons.Add(name, IconPictures.Png(texels, format, width, height, Largest));
        }

        return icons;
    }

    /// <summary>Checks that a texture is one level of one image, of one of the <see cref="Shapes"/> measured.</summary>
    /// <exception cref="InvalidDataException">It is not.</exception>
    public static void CheckShape(string name, int format, int width, int height, int levels, int images)
    {
        if (levels is not 1 || images is not 1 || !Shapes.Contains((format, width, height)))
        {
            throw new InvalidDataException($"The state icon {name} is {width}x{height} in format {format}, {levels} levels, {images} images: not one level of BC7 at 64 or 48 by 64 px, or of RGBA32 at 66 px.");
        }
    }

    /// <summary>Checks that a texture's name can name a file of the folder, and that no other texture has it, ignoring case.</summary>
    /// <exception cref="InvalidDataException">The name holds other than ASCII letters and digits, or another texture has it.</exception>
    public static void CheckName(string bundle, string name, HashSet<string> names)
    {
        if (name.Length is 0 || !name.All(char.IsAsciiLetterOrDigit))
        {
            throw new InvalidDataException($"{bundle} holds the texture '{name}', which is no plain word.");
        }

        if (!names.Add(name))
        {
            throw new InvalidDataException($"{bundle} holds two textures named {name}, ignoring case.");
        }
    }
}
