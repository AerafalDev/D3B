using D3B.Bot.Characters;
using D3B.Bot.Dungeons;
using D3B.Bot.Tests.Runtime;
using D3B.Data.Dungeons;

namespace D3B.Bot.Tests.Dungeons;

/// <summary>A dungeon of the Source, new in client 3.8.2.5, which requires no object and is on no keyring (D608).</summary>
public sealed class DungeonKeysTests
{
    private static readonly DungeonCatalog _dungeons = new(
        new[] { new Dungeon(210, 1, 190, 200, 241_972_244, 241_972_244, false, 0, 1, 0, 0, 0, 0, 0, 0) },
        new long[] { 246_415_360 },
        ReadOnlyMemory<DungeonObject>.Empty,
        ReadOnlyMemory<int>.Empty,
        ReadOnlyMemory<int>.Empty,
        ReadOnlyMemory<int>.Empty,
        ReadOnlyMemory<int>.Empty,
        ReadOnlyMemory<int>.Empty,
        ReadOnlyMemory<int>.Empty);

    private static readonly CharacterState _emptyHanded = new() { Key = TestPlay.Key, Name = "Character" };

    [Fact]
    public void ADungeonRequiringNoObjectIsEnteredEmptyHanded()
    {
        Assert.True(DungeonActivity.CarriesKey(_emptyHanded, _dungeons, _dungeons.Dungeons.Span[0]));
    }

    [Fact]
    public void AFollowerLacksNoKeyOfADungeonRequiringNoObjectSoNoneIsGiven()
    {
        Assert.Empty(DungeonKeys.Lacking(_emptyHanded, _dungeons, _dungeons.Dungeons.Span[0]));
        Assert.Empty(DungeonKeys.Spare(_emptyHanded, _dungeons, _dungeons.Dungeons.Span[0]));
    }
}
