using System.Collections.Frozen;
using System.Collections.Immutable;
using D3B.Bot.Characters;
using D3B.Data.Monsters;

namespace D3B.Bot.Fights;

/// <summary>The archmonsters' souls a character captures, by the soul stone it wears and the spell it casts (D565).</summary>
/// <remarks>
/// Measured in the client 3.7.14.18 (D533): spell 413 "Capture d'âmes", 4 AP on the caster itself, every 3 rounds, castable
/// only while a soul stone is worn, puts the caster in a state that captures the souls of the creatures vanquished as the
/// fight ends; since 3.5, only archmonsters' and bosses' souls. The stone worn must capture the group's highest level.
/// </remarks>
public static class SoulCapture
{
    /// <summary>The spell that captures souls, "Capture d'âmes".</summary>
    public const int SpellId = 413;

    /// <summary>The state the capture puts its caster in, "Capture d'âme": the fight's vanquished souls go to the stone only if it ends while the state lasts.</summary>
    /// <remarks>Measured in the pack of the client 3.8.4.9 (D632): the spell's effect 950 on its caster, value 2, for 2 turns.</remarks>
    public const int CaptureState = 2;

    /// <summary>The state a worn soul stone gives the character, which the capture asks for: its criterion HS=2768 (D565).</summary>
    public const int StoneState = 2_768;

    /// <summary>Gets the crafted soul stones, items of type 83, by item: the highest level each captures.</summary>
    /// <remarks>Measured in the client 3.7.14.18 (D533): effect 705 of each, the largest capturing every level.</remarks>
    public static FrozenDictionary<int, int> Stones { get; } = new Dictionary<int, int>
    {
        [9_686] = 50,
        [9_687] = 100,
        [9_688] = 150,
        [9_689] = 190,
        [9_690] = int.MaxValue,
    }.ToFrozenDictionary();

    /// <summary>Gets the smallest stone carried, or worn in the fight consumable slot, that captures a level.</summary>
    /// <param name="inventory">The character's stacks.</param>
    /// <param name="level">The group's highest level.</param>
    /// <returns>The stack of the stone, the one worn on a tie; null when none captures the level.</returns>
    public static InventoryItem? StoneFor(IEnumerable<InventoryItem> inventory, int level)
    {
        ArgumentNullException.ThrowIfNull(inventory);

        // The owner's choice (D565): the smallest that suffices, so that the large stones are kept for the high levels.
        return inventory
            .Where(stack => stack.Quantity > 0 && stack.Position is InventoryItem.NotWorn or InventoryItem.FightConsumable && Stones.TryGetValue(stack.ItemId, out var most) && most >= level)
            .OrderBy(stack => Stones[stack.ItemId])
            .ThenByDescending(stack => stack.Position is InventoryItem.FightConsumable)
            .FirstOrDefault();
    }

    /// <summary>Gets the level a group's soul capture needs: its highest monster's, when it holds an archmonster.</summary>
    /// <param name="group">The group on the map.</param>
    /// <param name="monsters">The pack's monsters, whose flags each has.</param>
    /// <returns>The level, or null when the group holds no archmonster.</returns>
    public static int? LevelToCapture(MapMonsterGroup group, MonsterCatalog monsters)
    {
        ArgumentNullException.ThrowIfNull(group);
        ArgumentNullException.ThrowIfNull(monsters);

        return HoldsArchmonster(group, monsters) ? group.Monsters.Max(member => member.Level) : null;
    }

    /// <summary>Gets whether a group on the map holds an archmonster.</summary>
    /// <param name="group">The group on the map.</param>
    /// <param name="monsters">The pack's monsters, whose flags each has.</param>
    /// <returns>Whether it does.</returns>
    public static bool HoldsArchmonster(MapMonsterGroup group, MonsterCatalog monsters)
    {
        ArgumentNullException.ThrowIfNull(group);
        ArgumentNullException.ThrowIfNull(monsters);

        return group.Monsters.Any(member => IsArchmonster(member.MonsterId, monsters));
    }

    /// <summary>Gets whether an archmonster is among a fight's enemies, alive or dead: the souls of those vanquished are captured as it ends.</summary>
    /// <param name="fight">The fight, as the bot knows it.</param>
    /// <param name="monsters">The pack's monsters, whose flags each has.</param>
    /// <returns>Whether one is.</returns>
    public static bool HoldsArchmonster(FightState fight, MonsterCatalog monsters)
    {
        ArgumentNullException.ThrowIfNull(fight);
        ArgumentNullException.ThrowIfNull(monsters);

        return fight.Fighters.Values.Any(fighter => fighter.Team != fight.Team && fighter.MonsterId is { } id && IsArchmonster(id, monsters));
    }

    /// <summary>Gets the fight's enemy archmonsters still alive, which a capture not yet in its state spares (D632).</summary>
    /// <param name="fight">The fight, as the bot knows it.</param>
    /// <param name="monsters">The pack's monsters, whose flags each has.</param>
    /// <returns>Their fighters' ids.</returns>
    public static ImmutableArray<long> ArchmonstersAlive(FightState fight, MonsterCatalog monsters)
    {
        ArgumentNullException.ThrowIfNull(fight);
        ArgumentNullException.ThrowIfNull(monsters);

        return [.. fight.Fighters.Values.Where(fighter => fighter.IsAlive && fighter.Team != fight.Team && fighter.MonsterId is { } id && IsArchmonster(id, monsters)).Select(fighter => fighter.Id)];
    }

    private static bool IsArchmonster(int monsterId, MonsterCatalog monsters)
    {
        return monsters.TryGetMonster(monsterId, out var monster) && monster.Properties.HasFlag(MonsterProperties.IsMiniBoss);
    }
}
