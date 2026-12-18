using D3B.Bot.Settings;
using D3B.Bot.Tests;
using D3B.Bot.Tests.Runtime;
using D3B.Bot.Tests.Settings;
using D3B.Data;
using D3B.Data.Banks;
using D3B.Data.Breeds;
using D3B.Data.Hints;
using D3B.Data.Icons;
using D3B.Data.Interactives;
using D3B.Data.Jobs;
using D3B.Data.Monsters;
using D3B.Data.Npcs;
using D3B.Data.Packs;
using D3B.Data.Spells;
using D3B.Data.Tests;
using D3B.Data.Texts;

namespace D3B.App.Tests;

/// <summary>The game's values of a small world, named in French, English and Spanish by a pack's texts, as the app's pickers read them.</summary>
/// <remarks>
/// Its tables name what the map of <see cref="TestPlay"/> holds, as the map page names it: the tree and the door its
/// server describes, the tree's skill, which gathers, the door's, the banker, and a monster its fights meet.
/// </remarks>
internal sealed class TestGameData : IDisposable
{
    /// <summary>A monster the pack names.</summary>
    public const int Gobball = 3_271;

    /// <summary>An NPC the pack names, with the texts of its portal's dialog.</summary>
    public const int NpcId = 1_088;

    /// <summary>A breed the pack names, with one spell of its own and that spell's pair.</summary>
    public const int Sacrier = 11;

    /// <summary>The breed's spell, the first of its pair.</summary>
    public const int Berserk = 12_735;

    /// <summary>The other spell of the pair.</summary>
    public const int Punishment = 12_736;

    /// <summary>A common spell, which every character has whatever its breed (D634), the first of its pair.</summary>
    public const int Chaferfu = 373;

    /// <summary>The other common spell of the pair.</summary>
    public const int ChaferfuLancer = 24_028;

    private static readonly (int Id, string French, string English, string Spanish)[] _names =
    [
        (101, "Amakna", "Amakna", "Amakna"),
        (102, "Astrub", "Astrub", "Astrub"),
        (110, "Forêt d'Amakna", "Amakna Forest", "Bosque de Amakna"),
        (111, "Collines d'Amakna", "Amakna Hills", "Colinas de Amakna"),
        (120, "Cité d'Astrub", "Astrub City", "Ciudad de Astrub"),
        (202, "Bûcheron", "Lumberjack", "Leñador"),
        (224, "Mineur", "Miner", "Minero"),
        (403, "Frêne", "Ash", "Fresno"),
        (404, "Châtaignier", "Chestnut", "Castaño"),
        (412, "Fer", "Iron", "Hierro"),
        (501, "Frêne", "Ash tree", "Fresno"),
        (502, "Porte", "Door", "Puerta"),
        (503, "Couper", "Cut", "Talar"),
        (504, "Entrer", "Enter", "Entrar"),
        (505, "Banquier", "Banker", "Banquero"),
        (506, "Bouftou", "Gobball", "Jalató"),
        (510, "Maître Anemo", "Master Anemo", "Maestro Anemo"),
        (511, "Je souhaite partir pour Astrub", "I want to leave for Astrub", "Deseo partir hacia Astrub"),
        (512, "Oui, partons", "Yes, let's go", "Sí, vamos"),
        (513, "Non, je reste", "No, I stay", "No, me quedo"),
        (514, "Bienvenue ! Souhaites-tu quitter Incarnam ?", "Welcome! Do you want to leave Incarnam?", "¡Bienvenido! ¿Quieres dejar Incarnam?"),
        (515, "Es-tu sûr de vouloir partir ?", "Are you sure you want to leave?", "¿Seguro que quieres partir?"),
        (601, "Ateliers", "Workshops", "Talleres"),
        (602, "Donjons", "Dungeons", "Mazmorras"),
        (603, "Transports", "Transports", "Transportes"),
        (611, "Zaap", "Zaap", "Zaap"),
        (612, "Garde-manger du Rat Blanc", "White Rat Larder", "Despensa de la Rata Blanca"),
        (613, "Atelier des paysans", "Farmers' Workshop", "Taller de los campesinos"),
        (614, "Bateau vers Amakna", "Boat to Amakna", "Barco hacia Amakna"),
        (620, "Sacrieur", "Sacrier", "Sacrógrito"),
        (621, "Berserk", "Berserk", "Berserk"),
        (622, "Punition", "Punishment", "Castigo"),
        (623, "Invocation de Chaferfu", "Summoning of Chaferfu", "Invocación de Chaferfu"),
        (624, "Invocation de Chaferfu Lancier", "Summoning of Chaferfu Lancer", "Invocación de Chaferfu Lancero"),
    ];

    private static readonly int[] _hintPictures = [311, 410, 422];

    private readonly TemporaryDirectory _directory = new();
    private readonly GamePack _pack;

    public GameReferences References { get; } = TestReferences.Game();

    public GameTexts Texts { get; }

    public GameTables Tables { get; }

    public TestGameData()
    {
        var path = _directory.Combine("texts.pack");
        var info = new PackInfo { ClientVersion = TestInstall.Version, Fingerprint = "0123456789abcdef", ExtractorVersion = "0.0.0-test" };

        using (var stream = File.Create(path))
        using (var writer = new PackWriter(stream, info, 3))
        {
            writer.Add(TextTable.EntryName(TextLanguages.French), new TextTable(TextLanguages.French, [.. _names.Select(name => name.Id)], [.. _names.Select(name => name.French)]));
            writer.Add(TextTable.EntryName(TextLanguages.English), new TextTable(TextLanguages.English, [.. _names.Select(name => name.Id)], [.. _names.Select(name => name.English)]));
            writer.Add(TextTable.EntryName(TextLanguages.Spanish), new TextTable(TextLanguages.Spanish, [.. _names.Select(name => name.Id)], [.. _names.Select(name => name.Spanish)]));
            writer.Add(InteractiveCatalog.EntryName, new InteractiveCatalog(new[] { new Interactive(34, 501), new Interactive(316, 502) }));
            writer.Add(JobCatalog.EntryName, new JobCatalog(
                new[] { new Job(Job.Base, 200, Job.NoIcon), new Job(TestReferences.Lumberjack, 202, 1) },
                new[] { new Skill(TestPlay.TreeSkillId, 503, TestReferences.Lumberjack, 289, 1, 1, false), new Skill(184, 504, Job.Base, Skill.NoItem, 0, 1, false) }));
            writer.Add(BankCatalog.EntryName, new BankCatalog(Array.Empty<Bank>(), new[] { new Banker(TestPlay.BankerNpcId, 505, 0, 1) }, new[] { TestPlay.ChestReplyId }));
            writer.Add(NpcCatalog.EntryName, new NpcCatalog(
                new[] { new Npc(NpcId, 510) },
                new[] { new NpcText(36_977, 512), new NpcText(36_978, 513), new NpcText(36_979, 511) },
                new[] { new NpcText(30_637, 514), new NpcText(30_638, 515) }));
            writer.Add(HintCatalog.EntryName, new HintCatalog(
                new Hint[]
                {
                    new(1, 9, 410, 611, 1, 1, 3, 0, 0),
                    new(2, 6, 422, 612, 2, 1, 2, 0, 110),
                    new(3, 3, 311, 613, 3, 1, 1, 0, 0),
                    new(4, 9, 413, 614, 7, 2, 1, 1, 0),
                },
                new HintCategory[] { new(3, 601), new(6, 602), new(9, 603) },
                new IconTable(2, _hintPictures, Enumerable.Range(0, _hintPictures.Length * 16).Select(value => (byte)(value + 1)).ToArray())));
            writer.Add(MonsterCatalog.EntryName, new MonsterCatalog(
                new[] { new Monster { Id = Gobball, NameId = 506 } },
                ReadOnlyMemory<MonsterGrade>.Empty,
                ReadOnlyMemory<MonsterSpell>.Empty,
                ReadOnlyMemory<byte>.Empty,
                ReadOnlyMemory<MonsterRatio>.Empty,
                ReadOnlyMemory<MonsterRace>.Empty,
                ReadOnlyMemory<MonsterRace>.Empty));
            writer.Add(BreedCatalog.EntryName, new BreedCatalog(
                new[] { new Breed { Id = Sacrier, NameId = 620, FirstSpell = 0, SpellCount = 1 } },
                new[] { Berserk },
                Array.Empty<BreedRole>(),
                Array.Empty<BreedRoleValue>(),
                Array.Empty<BreedStatCost>(),
                Array.Empty<BreedLineage>(),
                Array.Empty<BreedLineageSpell>()));
            writer.Add(SpellCatalog.EntryName, new SpellCatalog(
                new[] { new Spell { Id = Chaferfu, NameId = 623 }, new Spell { Id = Berserk, NameId = 621 }, new Spell { Id = Punishment, NameId = 622 }, new Spell { Id = ChaferfuLancer, NameId = 624 } },
                Array.Empty<SpellLevel>(),
                Array.Empty<int>(),
                Array.Empty<SpellEffect>(),
                Array.Empty<SpellPreviewZone>(),
                Array.Empty<int>(),
                Array.Empty<string>(),
                new[] { new SpellVariant(1, Sacrier, Berserk, Punishment), new SpellVariant(2, SpellVariant.CommonBreed, Chaferfu, ChaferfuLancer) },
                Array.Empty<SpellBomb>(),
                Array.Empty<SpellBombWall>()));
            writer.Complete();
        }

        _pack = GamePack.Open(path);
        Texts = new GameTexts(_pack);
        Tables = new GameTables(_pack);
    }

    public void Dispose()
    {
        _pack.Dispose();
        _directory.Dispose();
    }
}
