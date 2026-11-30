using D3B.Extractor.Recipes;
using D3B.Extractor.Tests.Unity;
using D3B.Extractor.Unity;
using static D3B.Extractor.Tests.Unity.Trees;

namespace D3B.Extractor.Tests.Recipes;

public sealed class RecipeTablesTests
{
    // The fixture names the items, jobs and skills of their own fixtures, which the app checks.
    private static readonly Recipe _bread = new() { ResultId = 289, JobId = 2, SkillId = 6, Ingredients = [(303, 3)] };

    [Fact]
    public void RecipesAreWrittenAsTheAppReadsThem()
    {
        // The app's own tests read the same fixture (src-tauri/src/data/items/).
        Assert.Equal(Fixture("recipes.json"), RecipeTables.WriteRecipes([_bread]));
    }

    [Fact]
    public void ARecipeIsReadFieldByField()
    {
        var recipe = Assert.Single(RecipeTables.ReadRecipes([(44, RecipeRecord(44, [16512, 303], [3, 2]))]));

        Assert.Equal((44, 11, 20), (recipe.ResultId, recipe.JobId, recipe.SkillId));
        Assert.Equal([(16512, 3), (303, 2)], recipe.Ingredients);
    }

    [Theory]
    [InlineData(45, new[] { 303 }, new[] { 1 })]
    [InlineData(44, new[] { 303, 289 }, new[] { 1 })]
    [InlineData(44, new[] { 303, 303 }, new[] { 1, 1 })]
    [InlineData(44, new[] { 303 }, new[] { 0 })]
    public void ARecipeKeyedOtherwiseOrOfOtherIngredientsIsRefused(long key, int[] ingredients, int[] quantities)
    {
        Assert.Throws<InvalidDataException>(() => RecipeTables.ReadRecipes([(key, RecipeRecord(44, ingredients, quantities))]));
    }

    [Fact]
    public void ARecipeNamingAnItemAJobOrASkillTheFolderLacksIsRefused()
    {
        RecipeTables.Checked([_bread], [289, 303], [2], [6]);

        Assert.Equal("The recipe of item 289 names item 303, which items.json lacks.", Assert.Throws<InvalidDataException>(() => RecipeTables.Checked([_bread], [289], [2], [6])).Message);
        Assert.Throws<InvalidDataException>(() => RecipeTables.Checked([_bread], [289, 303], [], [6]));
        Assert.Throws<InvalidDataException>(() => RecipeTables.Checked([_bread], [289, 303], [2], []));
        Assert.Throws<InvalidDataException>(() => RecipeTables.Checked([_bread, _bread], [289, 303], [2], [6]));
    }

    [Fact]
    public void TheInstalledClientsRecipesAreAsMeasured()
    {
        var client = Installed.Client("3.7.14.18");
        var recipes = RecipeTables.ReadRecipes(DataTable.Read(client, "recipes"));

        // 3.7.14.18, measured for format 7 (docs/data.md): 4,743 recipes of 15 jobs, 24,591 ingredients, up to 8.
        Assert.Equal((4743, 15, 24591, 8), (recipes.Count, recipes.Select(recipe => recipe.JobId).Distinct().Count(), recipes.Sum(recipe => recipe.Ingredients.Count), recipes.Max(recipe => recipe.Ingredients.Count)));
    }

    // A recipe's record as the client lays it out (3.7.14.18), the result's name, type and level left out.
    private static Fields RecipeRecord(int result, int[] ingredients, int[] quantities)
    {
        var tree = TypeTree.Build("RecipeData",
        [
            Node(0, "RecipeData", "Base"),
            Node(1, "int", "resultId", 4),
            .. Vector(1, "ingredientIds", "int", 4),
            .. Vector(1, "quantities", "int", 4),
            Node(1, "int", "jobId", 4),
            Node(1, "int", "skillId", 4),
        ]);
        var bytes = new ObjectBytes();

        bytes.Int32(result);

        foreach (var values in (ReadOnlySpan<int[]>)[ingredients, quantities])
        {
            bytes.Int32(values.Length);

            foreach (var value in values)
            {
                bytes.Int32(value);
            }
        }

        bytes.Int32(11);
        bytes.Int32(20);

        var data = bytes.ToArray();
        var reader = new ObjectReader(data, tree);
        var fields = Fields.Read(ref reader, 0, tree.Name);

        reader.ExpectEnd();

        return fields;
    }

    private static byte[] Fixture(string name)
    {
        return File.ReadAllBytes(Path.Combine(AppContext.BaseDirectory, "fixtures", "recipes", name));
    }
}
