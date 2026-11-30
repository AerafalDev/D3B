namespace D3B.Extractor.Recipes;

/// <summary>What a job crafts and from what, as <c>RecipeData</c> holds it.</summary>
internal sealed class Recipe
{
    /// <summary>Gets the item it crafts, its key in the client's table.</summary>
    public required int ResultId { get; init; }

    public required int JobId { get; init; }

    /// <summary>Gets the skill it is crafted with, an id of <c>skills.json</c>.</summary>
    public required int SkillId { get; init; }

    /// <summary>Gets its ingredients and how many of each, 1 to 8, each item once.</summary>
    public required IReadOnlyList<(int ItemId, int Quantity)> Ingredients { get; init; }
}
