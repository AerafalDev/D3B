//! The jobs' recipes: what each job crafts and from what (format 7, the owner, 2026-11-30, for a crafting node to come).
//!
//! The client's `RecipeData` (measured on 3.7.14.18, `docs/data.md`): 4,743 recipes of 15 jobs. Held beside the items'
//! tables rather than in them, so that the other workstreams' tests that build `ItemTables` need no new field.

use std::collections::HashSet;
use std::path::Path;

use serde::Deserialize;

use super::super::DataError;
use super::super::manifest::Manifest;
use super::ItemTables;

/// What a job crafts and from what.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Recipe {
    /// The item it crafts, which no other recipe crafts.
    pub result_id: i32,
    pub job_id: i32,
    /// The skill it is crafted with.
    pub skill_id: i32,
    /// Its ingredients, 1 to 8, each item once in a quantity of at least 1: the extractor refuses a recipe otherwise,
    /// and the app reads what it wrote.
    pub ingredients: Vec<Ingredient>,
}

/// An ingredient of a recipe, and how many.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Ingredient {
    pub item_id: i32,
    pub quantity: i32,
}

/// Reads the recipes that `manifest` lists in `folder`, refusing them as [`check`] does.
pub fn load(folder: &Path, manifest: &Manifest, tables: &ItemTables) -> Result<Vec<Recipe>, DataError> {
    let recipes: Vec<Recipe> = manifest.read(folder, "recipes")?;
    check(&recipes, tables)?;
    Ok(recipes)
}

/// Refuses the recipes when a result is crafted twice, or a recipe names an item, a job or a skill `tables` lacks.
pub fn check(recipes: &[Recipe], tables: &ItemTables) -> Result<(), DataError> {
    super::unique("recipes", recipes.iter().map(|recipe| recipe.result_id))?;
    let items: HashSet<i32> = tables.items.iter().map(|item| item.id).collect();
    let jobs: HashSet<i32> = tables.jobs.iter().map(|job| job.id).collect();
    let skills: HashSet<i32> = tables.skills.iter().map(|skill| skill.id).collect();
    for recipe in recipes {
        let record = || format!("recipe of item {}", recipe.result_id);
        let named =
            std::iter::once(recipe.result_id).chain(recipe.ingredients.iter().map(|ingredient| ingredient.item_id));
        if let Some(item) = named.into_iter().find(|item| !items.contains(item)) {
            return Err(DataError::Reference {
                record: record(),
                field: "itemId",
                target: item,
            });
        }
        if !jobs.contains(&recipe.job_id) {
            return Err(DataError::Reference {
                record: record(),
                field: "jobId",
                target: recipe.job_id,
            });
        }
        if !skills.contains(&recipe.skill_id) {
            return Err(DataError::Reference {
                record: record(),
                field: "skillId",
                target: recipe.skill_id,
            });
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::super::tests::fixtures;
    use super::*;

    // The extractor's own tests write this file byte for byte (tools/extractor/tests/Recipes/).
    const RECIPES: &str = include_str!("../../../../tools/extractor/tests/fixtures/recipes/recipes.json");

    fn recipes() -> Vec<Recipe> {
        serde_json::from_str(RECIPES).unwrap_or_else(|error| panic!("{error}"))
    }

    #[test]
    fn reads_the_recipes_the_extractor_writes() {
        let recipes = recipes();
        assert!(check(&recipes, &fixtures()).is_ok());
        assert_eq!(
            (recipes[0].result_id, recipes[0].job_id, recipes[0].skill_id),
            (289, 2, 6)
        );
        assert_eq!(
            recipes[0].ingredients,
            [Ingredient {
                item_id: 303,
                quantity: 3
            }]
        );
    }

    #[test]
    fn refuses_an_item_a_job_or_a_skill_the_folder_lacks_or_a_result_crafted_twice() {
        type Change = fn(&mut Recipe);
        let tables = fixtures();
        let changes: [(&str, i32, Change); 4] = [
            ("itemId", 7, |recipe| recipe.result_id = 7),
            ("itemId", 8, |recipe| recipe.ingredients[0].item_id = 8),
            ("jobId", 9, |recipe| recipe.job_id = 9),
            ("skillId", 10, |recipe| recipe.skill_id = 10),
        ];
        for (expected, id, change) in changes {
            let mut lacking = recipes();
            change(&mut lacking[0]);
            assert!(matches!(
                check(&lacking, &tables),
                Err(DataError::Reference { field, target, .. }) if field == expected && target == id
            ));
        }
        let twice = [recipes(), recipes()].concat();
        assert!(matches!(
            check(&twice, &tables),
            Err(DataError::Duplicate {
                table: "recipes",
                id: 289
            })
        ));
    }
}
