using System.Globalization;
using System.Text.Json;
using D3B.Extractor.Unity;

namespace D3B.Extractor.Monsters;

/// <summary>Reads and writes what a fight needs of a monster: its grades' characteristics and its spells (format 7, the owner, 2026-11-30).</summary>
internal static class MonsterFight
{
    /// <summary>The elements of a grade's resistances, in the order the folder writes them, as the client's field names end.</summary>
    public static readonly IReadOnlyList<string> Elements = ["Neutral", "Earth", "Fire", "Water", "Air"];

    /// <summary>Reads a grade's characteristics.</summary>
    public static MonsterGrade Grade(Fields grade)
    {
        var starting = grade.Int32("startingSpellId");

        return new MonsterGrade
        {
            LifePoints = grade.Int32("lifePoints"),
            ActionPoints = grade.Int16("actionPoints"),
            MovementPoints = grade.Int16("movementPoints"),
            Resistances = [.. Elements.Select(element => (int)grade.Int16($"reduction{element}"))],
            FlatResistances = [.. Elements.Select(element => (int)grade.Int16($"reduction{element}Flat"))],
            StartingSpellLevelId = starting is 0 ? null : starting,
        };
    }

    /// <summary>Reads a monster's spells and each one's text of grades.</summary>
    /// <exception cref="InvalidDataException">The two lists differ in length, or a text is not the pairs the extractor measured.</exception>
    public static IReadOnlyList<MonsterSpell> Spells(int monster, IReadOnlyList<int> spells, IReadOnlyList<string> grades)
    {
        if (spells.Count != grades.Count)
        {
            throw new InvalidDataException($"Monster {monster} lists {spells.Count} spells and {grades.Count} texts of their grades.");
        }

        return [.. spells.Select((spell, i) => new MonsterSpell { SpellId = spell, Grades = Pairs(monster, spell, grades[i]) })];
    }

    /// <summary>Reads a text of grades, pairs of a spell's grade and a level, such as <c>1,16;1,17</c>, a level written <c>null</c> for none.</summary>
    /// <exception cref="InvalidDataException">The text is not such pairs.</exception>
    public static IReadOnlyList<(int Grade, int? Level)> Pairs(int monster, int spell, string text)
    {
        var pairs = new List<(int Grade, int? Level)>();

        foreach (var pair in text.Split(';'))
        {
            var parts = pair.Split(',');

            if (parts.Length is not 2 || !TryNumber(parts[0], out var grade) || !(parts[1] is "null" || TryNumber(parts[1], out _)))
            {
                throw new InvalidDataException($"Monster {monster}'s spell {spell} has grades '{text}', where the extractor reads pairs of numbers, a level or null.");
            }

            pairs.Add((grade, parts[1] is "null" ? null : int.Parse(parts[1], NumberStyles.None, CultureInfo.InvariantCulture)));
        }

        return pairs;
    }

    /// <summary>Counts the monsters' spells and starting spell levels the client lacks, kept as they are: 37 and 6 on 3.7.14.18.</summary>
    public static (int Spells, int StartingLevels) Lacking(IEnumerable<Monster> monsters, IReadOnlySet<int> spells, IReadOnlySet<int> levels)
    {
        var all = monsters.ToList();

        return (
            all.SelectMany(monster => monster.Spells).Count(spell => !spells.Contains(spell.SpellId)),
            all.SelectMany(monster => monster.Grades).Count(grade => grade.StartingSpellLevelId is { } level && !levels.Contains(level)));
    }

    /// <summary>Writes a monster's grades and spells.</summary>
    public static void Write(Utf8JsonWriter json, Monster monster)
    {
        json.WriteStartArray("grades");

        foreach (var grade in monster.Grades)
        {
            json.WriteStartObject();
            json.WriteNumber("lifePoints", grade.LifePoints);
            json.WriteNumber("actionPoints", grade.ActionPoints);
            json.WriteNumber("movementPoints", grade.MovementPoints);
            WriteNumbers(json, "resistances", grade.Resistances);
            WriteNumbers(json, "flatResistances", grade.FlatResistances);

            if (grade.StartingSpellLevelId is { } level)
            {
                json.WriteNumber("startingSpellLevelId", level);
            }
            else
            {
                json.WriteNull("startingSpellLevelId");
            }

            json.WriteEndObject();
        }

        json.WriteEndArray();
        json.WriteStartArray("spells");

        foreach (var spell in monster.Spells)
        {
            json.WriteStartObject();
            json.WriteNumber("spellId", spell.SpellId);
            json.WriteStartArray("grades");

            foreach (var (grade, level) in spell.Grades)
            {
                json.WriteStartArray();
                json.WriteNumberValue(grade);

                if (level is { } value)
                {
                    json.WriteNumberValue(value);
                }
                else
                {
                    json.WriteNullValue();
                }

                json.WriteEndArray();
            }

            json.WriteEndArray();
            json.WriteEndObject();
        }

        json.WriteEndArray();
    }

    private static void WriteNumbers(Utf8JsonWriter json, string name, IReadOnlyList<int> numbers)
    {
        json.WriteStartArray(name);

        foreach (var number in numbers)
        {
            json.WriteNumberValue(number);
        }

        json.WriteEndArray();
    }

    private static bool TryNumber(string text, out int number)
    {
        return int.TryParse(text, NumberStyles.None, CultureInfo.InvariantCulture, out number);
    }
}
