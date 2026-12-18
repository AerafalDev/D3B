using System.Globalization;
using D3B.App.Localization;
using D3B.App.ViewModels.Settings;
using D3B.Data;
using D3B.Data.Spells;
using D3B.Data.Texts;

namespace D3B.App.ViewModels.AppSettings;

/// <summary>The spells the fights' settings may leave out of the AI's casts, each named with its breed or as common (D621, D634).</summary>
/// <remarks>
/// A breed's spells are those its own list holds, both spells of each pair, and those its lineages give: the spells a
/// character of it may cast. The common spells, which every character has whatever its breed, such as the Summoning of
/// Chaferfu, are the pairs the pack gives <see cref="SpellVariant.CommonBreed"/>, no breed of its list (D634). The breed in
/// the name lets a search find a breed's spells, as "sacri" finds the Sacrier's, and "common" the others.
/// </remarks>
internal static class SpellChoices
{
    /// <summary>Gets the spells, by breed then name.</summary>
    /// <param name="tables">The pack's game tables.</param>
    /// <param name="texts">The pack's texts, or <see langword="null"/> when the host has none.</param>
    /// <param name="localizer">The app's texts, whose language names them.</param>
    /// <returns>One choice a spell, its value the spell's id.</returns>
    public static IReadOnlyList<OptionViewModel> Of(GameTables tables, GameTexts? texts, Localizer localizer)
    {
        ArgumentNullException.ThrowIfNull(tables);
        ArgumentNullException.ThrowIfNull(localizer);

        var spells = tables.Spells;
        var breeds = tables.Breeds;
        var named = new Dictionary<int, (string Breed, string Spell)>();

        foreach (var breed in breeds.Breeds.Span)
        {
            var breedName = Text(texts, localizer, breed.NameId) ?? localizer.Format("BreedNamed", breed.Id);
            var own = new List<int>();

            foreach (var spellId in breeds.SpellsOf(breed))
            {
                own.Add(spellId);

                if (spells.TryGetVariantOf(spellId, out var variant))
                    own.AddRange([variant.SpellId, variant.VariantSpellId]);
            }

            foreach (var lineage in breeds.Lineages.Span)
            {
                if (lineage.BreedId != breed.Id)
                    continue;

                foreach (var spell in breeds.SpellsOf(lineage))
                    own.Add(spell.SpellId);
            }

            foreach (var spellId in own)
            {
                if (spellId > 0 && !named.ContainsKey(spellId))
                    named[spellId] = (breedName, NameOf(spellId, tables, texts, localizer));
            }
        }

        var common = localizer["CommonSpells"];

        foreach (var variant in spells.Variants.Span)
        {
            if (variant.BreedId is not SpellVariant.CommonBreed)
                continue;

            foreach (var spellId in (ReadOnlySpan<int>)[variant.SpellId, variant.VariantSpellId])
            {
                if (spellId > 0 && !named.ContainsKey(spellId))
                    named[spellId] = (common, NameOf(spellId, tables, texts, localizer));
            }
        }

        var compare = StringComparer.Create(localizer.Culture, CompareOptions.IgnoreCase);

        return
        [
            .. named
                .OrderBy(pair => pair.Value.Breed, compare)
                .ThenBy(pair => pair.Value.Spell, compare)
                .Select(pair => new OptionViewModel(pair.Key, localizer.Format("SpellOfBreed", pair.Value.Spell, pair.Value.Breed))),
        ];
    }

    /// <summary>Names a spell alone, with no breed: its name in the pack's texts, else its id.</summary>
    /// <param name="spellId">The spell.</param>
    /// <param name="tables">The pack's game tables, or <see langword="null"/> before the host has them.</param>
    /// <param name="texts">The pack's texts, or <see langword="null"/>.</param>
    /// <param name="localizer">The app's texts.</param>
    /// <returns>Its name.</returns>
    public static string NameOf(int spellId, GameTables? tables, GameTexts? texts, Localizer localizer)
    {
        ArgumentNullException.ThrowIfNull(localizer);

        return tables is not null && tables.Spells.TryGetSpell(spellId, out var spell) && Text(texts, localizer, spell.NameId) is { } name
            ? name
            : localizer.Format("SpellNamed", spellId);
    }

    private static string? Text(GameTexts? texts, Localizer localizer, int nameId)
    {
        return texts is not null && nameId != 0 && texts.TryGet(localizer.GameLanguage, nameId, out var text) ? text : null;
    }
}
