using D3B.Extractor.Items;
using D3B.Extractor.Texts;
using D3B.Extractor.Unity;

namespace D3B.Extractor.Challenges;

/// <summary>The fights' challenges of the data folder: <c>challenges.json</c>.</summary>
/// <remarks>
/// Format 7 (the owner, 2026-11-30): what each challenge asks, by the client's criteria, so that the fight's AI plays
/// for the ones it can win, as the C# version did (<c>main:docs/client.md</c>, "Challenges"; D466, D497). Its icon is
/// left out. An exclusion or a target the client lacks is kept as it is and counted.
/// </remarks>
internal static class ChallengeTables
{
    /// <summary>Reads the challenges from the client and writes them into the folder.</summary>
    /// <exception cref="InvalidDataException">A challenge is not what the extractor measured.</exception>
    public static void Extract(ClientInstall client, TextFiles texts, IReadOnlyCollection<int> monsters, DataFolder folder, TextWriter output)
    {
        var challenges = ReadChallenges(DataTable.ReadById(client, "challenges"), texts.Name);
        var (exclusions, targets) = Lacking(challenges, monsters);

        folder.Write("challenges.json", WriteChallenges(challenges));

        output.WriteLine($"Challenges: {challenges.Count:N0} challenges; {exclusions:N0} exclusions and {targets:N0} targets the client lacks");
    }

    /// <exception cref="InvalidDataException">A challenge has no name, description or completion criterion, or an id is held twice.</exception>
    public static IReadOnlyList<Challenge> ReadChallenges(IEnumerable<Fields> records, Func<long, Text?> name)
    {
        IReadOnlyList<Challenge> challenges =
        [
            .. records
                .Select(record =>
                {
                    var id = record.Int32("id");
                    var completion = record.String("completionCriterion");
                    var activation = record.String("activationCriterion");
                    var target = record.UInt32("targetMonsterId");

                    return new Challenge
                    {
                        Id = id,
                        Name = ItemTables.Named("Challenge", id, name(record.Int32("nameId"))),
                        Description = ItemTables.Named("Challenge description of challenge", id, name(record.Int32("descriptionId"))),
                        CategoryId = record.Int32("categoryId"),
                        IncompatibleIds = record.Int32Array("incompatibleChallenges"),
                        CompletionCriterion = completion.Length > 0 ? completion : throw new InvalidDataException($"Challenge {id} has no completion criterion."),
                        ActivationCriterion = activation.Length is 0 ? null : activation,
                        TargetMonsterId = target is 0 ? null : checked((int)target),
                    };
                })
                .OrderBy(challenge => challenge.Id),
        ];

        ItemTables.Unique("challenges", challenges, challenge => challenge.Id);

        return challenges;
    }

    /// <summary>Counts the exclusions naming a challenge the client lacks and the targets naming a monster the folder lacks: 80 and 3 on 3.7.14.18.</summary>
    public static (int Exclusions, int Targets) Lacking(IReadOnlyList<Challenge> challenges, IReadOnlyCollection<int> monsters)
    {
        var ids = challenges.Select(challenge => challenge.Id).ToHashSet();
        var known = monsters.ToHashSet();

        return (
            challenges.Sum(challenge => challenge.IncompatibleIds.Count(id => !ids.Contains(id))),
            challenges.Count(challenge => challenge.TargetMonsterId is { } monster && !known.Contains(monster)));
    }

    public static byte[] WriteChallenges(IEnumerable<Challenge> challenges)
    {
        return JsonTable.Write(challenges, (json, challenge) =>
        {
            json.WriteNumber("id", challenge.Id);
            JsonTable.WriteText(json, "name", challenge.Name);
            JsonTable.WriteText(json, "description", challenge.Description);
            json.WriteNumber("categoryId", challenge.CategoryId);
            json.WriteStartArray("incompatibleIds");

            foreach (var id in challenge.IncompatibleIds)
            {
                json.WriteNumberValue(id);
            }

            json.WriteEndArray();
            json.WriteString("completionCriterion", challenge.CompletionCriterion);
            json.WriteString("activationCriterion", challenge.ActivationCriterion);

            if (challenge.TargetMonsterId is { } monster)
            {
                json.WriteNumber("targetMonsterId", monster);
            }
            else
            {
                json.WriteNull("targetMonsterId");
            }
        });
    }
}
