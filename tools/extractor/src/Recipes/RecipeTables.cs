using D3B.Extractor.Items;
using D3B.Extractor.Unity;

namespace D3B.Extractor.Recipes;

/// <summary>The jobs' recipes of the data folder: <c>recipes.json</c>.</summary>
/// <remarks>
/// Format 7 (the owner, 2026-11-30): what each job crafts and from what, for a crafting node to come. The result's
/// name, type and level, which its item holds, are left out.
/// </remarks>
internal static class RecipeTables
{
    /// <summary>Reads the recipes from the client and writes them into the folder.</summary>
    /// <exception cref="InvalidDataException">A recipe is not what the extractor measured, or names an item, a job or a skill the folder lacks.</exception>
    public static void Extract(ClientInstall client, IReadOnlyCollection<int> items, IReadOnlyCollection<int> jobs, IReadOnlyCollection<int> skills, DataFolder folder, TextWriter output)
    {
        var recipes = ReadRecipes(DataTable.Read(client, "recipes"));

        Checked(recipes, items, jobs, skills);
        folder.Write("recipes.json", WriteRecipes(recipes));

        output.WriteLine($"Recipes: {recipes.Count:N0} recipes of {recipes.Select(recipe => recipe.JobId).Distinct().Count():N0} jobs, {recipes.Sum(recipe => recipe.Ingredients.Count):N0} ingredients");
    }

    /// <exception cref="InvalidDataException">A recipe's key is not its result, its ingredients and quantities differ in count, an ingredient is listed twice or a quantity is not positive.</exception>
    public static IReadOnlyList<Recipe> ReadRecipes(IEnumerable<(long Key, Fields Record)> rows)
    {
        return
        [
            .. rows
                .Select(row =>
                {
                    var result = row.Record.Int32("resultId");
                    var ingredients = row.Record.Int32Array("ingredientIds");
                    var quantities = row.Record.Int32Array("quantities");

                    if (row.Key != result)
                    {
                        throw new InvalidDataException($"The recipes key the recipe of item {result} as {row.Key}.");
                    }

                    if (ingredients.Length != quantities.Length || ingredients.Distinct().Count() != ingredients.Length || quantities.Any(quantity => quantity < 1))
                    {
                        throw new InvalidDataException($"The recipe of item {result} lists ingredients {string.Join(",", ingredients)} in quantities {string.Join(",", quantities)}: not each item once, in a positive quantity.");
                    }

                    return new Recipe
                    {
                        ResultId = result,
                        JobId = row.Record.Int32("jobId"),
                        SkillId = row.Record.Int32("skillId"),
                        Ingredients = [.. ingredients.Zip(quantities)],
                    };
                })
                .OrderBy(recipe => recipe.ResultId),
        ];
    }

    /// <exception cref="InvalidDataException">A result is held twice, or a recipe names an item, a job or a skill the folder lacks.</exception>
    public static void Checked(IReadOnlyList<Recipe> recipes, IReadOnlyCollection<int> items, IReadOnlyCollection<int> jobs, IReadOnlyCollection<int> skills)
    {
        ItemTables.Unique("recipes", recipes, recipe => recipe.ResultId);

        var (itemIds, jobIds, skillIds) = (items.ToHashSet(), jobs.ToHashSet(), skills.ToHashSet());

        foreach (var recipe in recipes)
        {
            var lacking = recipe.Ingredients.Select(ingredient => ingredient.ItemId).Prepend(recipe.ResultId).Where(item => !itemIds.Contains(item)).ToList();

            if (lacking.Count > 0)
            {
                throw new InvalidDataException($"The recipe of item {recipe.ResultId} names item {lacking[0]}, which items.json lacks.");
            }

            if (!jobIds.Contains(recipe.JobId) || !skillIds.Contains(recipe.SkillId))
            {
                throw new InvalidDataException($"The recipe of item {recipe.ResultId} names job {recipe.JobId} and skill {recipe.SkillId}, one of which the folder lacks.");
            }
        }
    }

    public static byte[] WriteRecipes(IEnumerable<Recipe> recipes)
    {
        return JsonTable.Write(recipes, (json, recipe) =>
        {
            json.WriteNumber("resultId", recipe.ResultId);
            json.WriteNumber("jobId", recipe.JobId);
            json.WriteNumber("skillId", recipe.SkillId);
            json.WriteStartArray("ingredients");

            foreach (var (item, quantity) in recipe.Ingredients)
            {
                json.WriteStartObject();
                json.WriteNumber("itemId", item);
                json.WriteNumber("quantity", quantity);
                json.WriteEndObject();
            }

            json.WriteEndArray();
        });
    }
}
