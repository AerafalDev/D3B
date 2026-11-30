using AssetsTools.NET.Extra;
using D3B.Extractor.Items;
using D3B.Extractor.Unity;

namespace D3B.Extractor.Breeds;

/// <summary>The spells' icons, by number, as PNG files of <see cref="IconPictures.Size"/> px.</summary>
/// <remarks>
/// <c>Content/Picto/Spells/spell_assets_1x.bundle</c> holds 3,128 textures named <c>sort_&lt;iconId&gt;</c>, BC7 at 48
/// px of one level, beside 13 of other names (3.7.14.18; D237 measured them on 3.7.12.12). Only the icons asked for
/// are read and drawn, at the items' size.
/// </remarks>
internal static class SpellPictures
{
    /// <summary>The side of a spell's texture.</summary>
    public const int Side = 48;

    /// <summary>The prefix of a spell's icon's name.</summary>
    public const string Prefix = "sort_";

    /// <summary>Reads the icons of <paramref name="icons"/>.</summary>
    /// <exception cref="InvalidDataException">An icon asked for is not one level of BC7 at 48 px, is named twice, or the bundle lacks it.</exception>
    public static SortedDictionary<int, byte[]> Read(ClientInstall client, IReadOnlySet<int> icons)
    {
        using var bundle = Bundle.Open(Path.Combine(client.StreamingAssets, "Content", "Picto", "Spells", "spell_assets_1x.bundle"));
        var pictures = new SortedDictionary<int, byte[]>();

        foreach (var asset in bundle.Objects(AssetClassID.Texture2D))
        {
            var reader = new ObjectReader(asset.Data, asset.Tree);
            var texture = Fields.Read(ref reader, 0, asset.Tree.Name);
            var name = texture.String("m_Name");

            if (IconOf(name) is not { } icon || !icons.Contains(icon))
            {
                continue;
            }

            var (format, width, height) = (texture.Int32("m_TextureFormat"), texture.Int32("m_Width"), texture.Int32("m_Height"));

            if (format != IconPictures.Bc7Format || width != Side || height != Side || texture.Int32("m_MipCount") is not 1 || texture.Int32("m_ImageCount") is not 1)
            {
                throw new InvalidDataException($"The spell icon {name} is {width}x{height} in format {format}: not one level of BC7 at {Side} px.");
            }

            var stream = texture.Nested("m_StreamData");
            var texels = bundle.ReadStream(stream.String("path"), checked((long)stream.UInt64("offset")), checked((int)stream.UInt32("size")));

            if (!pictures.TryAdd(icon, IconPictures.Png(texels, format, width, height, Side)))
            {
                throw new InvalidDataException($"{bundle.Path} holds two textures named {name}.");
            }
        }

        var missing = icons.Where(icon => !pictures.ContainsKey(icon)).Order().ToList();

        if (missing.Count > 0)
        {
            throw new InvalidDataException($"{bundle.Path} lacks the icons {string.Join(", ", missing.Select(icon => $"{Prefix}{icon}"))} a breed's spells name.");
        }

        return pictures;
    }

    /// <summary>Reads a spell icon's texture name, such as <c>sort_12572</c>.</summary>
    /// <returns>The icon's number, or <see langword="null"/> for a name of another shape.</returns>
    public static int? IconOf(string name)
    {
        return name.StartsWith(Prefix, StringComparison.Ordinal) && IconPictures.IconOf(name[Prefix.Length..]) is { } icon ? icon : null;
    }
}
