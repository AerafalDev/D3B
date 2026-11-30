//! The game data as the World draws it (`docs/bot.md`, "In the app"): the worlds the client shows with their hints,
//! and the named areas' named sub-areas that hold at least one map, each with the maps it covers on those worlds, the
//! resources it holds and how many monsters live there; and the files of the tiles and pictures in the data's folder.

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use super::world_maps::{Hint, WorldMap, Zoom};
use super::{Area, SubArea, World};
use crate::data::items::Job;
use crate::data::{Item, ItemTables, MapFlag, Text};

/// The coordinates of a sub-area's maps on one world, and those where one of them has the priority on the world map,
/// which a click there chooses over a sub-area without it (the Hakam tree's trunk over Village des Zoths; 3.7.13.17,
/// inferred from the data and checked on the World tab).
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct Covered {
    pub at: BTreeSet<[i16; 2]>,
    pub priority: BTreeSet<[i16; 2]>,
}

/// A named sub-area that holds at least one map.
#[derive(Debug)]
pub struct ListedSubArea<'a> {
    pub sub_area: &'a SubArea,
    pub name: &'a Text,
    /// The maps it covers on each world shown, by world; none when no world shows it (211 on 3.7.13.17: dungeons,
    /// houses, hidden worlds' and those the client parks at 0, 0), and never more than one world there.
    pub maps: BTreeMap<i32, Covered>,
    /// The resources it holds, in order of profession, then level, then id.
    pub resources: Vec<i32>,
    /// How many kinds of monsters live there.
    pub monsters: u32,
}

/// A named area and its sub-areas listed, never none.
#[derive(Debug)]
pub struct ListedArea<'a> {
    pub area: &'a Area,
    pub name: &'a Text,
    pub sub_areas: Vec<ListedSubArea<'a>>,
}

/// The worlds the client shows, and the areas listed with the professions and resources their sub-areas hold.
#[derive(Debug)]
pub struct Atlas<'a> {
    pub worlds: Vec<&'a WorldMap>,
    pub areas: Vec<ListedArea<'a>>,
    /// In order of id.
    pub jobs: Vec<&'a Job>,
    /// In order of profession, then level, then id, each with its profession's id.
    pub resources: Vec<(i32, &'a Item)>,
}

/// The atlas of the game data's `world`, `worlds` and `items`.
pub fn atlas<'a>(world: &'a World, worlds: &'a [WorldMap], items: &'a ItemTables) -> Atlas<'a> {
    let shown: Vec<&WorldMap> = worlds.iter().filter(|one| one.visible).collect();
    let shown_ids: BTreeSet<i32> = shown.iter().map(|one| one.id).collect();
    // Each sub-area's maps, by world then by coordinates: a map's floors share them; and those with the priority.
    let mut maps: BTreeMap<i32, BTreeMap<i32, Covered>> = BTreeMap::new();
    let mut held = BTreeSet::new();
    for position in &world.positions {
        held.insert(position.sub_area_id);
        let priority = position.flags.contains(&MapFlag::HasPriorityOnWorldmap);
        // The client parks at 0, 0 the maps it draws nowhere (1,820 on the Twelve: dungeons, houses, guild halls); only
        // those with the priority are truly there (Village d'Amakna's). 3.7.13.17, inferred from the data and checked on
        // the World tab, not read from the client's code.
        let parked = (position.x, position.y) == (0, 0) && !priority;
        if shown_ids.contains(&position.world_map) && !parked {
            let covered = maps
                .entry(position.sub_area_id)
                .or_default()
                .entry(position.world_map)
                .or_default();
            covered.at.insert([position.x, position.y]);
            if priority {
                covered.priority.insert([position.x, position.y]);
            }
        }
    }
    // The professions and resources the sub-areas listed hold, gathered as they are listed.
    let mut jobs = BTreeMap::new();
    let mut resources = BTreeMap::new();
    let areas = world
        .areas
        .iter()
        .filter_map(|area| {
            // Named first, so that what a sub-area left out holds never enters the tables.
            let name = area.name.as_ref()?;
            let sub_areas: Vec<ListedSubArea> = world
                .sub_areas
                .iter()
                .filter(|sub_area| sub_area.area_id == area.id && held.contains(&sub_area.id))
                .filter_map(|sub_area| {
                    let name = sub_area.name.as_ref()?;
                    let held = items.resources(&sub_area.harvestables);
                    for resource in &held {
                        jobs.entry(resource.job.id).or_insert(resource.job);
                        resources
                            .entry((resource.job.id, resource.item.level, resource.item.id))
                            .or_insert(resource.item);
                    }
                    Some(ListedSubArea {
                        sub_area,
                        name,
                        maps: maps.remove(&sub_area.id).unwrap_or_default(),
                        resources: held.iter().map(|resource| resource.item.id).collect(),
                        monsters: u32::try_from(sub_area.monsters.iter().collect::<BTreeSet<_>>().len())
                            .unwrap_or(u32::MAX),
                    })
                })
                .collect();
            (!sub_areas.is_empty()).then_some(ListedArea { area, name, sub_areas })
        })
        .collect();
    Atlas {
        worlds: shown,
        areas,
        jobs: jobs.into_values().collect(),
        resources: resources.into_iter().map(|((job, _, _), item)| (job, item)).collect(),
    }
}

/// The file of the data folder's `file`, a path relative to it, as the platform writes it.
pub fn in_folder(folder: &Path, file: &str) -> String {
    file.split('/')
        .fold(folder.to_path_buf(), |path, part| path.join(part))
        .to_string_lossy()
        .into_owned()
}

/// The hints the client draws on `world`, by kind then id.
pub fn hints_on<'a>(hints: &'a [Hint], world: &WorldMap) -> Vec<&'a Hint> {
    let mut drawn: Vec<&Hint> = hints.iter().filter(|hint| hint.world_map_id == world.id).collect();
    drawn.sort_by_key(|hint| (hint.kind(), hint.id));
    drawn
}

/// The file of `hint`'s picture in `folder`, none for the one the client lacks (475, "Portail vers la Source", on
/// 3.7.13.17).
pub fn hint_picture(folder: &Path, hint: &Hint) -> Option<String> {
    let picture = folder.join("icons").join("hints").join(format!("{}.png", hint.gfx));
    picture.is_file().then(|| picture.to_string_lossy().into_owned())
}

/// The files of `world`'s tiles at `zoom` in `folder`, row by row from the top left.
pub fn tile_files(folder: &Path, world: &WorldMap, zoom: &Zoom) -> Vec<String> {
    let level = folder
        .join("tiles")
        .join(world.id.to_string())
        .join(zoom.percent.to_string());
    (1..=zoom.columns * zoom.rows)
        .map(|n| level.join(format!("{n}.jpg")).to_string_lossy().into_owned())
        .collect()
}
