using D3B.Data.Banks;
using D3B.Data.Breeds;
using D3B.Data.Challenges;
using D3B.Data.Dungeons;
using D3B.Data.Characteristics;
using D3B.Data.Effects;
using D3B.Data.Hints;
using D3B.Data.Icons;
using D3B.Data.Interactives;
using D3B.Data.Items;
using D3B.Data.Jobs;
using D3B.Data.Monsters;
using D3B.Data.Npcs;
using D3B.Data.Packs;
using D3B.Data.Spells;
using D3B.Data.WorldMaps;

namespace D3B.Data;

/// <summary>The game tables of a pack, each read once, when first asked for, then kept.</summary>
public sealed class GameTables
{
    private readonly Lazy<ItemCatalog> _items;
    private readonly Lazy<WeaponCatalog> _weapons;
    private readonly Lazy<JobCatalog> _jobs;
    private readonly Lazy<InteractiveCatalog> _interactives;
    private readonly Lazy<BankCatalog> _banks;
    private readonly Lazy<NpcCatalog> _npcs;
    private readonly Lazy<IconCatalog> _icons;
    private readonly Lazy<HintCatalog> _hints;
    private readonly Lazy<ChallengeCatalog> _challenges;
    private readonly Lazy<DungeonCatalog> _dungeons;
    private readonly Lazy<SpellCatalog> _spells;
    private readonly Lazy<SpellStateCatalog> _states;
    private readonly Lazy<EffectCatalog> _effects;
    private readonly Lazy<MonsterCatalog> _monsters;
    private readonly Lazy<DropCatalog> _drops;
    private readonly Lazy<BreedCatalog> _breeds;
    private readonly Lazy<CharacteristicCatalog> _characteristics;
    private readonly Lazy<WorldMapCatalog> _worldMaps;

    /// <summary>Gets the items and their types.</summary>
    /// <exception cref="KeyNotFoundException">The pack holds no items.</exception>
    /// <exception cref="PackFormatException">Their entry is damaged.</exception>
    public ItemCatalog Items => _items.Value;

    /// <summary>Gets the weapons, their effects and the zones of their types.</summary>
    /// <exception cref="KeyNotFoundException">The pack holds no weapons.</exception>
    /// <exception cref="PackFormatException">Their entry is damaged.</exception>
    public WeaponCatalog Weapons => _weapons.Value;

    /// <summary>Gets the jobs and the skills.</summary>
    /// <exception cref="KeyNotFoundException">The pack holds no jobs.</exception>
    /// <exception cref="PackFormatException">Their entry is damaged.</exception>
    public JobCatalog Jobs => _jobs.Value;

    /// <summary>Gets the kinds of interactive elements.</summary>
    /// <exception cref="KeyNotFoundException">The pack holds no interactives.</exception>
    /// <exception cref="PackFormatException">Their entry is damaged.</exception>
    public InteractiveCatalog Interactives => _interactives.Value;

    /// <summary>Gets the banks and the bankers.</summary>
    /// <exception cref="KeyNotFoundException">The pack holds no banks.</exception>
    /// <exception cref="PackFormatException">Their entry is damaged.</exception>
    public BankCatalog Banks => _banks.Value;

    /// <summary>Gets the non-player characters with the texts of the questions they ask and the replies they offer (D385).</summary>
    /// <exception cref="KeyNotFoundException">The pack holds no NPCs.</exception>
    /// <exception cref="PackFormatException">Their entry is damaged.</exception>
    public NpcCatalog Npcs => _npcs.Value;

    /// <summary>Gets the icons of the items a harvest names and of the professions.</summary>
    /// <exception cref="KeyNotFoundException">The pack holds no icons.</exception>
    /// <exception cref="PackFormatException">Their entry is damaged.</exception>
    public IconCatalog Icons => _icons.Value;

    /// <summary>Gets the hints of the world map, their categories and their pictures (D414).</summary>
    /// <exception cref="KeyNotFoundException">The pack holds no hints.</exception>
    /// <exception cref="PackFormatException">Their entry is damaged.</exception>
    public HintCatalog Hints => _hints.Value;

    /// <summary>Gets the client's challenges, their texts and their criteria (D466).</summary>
    /// <exception cref="KeyNotFoundException">The pack holds no challenges.</exception>
    /// <exception cref="PackFormatException">Their entry is damaged.</exception>
    public ChallengeCatalog Challenges => _challenges.Value;

    /// <summary>Gets the client's dungeons, and their keepers' and exits' replies (D520).</summary>
    /// <exception cref="KeyNotFoundException">The pack holds no dungeons.</exception>
    /// <exception cref="PackFormatException">Their entry is damaged.</exception>
    public DungeonCatalog Dungeons => _dungeons.Value;

    /// <summary>Gets the spells, their levels and effects, their variants, and the Rogue's bombs and walls.</summary>
    /// <exception cref="KeyNotFoundException">The pack holds no spells.</exception>
    /// <exception cref="PackFormatException">Their entry is damaged.</exception>
    public SpellCatalog Spells => _spells.Value;

    /// <summary>Gets the states fighters may be in.</summary>
    /// <exception cref="KeyNotFoundException">The pack holds no states.</exception>
    /// <exception cref="PackFormatException">Their entry is damaged.</exception>
    public SpellStateCatalog States => _states.Value;

    /// <summary>Gets the effects spells and items name.</summary>
    /// <exception cref="KeyNotFoundException">The pack holds no effects.</exception>
    /// <exception cref="PackFormatException">Their entry is damaged.</exception>
    public EffectCatalog Effects => _effects.Value;

    /// <summary>Gets the monsters, their grades and spells, and their races.</summary>
    /// <exception cref="KeyNotFoundException">The pack holds no monsters.</exception>
    /// <exception cref="PackFormatException">Their entry is damaged.</exception>
    public MonsterCatalog Monsters => _monsters.Value;

    /// <summary>Gets the items the monsters drop and the conditions they drop under (D608).</summary>
    /// <exception cref="KeyNotFoundException">The pack holds no drops.</exception>
    /// <exception cref="PackFormatException">Their entry is damaged.</exception>
    public DropCatalog Drops => _drops.Value;

    /// <summary>Gets the breeds, their spells, roles and costs.</summary>
    /// <exception cref="KeyNotFoundException">The pack holds no breeds.</exception>
    /// <exception cref="PackFormatException">Their entry is damaged.</exception>
    public BreedCatalog Breeds => _breeds.Value;

    /// <summary>Gets the characteristics, and the formulas that scale a monster's.</summary>
    /// <exception cref="KeyNotFoundException">The pack holds no characteristics.</exception>
    /// <exception cref="PackFormatException">Their entry is damaged.</exception>
    public CharacteristicCatalog Characteristics => _characteristics.Value;

    /// <summary>Gets the worlds the client draws a map of and the zooms of their images; the tiles are read apart, by <see cref="WorldMapTiles"/>.</summary>
    /// <exception cref="KeyNotFoundException">The pack holds no world maps.</exception>
    /// <exception cref="PackFormatException">Their entry is damaged.</exception>
    public WorldMapCatalog WorldMaps => _worldMaps.Value;

    /// <summary>Initializes a new instance of the <see cref="GameTables"/> class.</summary>
    /// <param name="pack">The pack holding the tables.</param>
    public GameTables(GamePack pack)
    {
        ArgumentNullException.ThrowIfNull(pack);

        // Publication only: a failed read is not remembered, so that a later call reads again.
        _items = new Lazy<ItemCatalog>(() => pack.Read<ItemCatalog>(ItemCatalog.EntryName), LazyThreadSafetyMode.PublicationOnly);
        _weapons = new Lazy<WeaponCatalog>(() => pack.Read<WeaponCatalog>(WeaponCatalog.EntryName), LazyThreadSafetyMode.PublicationOnly);
        _jobs = new Lazy<JobCatalog>(() => pack.Read<JobCatalog>(JobCatalog.EntryName), LazyThreadSafetyMode.PublicationOnly);
        _interactives = new Lazy<InteractiveCatalog>(() => pack.Read<InteractiveCatalog>(InteractiveCatalog.EntryName), LazyThreadSafetyMode.PublicationOnly);
        _banks = new Lazy<BankCatalog>(() => pack.Read<BankCatalog>(BankCatalog.EntryName), LazyThreadSafetyMode.PublicationOnly);
        _npcs = new Lazy<NpcCatalog>(() => pack.Read<NpcCatalog>(NpcCatalog.EntryName), LazyThreadSafetyMode.PublicationOnly);
        _icons = new Lazy<IconCatalog>(() => pack.Read<IconCatalog>(IconCatalog.EntryName), LazyThreadSafetyMode.PublicationOnly);
        _hints = new Lazy<HintCatalog>(() => pack.Read<HintCatalog>(HintCatalog.EntryName), LazyThreadSafetyMode.PublicationOnly);
        _challenges = new Lazy<ChallengeCatalog>(() => pack.Read<ChallengeCatalog>(ChallengeCatalog.EntryName), LazyThreadSafetyMode.PublicationOnly);
        _dungeons = new Lazy<DungeonCatalog>(() => pack.Read<DungeonCatalog>(DungeonCatalog.EntryName), LazyThreadSafetyMode.PublicationOnly);
        _spells = new Lazy<SpellCatalog>(() => pack.Read<SpellCatalog>(SpellCatalog.EntryName), LazyThreadSafetyMode.PublicationOnly);
        _states = new Lazy<SpellStateCatalog>(() => pack.Read<SpellStateCatalog>(SpellStateCatalog.EntryName), LazyThreadSafetyMode.PublicationOnly);
        _effects = new Lazy<EffectCatalog>(() => pack.Read<EffectCatalog>(EffectCatalog.EntryName), LazyThreadSafetyMode.PublicationOnly);
        _monsters = new Lazy<MonsterCatalog>(() => pack.Read<MonsterCatalog>(MonsterCatalog.EntryName), LazyThreadSafetyMode.PublicationOnly);
        _drops = new Lazy<DropCatalog>(() => pack.Read<DropCatalog>(DropCatalog.EntryName), LazyThreadSafetyMode.PublicationOnly);
        _breeds = new Lazy<BreedCatalog>(() => pack.Read<BreedCatalog>(BreedCatalog.EntryName), LazyThreadSafetyMode.PublicationOnly);
        _characteristics = new Lazy<CharacteristicCatalog>(() => pack.Read<CharacteristicCatalog>(CharacteristicCatalog.EntryName), LazyThreadSafetyMode.PublicationOnly);
        _worldMaps = new Lazy<WorldMapCatalog>(() => pack.Read<WorldMapCatalog>(WorldMapCatalog.EntryName), LazyThreadSafetyMode.PublicationOnly);
    }
}
