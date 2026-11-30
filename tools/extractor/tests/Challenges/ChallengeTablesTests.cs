using D3B.Extractor.Challenges;
using D3B.Extractor.Code;
using D3B.Extractor.Monsters;
using D3B.Extractor.Tests.Unity;
using D3B.Extractor.Texts;
using D3B.Extractor.Unity;
using static D3B.Extractor.Tests.Unity.Trees;

namespace D3B.Extractor.Tests.Challenges;

public sealed class ChallengeTablesTests
{
    private static readonly Text _zombie = new() { Fr = "Zombie", En = "Zombie", De = "Zombie", Es = "Zombi", Pt = "Zumbi" };
    private static readonly Text _zombieDescription = new() { Fr = "Utiliser 1 PM par tour.", En = "Use 1 MP per turn.", De = "1 BP pro Runde nutzen.", Es = "Usa 1 PM por turno.", Pt = "Use 1 PM por turno." };

    private static readonly Challenge _first = new()
    {
        Id = 1,
        Name = _zombie,
        Description = _zombieDescription,
        CategoryId = 1,
        IncompatibleIds = [2, 805],
        CompletionCriterion = "TM=1,0",
        ActivationCriterion = "GL>4,0",
        TargetMonsterId = null,
    };

    private static readonly Challenge _boss = new()
    {
        Id = 2,
        Name = _zombie,
        Description = _zombieDescription,
        CategoryId = 9,
        IncompatibleIds = [],
        CompletionCriterion = "TM=1,0",
        ActivationCriterion = null,
        TargetMonsterId = 47,
    };

    [Fact]
    public void ChallengesAreWrittenAsTheAppReadsThem()
    {
        // The app's own tests read the same fixture (src-tauri/src/data/fight/).
        Assert.Equal(Fixture("challenges.json"), ChallengeTables.WriteChallenges([_first, _boss]));
    }

    [Fact]
    public void AChallengeIsReadFieldByField()
    {
        var texts = new Dictionary<long, Text> { [742] = _zombie, [1194110] = _zombieDescription };
        var challenges = ChallengeTables.ReadChallenges([ChallengeRecord(2, "", 47), ChallengeRecord(1, "GL>4,0", 0)], texts.GetValueOrDefault);

        Assert.Equal([1, 2], challenges.Select(challenge => challenge.Id));
        Assert.Equal(("Zombie", "Utiliser 1 PM par tour.", 1, "TM=1,0", "GL>4,0", null), (challenges[0].Name.Fr, challenges[0].Description.Fr, challenges[0].CategoryId, challenges[0].CompletionCriterion, challenges[0].ActivationCriterion, challenges[0].TargetMonsterId));
        Assert.Equal([2, 805], challenges[0].IncompatibleIds);
        Assert.Equal((null, 47), (challenges[1].ActivationCriterion, challenges[1].TargetMonsterId));
    }

    [Fact]
    public void AChallengeWithoutANameOrACompletionCriterionOrHeldTwiceIsRefused()
    {
        var texts = new Dictionary<long, Text> { [742] = _zombie, [1194110] = _zombieDescription };

        Assert.Equal("Challenge 1 names text 0.", Assert.Throws<InvalidDataException>(() => ChallengeTables.ReadChallenges([ChallengeRecord(1, "", 0)], _ => null)).Message);
        Assert.Equal("Challenge 1 has no completion criterion.", Assert.Throws<InvalidDataException>(() => ChallengeTables.ReadChallenges([ChallengeRecord(1, "", 0, completion: "")], texts.GetValueOrDefault)).Message);
        Assert.Throws<InvalidDataException>(() => ChallengeTables.ReadChallenges([ChallengeRecord(1, "", 0), ChallengeRecord(1, "", 0)], texts.GetValueOrDefault));
    }

    [Fact]
    public void TheExclusionsAndTargetsTheClientLacksAreCounted()
    {
        Assert.Equal((1, 0), ChallengeTables.Lacking([_first, _boss], [47]));
        Assert.Equal((1, 1), ChallengeTables.Lacking([_first, _boss], []));
    }

    [Fact]
    public void TheInstalledClientsChallengesAreAsMeasured()
    {
        var client = Installed.Client("3.7.14.18");
        var texts = TextFiles.Open(client);
        var challenges = ChallengeTables.ReadChallenges(DataTable.ReadById(client, "challenges"), texts.Name);

        using var code = ClientCode.Open(client);

        // The targets are checked against the monsters the folder holds, as the extraction does: 6 of a race left out.
        var (monsters, _, _, _) = MonsterTables.Kept(
            MonsterTables.ReadMonsters(DataTable.ReadById(client, "monsters"), texts.Name, code.FlagEnum("MonsterFlags")),
            MonsterTables.ReadRaces(DataTable.ReadById(client, "monsterraces"), texts.Name),
            MonsterTables.ReadSuperRaces(DataTable.ReadById(client, "monstersuperraces"), texts.Name),
            [.. DataTable.ReadById(client, "items").Select(item => item.Int32("id"))],
            DataTable.ReadById(client, "subareas").Select(record => record.Int32Array("monsters")));

        // 3.7.14.18, measured for format 7 (docs/data.md): 842 challenges, 43 a fight's own, 25 offered on no criterion,
        // 713 naming a monster; 80 exclusions and 3 targets the client lacks.
        Assert.Equal((842, 43, 25, 713), (challenges.Count, challenges.Count(challenge => challenge.CategoryId is 1), challenges.Count(challenge => challenge.ActivationCriterion is null), challenges.Count(challenge => challenge.TargetMonsterId is not null)));
        Assert.Equal((80, 3), ChallengeTables.Lacking(challenges, [.. monsters.Select(monster => monster.Id)]));
    }

    // A challenge's record as the client lays it out (3.7.14.18), its icon left out.
    private static Fields ChallengeRecord(int id, string activation, uint target, string completion = "TM=1,0")
    {
        var tree = TypeTree.Build("ChallengeData",
        [
            Node(0, "ChallengeData", "Base"),
            Node(1, "int", "id", 4),
            Node(1, "int", "nameId", 4),
            Node(1, "int", "descriptionId", 4),
            .. Vector(1, "incompatibleChallenges", "int", 4),
            Node(1, "int", "categoryId", 4),
            .. Trees.String(1, "completionCriterion"),
            .. Trees.String(1, "activationCriterion"),
            Node(1, "unsigned int", "targetMonsterId", 4),
        ]);
        var bytes = new ObjectBytes();

        bytes.Int32(id);
        bytes.Int32(742);
        bytes.Int32(1194110);
        bytes.Int32(target is 0 ? 2 : 0);

        if (target is 0)
        {
            bytes.Int32(2);
            bytes.Int32(805);
        }

        bytes.Int32(target is 0 ? 1 : 9);
        bytes.String(completion);
        bytes.String(activation);
        bytes.Raw(BitConverter.GetBytes(target));

        var data = bytes.ToArray();
        var reader = new ObjectReader(data, tree);
        var fields = Fields.Read(ref reader, 0, tree.Name);

        reader.ExpectEnd();

        return fields;
    }

    private static byte[] Fixture(string name)
    {
        return File.ReadAllBytes(Path.Combine(AppContext.BaseDirectory, "fixtures", "challenges", name));
    }
}
