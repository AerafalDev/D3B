using D3B.Extractor.Items;
using D3B.Extractor.Texts;
using D3B.Extractor.Unity;

namespace D3B.Extractor.States;

/// <summary>The states of the data folder and their icons: <c>states.json</c> and <c>icons/states/&lt;name&gt;.png</c>.</summary>
/// <remarks>
/// Format 7 (the owner, 2026-11-30): a state keeps what the fight's AI weighs (whether it makes a fighter invulnerable,
/// immovable, unable to cast) and what the fight's settings show, its name and icon. Every texture of the icons'
/// bundle is written under its name; a state naming an icon the bundle lacks keeps the name, and is counted.
/// </remarks>
internal static class StateTables
{
    /// <summary>The flags of a state, the client's field names, in the order the folder writes them.</summary>
    public static readonly IReadOnlyList<string> Flags =
    [
        "preventsSpellCast", "preventsFight", "isSilent", "cantBeMoved", "cantBePushed", "cantDealDamage", "invulnerable",
        "invulnerableMelee", "invulnerableRange", "cantSwitchPosition", "incurable", "cantTackle", "cantBeTackled",
        "displayTurnRemaining", "isMainState",
    ];

    /// <summary>Reads the states and their icons from the client and writes them into the folder.</summary>
    /// <exception cref="InvalidDataException">The client's states or their icons are not what the extractor measured.</exception>
    public static IReadOnlyList<SpellState> Extract(ClientInstall client, TextFiles texts, DataFolder folder, TextWriter output)
    {
        var states = ReadStates(DataTable.ReadById(client, "spellstates"), texts.Name);
        var icons = StatePictures.Read(client);
        var missing = Checked(states, icons.Keys);

        folder.Write("states.json", WriteStates(states));

        foreach (var (name, png) in icons)
        {
            folder.Write(PathOf(name), png);
        }

        output.WriteLine($"States: {states.Count:N0} states, {states.Count(state => state.Icon is not null):N0} naming an icon, {missing:N0} of them one the client lacks; {icons.Count:N0} icons at {IconPictures.Size} px, {icons.Values.Sum(png => (long)png.Length):N0} bytes");

        return states;
    }

    /// <summary>The path of the icon named <paramref name="name"/> in the folder.</summary>
    public static string PathOf(string name)
    {
        return $"icons/states/{name}.png";
    }

    /// <exception cref="InvalidDataException">A state or one of its effects names text 0.</exception>
    public static IReadOnlyList<SpellState> ReadStates(IEnumerable<Fields> records, Func<long, Text?> name)
    {
        return
        [
            .. records
                .Select(record =>
                {
                    var id = record.Int32("id");
                    var icon = record.String("icon");
                    var level = record.Int32("spellLevelId");

                    return new SpellState
                    {
                        Id = id,
                        Name = ItemTables.Named("State", id, name(record.Int32("nameId"))),
                        Description = name(record.Int32("descriptionId")),
                        Flags = [.. Flags.Where(record.Boolean)],
                        Effects = [.. record.Items("effects").Select(effect => new StateEffect { Id = effect.Int32("id"), Name = ItemTables.Named($"State {id}'s effect", effect.Int32("id"), name(effect.Int32("nameId"))) })],
                        Icon = icon.Length is 0 ? null : icon,
                        SpellLevelId = level is 0 ? null : level,
                    };
                })
                .OrderBy(state => state.Id),
        ];
    }

    /// <summary>Checks the states' ids, and counts the states naming an icon <paramref name="icons"/> lacks, ignoring case.</summary>
    /// <remarks>
    /// On 3.7.14.18, 124 of the 1,112 states naming an icon name one the bundle lacks, such as <c>10068</c>, <c>0</c> or
    /// <c>stateBombe2</c>; 7 name one by another case, such as <c>StateEte</c> for <c>stateEte</c>, which the app finds.
    /// </remarks>
    /// <exception cref="InvalidDataException">An id is held twice.</exception>
    public static int Checked(IReadOnlyList<SpellState> states, IEnumerable<string> icons)
    {
        ItemTables.Unique("states", states, state => state.Id);

        var known = icons.ToHashSet(StringComparer.OrdinalIgnoreCase);

        return states.Count(state => state.Icon is { } icon && !known.Contains(icon));
    }

    public static byte[] WriteStates(IEnumerable<SpellState> states)
    {
        return JsonTable.Write(states, (json, state) =>
        {
            json.WriteNumber("id", state.Id);
            JsonTable.WriteText(json, "name", state.Name);
            JsonTable.WriteText(json, "description", state.Description);
            json.WriteStartArray("flags");

            foreach (var flag in state.Flags)
            {
                json.WriteStringValue(flag);
            }

            json.WriteEndArray();
            json.WriteStartArray("effects");

            foreach (var effect in state.Effects)
            {
                json.WriteStartObject();
                json.WriteNumber("id", effect.Id);
                JsonTable.WriteText(json, "name", effect.Name);
                json.WriteEndObject();
            }

            json.WriteEndArray();
            json.WriteString("icon", state.Icon);

            if (state.SpellLevelId is { } level)
            {
                json.WriteNumber("spellLevelId", level);
            }
            else
            {
                json.WriteNull("spellLevelId");
            }
        });
    }
}
