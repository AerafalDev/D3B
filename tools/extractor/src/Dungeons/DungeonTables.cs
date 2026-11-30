using D3B.Extractor.Items;
using D3B.Extractor.Texts;
using D3B.Extractor.Unity;

namespace D3B.Extractor.Dungeons;

/// <summary>The dungeons of the data folder: <c>dungeons.json</c>.</summary>
/// <remarks>
/// Format 7 (the owner, 2026-11-30): where each dungeon's door is, its rooms, the keys it asks for and its bosses, so
/// that the groups' workstream finds a dungeon, its keeper and its keys (<c>main:docs/client.md</c>, "Dungeons", D520).
/// Which items are keys, and which keys the keyring holds (its effects 814), are derived in Rust from the items. Its
/// achievements and the group search's and lobby's flags are left out.
/// </remarks>
internal static class DungeonTables
{
    /// <summary>Reads the dungeons from the client and writes them into the folder.</summary>
    /// <exception cref="InvalidDataException">A dungeon is not what the extractor measured, or names an item or a monster the folder lacks.</exception>
    public static void Extract(ClientInstall client, TextFiles texts, IReadOnlyCollection<int> items, IReadOnlyCollection<int> monsters, IReadOnlyCollection<uint> positions, DataFolder folder, TextWriter output)
    {
        var dungeons = ReadDungeons(DataTable.ReadById(client, "dungeons"), texts.Name);
        var unplaced = Checked(dungeons, items, monsters, positions);

        folder.Write("dungeons.json", WriteDungeons(dungeons));

        output.WriteLine($"Dungeons: {dungeons.Count:N0} dungeons, {dungeons.Sum(dungeon => dungeon.RoomMapIds.Count):N0} rooms, {dungeons.Count(dungeon => dungeon.OnKeyring):N0} on the keyring, {dungeons.Sum(dungeon => dungeon.RequiredItems.Count):N0} items required; {unplaced:N0} of their maps without a position");
    }

    /// <exception cref="InvalidDataException">A dungeon names text 0.</exception>
    public static IReadOnlyList<Dungeon> ReadDungeons(IEnumerable<Fields> records, Func<long, Text?> name)
    {
        return
        [
            .. records
                .Select(record =>
                {
                    var id = record.Int32("id");

                    return new Dungeon
                    {
                        Id = id,
                        Name = ItemTables.Named("Dungeon", id, name(record.Int32("nameId"))),
                        MinLevel = record.Int32("minLevel"),
                        OptimalPlayerLevel = record.Int32("optimalPlayerLevel"),
                        Difficulty = record.Int32("difficulty"),
                        EntranceMapId = record.Int32("entranceMapId"),
                        ExitMapId = record.Int32("exitMapId"),
                        RoomMapIds = record.Int32Array("mapIds"),
                        OnKeyring = record.Boolean("availableOnKeyring"),
                        RequiredItems = [.. record.Items("requiredObjects").Select(required => (required.Int32("id"), required.Int32("quantity")))],
                        BossIds = record.Int32Array("bosses"),
                    };
                })
                .OrderBy(dungeon => dungeon.Id),
        ];
    }

    /// <summary>Checks the references the app relies on, and counts the dungeons' maps without a position, written as they are.</summary>
    /// <remarks>On 3.7.14.18, 7 of the 1,137 maps the dungeons name (their rooms, entrances and exits) have no position.</remarks>
    /// <exception cref="InvalidDataException">An id is held twice, or a dungeon asks for an item or names a boss the folder lacks.</exception>
    public static int Checked(IReadOnlyList<Dungeon> dungeons, IReadOnlyCollection<int> items, IReadOnlyCollection<int> monsters, IReadOnlyCollection<uint> positions)
    {
        ItemTables.Unique("dungeons", dungeons, dungeon => dungeon.Id);

        var itemIds = items.ToHashSet();
        var monsterIds = monsters.ToHashSet();
        var mapIds = positions.ToHashSet();

        foreach (var dungeon in dungeons)
        {
            foreach (var (item, _) in dungeon.RequiredItems)
            {
                if (!itemIds.Contains(item))
                {
                    throw new InvalidDataException($"Dungeon {dungeon.Id} asks for item {item}, which items.json lacks.");
                }
            }

            foreach (var boss in dungeon.BossIds)
            {
                if (!monsterIds.Contains(boss))
                {
                    throw new InvalidDataException($"Dungeon {dungeon.Id} names boss {boss}, which monsters.json lacks.");
                }
            }
        }

        return dungeons
            .SelectMany(dungeon => dungeon.RoomMapIds.Append(dungeon.EntranceMapId).Append(dungeon.ExitMapId))
            .Count(map => map < 0 || !mapIds.Contains((uint)map));
    }

    public static byte[] WriteDungeons(IEnumerable<Dungeon> dungeons)
    {
        return JsonTable.Write(dungeons, (json, dungeon) =>
        {
            json.WriteNumber("id", dungeon.Id);
            JsonTable.WriteText(json, "name", dungeon.Name);
            json.WriteNumber("minLevel", dungeon.MinLevel);
            json.WriteNumber("optimalPlayerLevel", dungeon.OptimalPlayerLevel);
            json.WriteNumber("difficulty", dungeon.Difficulty);
            json.WriteNumber("entranceMapId", dungeon.EntranceMapId);
            json.WriteNumber("exitMapId", dungeon.ExitMapId);
            json.WriteStartArray("roomMapIds");

            foreach (var room in dungeon.RoomMapIds)
            {
                json.WriteNumberValue(room);
            }

            json.WriteEndArray();
            json.WriteBoolean("onKeyring", dungeon.OnKeyring);
            json.WriteStartArray("requiredItems");

            foreach (var (item, quantity) in dungeon.RequiredItems)
            {
                json.WriteStartObject();
                json.WriteNumber("itemId", item);
                json.WriteNumber("quantity", quantity);
                json.WriteEndObject();
            }

            json.WriteEndArray();
            json.WriteStartArray("bossIds");

            foreach (var boss in dungeon.BossIds)
            {
                json.WriteNumberValue(boss);
            }

            json.WriteEndArray();
        });
    }
}
