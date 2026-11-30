using D3B.Extractor.Texts;

namespace D3B.Extractor.Dungeons;

/// <summary>A dungeon, its rooms, its door and the keys it asks for, as <c>DungeonData</c> holds it.</summary>
internal sealed class Dungeon
{
    public required int Id { get; init; }

    public required Text Name { get; init; }

    /// <summary>Gets the least level of a character to enter.</summary>
    public required int MinLevel { get; init; }

    /// <summary>Gets the level the client advises, its <c>optimalPlayerLevel</c>.</summary>
    public required int OptimalPlayerLevel { get; init; }

    /// <summary>Gets its difficulty, 0 to 5.</summary>
    public required int Difficulty { get; init; }

    /// <summary>Gets the map its door is on, outside: the only place the data says where a dungeon is (<c>main:docs/client.md</c>, "Dungeons").</summary>
    public required int EntranceMapId { get; init; }

    /// <summary>Gets the map one leaves it to.</summary>
    public required int ExitMapId { get; init; }

    /// <summary>Gets its rooms' maps, in the client's order, which is not the order they are walked in.</summary>
    public required IReadOnlyList<int> RoomMapIds { get; init; }

    /// <summary>Gets whether the keyring opens it.</summary>
    public required bool OnKeyring { get; init; }

    /// <summary>Gets the items it asks for to enter, its keys, and how many of each.</summary>
    public required IReadOnlyList<(int ItemId, int Quantity)> RequiredItems { get; init; }

    /// <summary>Gets its bosses, ids of <c>monsters.json</c>.</summary>
    public required IReadOnlyList<int> BossIds { get; init; }
}
