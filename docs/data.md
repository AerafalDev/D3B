# Game data

The app ships the game data of one client build, as JSON, inside the installer: for now the world (maps, world graph,
positions, sub-areas, areas, zaaps, the world map and its tiles), the breeds with their heads, and the items, their
types, the jobs and their skills, with the items' and jobs' icons, the monsters, their races and super races, the NPCs, their actions and their dialogs, and from format 7 what a fight reads (below). A .NET tool extracts it from the official client, it is published as a release asset and packed by the
release workflow. Nothing of it is ever committed (ADR [0008](adr/0008-world-data-first-in-five-languages-as-a-tar-gz.md), its archive's name
superseded by [0013](adr/0013-a-new-data-format-is-a-second-asset-named-by-its-format.md)).

```mermaid
flowchart LR
    client["Installed Dofus 3 client"] --> extractor["tools/extractor (.NET)"]
    extractor --> folder["artifacts/data/&lt;build&gt;/: manifest.json + tables + tiles + heads + icons"]
    folder -->|"owner's go, data skill"| asset["Release asset client-&lt;build&gt;-format&lt;n&gt;.tar.gz"]
    asset -->|"release.yml, .github/game-data.json"| bundle["data/ bundled as a Tauri resource"]
    bundle --> app["src-tauri/src/data reads it at start"]
```

## The folder

- `manifest.json`: `format` (equal to `data::FORMAT`, currently 7), `build` (such as `3.7.13.17`), `extractor` (its
  version) and `tables`, one entry per file, tiles included, in order of `path` (relative, forward slashes), with its
  `name` (the path without its extension, such as `maps/37`, unique) and its `sha256`. Unknown fields are refused.
- One JSON file per table, an array of records sorted by id, one record per line; names in camelCase.
- **Texts** are inline in each record, in the five languages of the client's `Content/I18n/*.bin` (3.7.12.12,
  `main:docs/client.md`): `{"fr", "en", "de", "es", "pt"}`. A text a record names but a language lacks fails the
  extraction, as in the C# version; its first measure is the texts' PR. The one exception is an NPC's questions and
  replies, whose text is `null` when a language lacks it (the owner, 2026-11-23).
- **Maps** are split in 100 files by the last two digits of their id: `maps/<id % 100>.json`. On 3.7.13.17
  the files run from 434 KB to 873 KB: the ids spread well enough.
- **Tiles** are JPEG files, `tiles/<world>/<zoom as a percentage>/<n>.jpg`, numbered from 1 row by row from the top
  left. The client holds them as BC7 textures (3.7.13.17, `main:docs/client.md`, "The world's maps"); the extractor
  decodes them and encodes them at JPEG quality 75, the owner's choice on the C# version.
- **Heads** are PNG files, `heads/<breed>-<sex>.png`, 64 pixels a side with their transparency, 0 the male and 1 the
  female, two for each breed of `breeds.json`: the client's `Head_<breed><sex>` of `Content/Picto/UI/class_assets_2x.bundle`,
  BC7, drawn whole (3.7.13.17, `artifacts/studies/breeds.md`). The app refuses a folder where a breed lacks one.
- **Icons** are PNG files of 32 pixels a side with their transparency, `icons/items/<iconId>.png` and
  `icons/jobs/<iconId>.png`, one for each icon an item of `items.json` or a job of `jobs.json` names (every item's,
  the owner's choice of 2026-11-14): the textures of `Content/Picto/Items/item_assets_1x.bundle` and
  `Content/Picto/UI/job_assets_1x.bundle`, named by the icon's number, drawn whole. The items' are 64 px, BC7, but
  for three, 82,523 and 121,179 at 60 px and 25,257 RGBA32 at 62 px; the jobs' are 32 px, BC7 (3.7.13.17,
  `artifacts/studies/items.md`). Each icon texel is the mean of the texels it covers weighted by their alpha, computed
  by the extractor rather than Skia so that every CPU gives the same bytes: a 64 px icon's 2x2 squares, a 32 px one's
  texels as they are. The extraction fails on a texture that is not one square level, an item's not BC7 or RGBA32 of
  32 to 64 px, a job's not BC7 of 32 px (a larger one would be scaled by more than half, which is not measured), not
  named by a number, or named twice, and on a job whose icon is missing; four items name an icon the client lacks: they keep their
  `iconId`, are counted, and have none in the app. The app refuses a folder where a job's icon is missing (`-1` is
  none, Base's).
- **Hints' pictures** are PNG files at the client's size with their transparency, `icons/hints/<gfx>.png` (the owner,
  2026-11-15): one for each picture a hint of `hints.json` names, the textures of `aa/<platform>/uidarkstone_assets_all.bundle`
  named by the number, DXT5 at 64 px (streamed, but 470 held in its object) and the class places' RGBA32 at 62 px held
  in their object, drawn whole and upright (3.7.13.17, `main:docs/client.md`, "Hints"). The extraction fails on such a
  texture of another shape or format, or named twice, on a picture missing but 475's, and on a hint without a name,
  outdoor by a value other than 0 or 1, of a category the client lacks, or on a map without a position; graphic 475
  has no texture: its one hint keeps its `gfx`, is counted, and has no picture in the app. `realMapId` is not read.
- **Flags** are the list of the names of the bits a record sets, in camelCase, as the client's enums name them, read
  from its code with Cpp2IL (ADR [0010](adr/0010-flags-by-the-names-of-the-clients-enums.md)).
- **Named values**, a value of an enum of the client's code that is no bit field, such as an effect's `ActionId`, are
  written by the member's name in camelCase, read the same way. Unlike a flag, a value the enum does not name keeps its
  id with a `null` name and is counted, and the app reads the name as a string, not a Rust enum: the 1,029 actions are
  the fight workstream's to class, and four effects of 3.7.14.18 have none (format 7, settled in its first PR).
- The shape of each table is written down here when its reader lands (`src-tauri/src/data/`, `deny_unknown_fields`).

| File | One record | From the client (3.7.13.17) |
| --- | --- | --- |
| `map-positions.json` | `id`, `x`, `y`, `subAreaId`, `worldMap` (-1 for none), `name`, `flags` (`MapInformationFlags`) | `MapInformationData`, 15,470 records, 8.4 MB |
| `sub-areas.json` | `id`, `name`, `areaId`, `level`, `zaapMapId` (or `null`), `basicAccountAllowed`, `customWorldMapId`, `harvestables`, `monsters` | `SubAreaData`, 569 records |
| `worlds.json` | `id`, `name`, `originX`, `originY`, `mapWidth`, `mapHeight`, `minScale`, `maxScale`, `startScale`, `width`, `height`, `visible`, `zooms` (`percent`, `width`, `height`, `columns`, `rows`) | `WorldMapsDataRoot`, 40 worlds, 161 zooms |
| `tiles/<world>/<percent>/<n>.jpg` | one tile, JPEG 75 | 1,250 BC7 textures, 79.7 MB |
| `maps/<id % 100>.json` | `id`, `top`, `bottom`, `left`, `right`; `flags` and `linkedZone`, 560 values each; `mapChange`, `floor`, `moveZone`, `arrow`, `speed` as `{cell: value}` where not zero; `elements` (`id`, `cellId` or -1, `gfxId`) | `ClientMapData` and `MapMetadata`, 17,623 maps, 46,490 elements, 63 MB |
| `world-graph-vertices.json` | `uid`, `mapId`, `zone` | `PathFindingData`, 11,331 vertices (11,373 on 3.7.14.18) |
| `world-graph-edges.json` | `from`, `to` (uids), `transitions` (`type`: `scroll`, `scrollAction`, `mapAction` or `interactive`; `direction`, `cellId`, `skillId`, `mapId`, `elementId`, `criterion`) | 30,917 edges, 31,337 transitions (31,001 and 31,422 on 3.7.14.18) |
| `areas.json` | `id`, `name` (a text, or `null`), `superAreaId`, `worldmapId`, `hasWorldMap` | `AreaData`, 70 records |
| `zaaps.json` | `id`, `mapId`, `subAreaId`, `activated` | `WaypointData`, 63 records |
| `breeds.json` | `id`, `name` (the text its `shortNameId` names, a string holding the text's number: its only name) | `BreedData`, 19 records, 1 to 18 and 20 |
| `heads/<breed>-<sex>.png` | one head, PNG | 38 BC7 textures, 239 KB as PNG |
| `items.json` | `id`, `name`, `typeId`, `level`, `iconId`, from format 7 `criterion` (the client's text, or `null`), `effects` (`effectId`, `baseEffectId`, `diceNum`, `diceSide`, `value`) and `weapon` (`apCost`, `minRange`, `range`, `castInLine`, `castInDiagonal`, `castTestLos`, `criticalHitProbability`, `criticalHitBonus`, `maxCastPerTurn`, or `null`) | `ItemData` and `WeaponData`, 21,622 records, 21,621 written |
| `item-types.json` | `id`, `name`, `categoryId`, from format 7 `superTypeId` and `rawZone` (the client's text, or `null`) | `ItemTypeData`, 236 records |
| `jobs.json` | `id`, `name`, `iconId` (-1 for none) | `JobData`, 23 records |
| `skills.json` | `id`, `name`, `parentJobId`, `gatheredItemId` (its `gatheredRessourceItem`, `null` for -1 and 0), `levelMin`, `range`, `clientDisplay` | `SkillData`, 373 records, 372 written |
| `icons/items/<iconId>.png` | one item's icon, PNG, 32 px | 12,295 textures, 11,768 written, 19.7 MB as PNG; 4 items name an icon the client lacks |
| `icons/jobs/<iconId>.png` | one job's icon, PNG, 32 px | 21 BC7 textures, 54 KB as PNG; jobs 75 and 78 share icon 42 |
| `hints.json` | `id`, `categoryId`, `gfx`, `name`, `mapId`, `x`, `y`, `outdoor`, `subAreaId`, `worldMapId` (the world the client draws it on), `level` | `HintsData`, 835 records in 6 categories |
| `hint-categories.json` | `id`, `name` | `HintCategoryData`, 12 records |
| `icons/hints/<gfx>.png` | one hint's picture, PNG, 64 or 62 px | 91 of the 92 pictures the hints name, 395 KB as PNG |
| `monsters.json` | `id`, `name`, `raceId`, `flags` (`MonsterFlags`), `levels` (each grade's, grade 1 first), `drops` (`itemId`, `chances`: five percentages for grades 1 to 5, `criterion`: the client's text, or `null`), from format 7 `grades` (each grade's `lifePoints`, `actionPoints`, `movementPoints`, `resistances` and `flatResistances`: neutral, earth, fire, water and air, `startingSpellLevelId` or `null`) and `spells` (`spellId`, `grades`: the client's pairs of the spell's grade and a level or `null`) | `MonsterData`, 5,135 records, 5,129 written, 26,821 grades, 13,567 drops, 7.9 MB on 3.7.14.18 in format 7 (2.9 MB in format 5) |
| `monster-races.json` | `id`, `name`, `superRaceId` | `MonsterRaceData`, 266 records, 265 written |
| `monster-super-races.json` | `id`, `name` | `MonsterSuperRaceData`, 35 records |
| `npcs.json` | `id`, `name`, `actions` (ids of `npc-actions.json`), `questions` and `replies` (`id`, `text`: a text or `null`), each in the client's order | `NpcData`, 6,487 records (3.7.14.18), 47,942 questions, 64,634 replies, 67 MB |
| `npc-actions.json` | `id`, `realId`, `name` | `NpcActionData`, 16 records |
| `dungeons.json` | `id`, `name`, `minLevel`, `optimalPlayerLevel`, `difficulty`, `entranceMapId`, `exitMapId`, `roomMapIds`, `onKeyring`, `requiredItems` (`itemId`, `quantity`), `bossIds` | `DungeonData`, 187 records |
| `challenges.json` | `id`, `name`, `description`, `categoryId`, `incompatibleIds`, `completionCriterion`, `activationCriterion` (or `null`), `targetMonsterId` (or `null`) | `ChallengeData`, 842 records |
| `recipes.json` | `resultId`, `jobId`, `skillId`, `ingredients` (`itemId`, `quantity`) | `RecipeData`, 4,743 records |
| `effects.json` | `id`, `action` (its `ActionId`'s name, or `null`), `description` (a text, or `null`), `characteristicId`, `operator` (`+`, `-`, `/` or `null`), `categoryId`, `elementId` (-1 for none), `bonusType` (1, -1 or 0), `boost`, `active`, `useInFight`, `inPercent`, `priority`, `powerRate`, `oppositeId` (or `null`) | `EffectData`, 884 records (3.7.14.18) |
| `characteristics.json` | `id`, `keyword`, `name` (a text, or `null`), `categoryId` | `CharacteristicData`, 123 records |
| `states.json` | `id`, `name`, `description` (a text, or `null`), `flags` (the client's field names, below), `effects` (`id`, `name`), `icon` (the client's name, or `null`), `spellLevelId` (or `null`) | `SpellStateData`, 6,378 records |
| `icons/states/<name>.png` | one state's icon, PNG, 32 px | 391 textures, BC7 and RGBA32 |
| `spells.json` | `id`, `name` (a text, or `null`), `description` (a breed's spell's text, or `null`), `flags` (`SpellFlags`), `iconId`, `levels` (grade 1 first: `id`, `apCost`, `minRange`, `range`, `criticalHitProbability`, `maxStack`, `maxCastPerTurn`, `maxCastPerTarget`, `maxGlobalCastPerTurn`, `maxGlobalCastPerTarget`, `minCastInterval`, `initialCooldown`, `globalCooldown`, `minPlayerLevel`, `statesCriterion` (the client's text, or `null`), `ignorePrisonGlyph`, `flags` (`SpellLevelFlags`), `effects` and `criticalEffects` (below)) | `SpellData` and `SpellLevelData`, 17,006 spells, 34,249 levels and 126,308 effects written |
| `spell-variants.json` | `id`, `breedId` (19 for every character's), `spellIds` (a pair) | `SpellVariantData`, 431 records |
| `spell-bombs.json` | `id` (the bomb's monster), `chainReactionSpellId`, `explodSpellId`, `wallId`, `instantSpellId`, `comboCoeff` | `SpellBombData`, 10 records |
| `spell-bomb-walls.json` | `id`, `spellId`, `color`, `linear`, `minHop`, `maxHop` | `SpellBombWallData`, 8 records |
| `icons/spells/<iconId>.png` | a breed's spell's icon, PNG, 32 px | 862 of the 3,128 BC7 textures of 48 px |

**3.7.14.18** (built 2026-11-16, extracted on 2026-11-17 by `next` 220473d): every table holds the same bytes as
3.7.13.17's but the world graph's two (verified, the manifests' SHA-256 compared). The graph gains 42 vertices and 85
transitions (55 scrolls, 27 interactive, 3 scroll actions) and loses none, compared by map, zone and transition since
the vertices' `uid`s are numbered again: the maps of area 104, La Source (35 vertices in sub-area 1137, Lac originel, 7
in 1163, Souvenirs de Tiama), which 3.7.13.17 held with their positions but off the graph; zaap 81, on Lac originel,
now stands on it. A `uid` is no identity from one build to the next.

A cell's `flags` pack its booleans, bit 0 first: `mov` (walkable), `los` (line of sight), `nonWalkableDuringFight`,
`nonWalkableDuringRP`, `farmCell`, `visible`, `havenbagCell`, `roleplayMonstersMovementBlocked`, `red`, `blue`: fields
of the cell, not an enum of the client, so the order is ours (`data::maps::cell`). The extraction fails when the graph contradicts the maps: a vertex's zone that no walkable cell
has, a transition through an element its map lacks, a position or a zaap on a map the client does not hold. A map's
interactive elements are in its record; the app reads a map's file when it needs the map, not at start.

An NPC keeps its name, its actions and its dialog's lines, with their texts (the owner, 2026-11-23), so that the bot
finds every bank's banker and the reply that opens it on every build (ADR [0021](adr/0021-the-game-layer-reads-everything-early-and-acts-through-typed-acts.md)).
Measured on 3.7.14.18: a line is a pair, the id the server names it by and its text's id; one id reads one text
whatever the NPC (questions and replies numbered apart), and the extraction fails on a pair of other than two numbers
or an id read as two texts. 112 questions and 190 replies name a text a language lacks: they keep their id, with a
`null` text, and are counted. The client says nothing of what a reply does but its text, and places no NPC on a map:
the server does, with the map's information. So the app derives the bankers (`data::npcs`): an NPC offering action 3,
Parler, with a reply whose French text starts with `Consulter son coffre personnel`, 8 NPCs with 2 or 3 such replies;
on a bank's inside, the bank reply is the one among those the banker's question offers (verified on the three bankers
of the captures of 3.7.13.17, `npc-dialog.md` and `bank.md` of step 4's studies). Its look, its animations and its
`dialogData` (a question's bubble and mood) are left out, and `NpcMessageData`'s skins and parameters. Of the 16
actions, 17, Examiner, has `realId` 3 as 3 does; 5,935 NPCs offer 3. The extraction fails on an NPC without a name or
offering an action the client lacks, and on an id held twice; the app refuses a folder where either breaks.

A monster keeps what D3B's default blueprints compute their ranges from, and Chasseur its meats (the owner,
2026-11-17): its grades' levels, its drops and its flags; and from format 7 what a fight weighs (the owner,
2026-11-30, below). Its looks, its grades' other characteristics and its own `subareas` are left out, the sub-areas'
`monsters` saying where it lives (all 1,681 they list are in `monsters.json`).
Measured on 3.7.13.17: 1 to 20 grades, 5 on 4,037 monsters, numbered from 1 in order, levels 1 to 2,400, falling from
one grade to the next on 46 monsters (Wabbit Gm, 182: 80 five times, then 75, 130, 200), all written as they are. A drop
gives chances for grades 1 to 5 only, `percentDropForGrade1` to `5`, even for the 611 dropping monsters of more grades;
what a sixth grade draws is not measured. 2,348 monsters drop 3,513 items; 93 drop one item twice under two criteria;
8,645 drops carry a criterion, the bot's to read in Rust, 1,374 of them a hunter's meat, `Pj>41,<level>` (job 41
above a level), 45 items. The drops' `count`, their per-grade coefficients (2,792) and the global drops (14,249, two
event items on every monster) are left out. `MonsterFlags` names 19 bits, `isBoss` on 204 monsters, `isMiniBoss` 306,
`isQuestMonster` 2,839, `hideInBestiary` 48. The extraction fails on a monster without a grade, grades out of order or
of another monster, a drop of another monster, a chance outside 0 to 100 or for a sixth grade, a criterion its
`hasCriterions` contradicts, a monster of a race the client lacks, a drop of an item `items.json` lacks, or a sub-area
naming a monster `monsters.json` lacks; the app refuses a folder where any of these references breaks.

## Format 7: what a fight reads

The fight workstream's AI is configurable (the spells used or forbidden, an aggressive, balanced or defensive style,
summoning or not): it classes each spell by what its effects do, in Rust, from format 7 (the owner, 2026-11-30). Its
content, decided then: the spells and their levels with their effects and zones, the effects and characteristics, the
states, the breeds' spells (their variants, the spells every character has, the Rogue's bombs and walls), the
monsters' spells and their grades' life, AP, MP and resistances, the weapons' casts and the items' effects (the
keyring's keys, the capture nets, the soul stones), the dungeons and their keys, the challenges, and the jobs'
recipes; the icons of the spells and the states; the names of every spell and the descriptions of the breeds' spells
only. Format 7 was built as a stack of nine PRs, each adding its tables, and is published once whole, on the owner's
go: no asset of an incomplete format 7 exists. On 3.7.14.18 its archive is 136 MB, from 128.7 MB in format 6;
published on 2026-12-01 (below).

**Effects** (measured on 3.7.14.18). A spell's level names its effects by their id, the client's `ActionId`, an enum
of 1,029 named actions whose names `action` writes in camelCase, as flags are (ADR 0010): water damage is
`characterLifePointsLostFromWater` (96), a summon `summonCreature` (181), a state set `fightSetState` (950). It names
880 of the 884 effects; 2048 and 4074 to 4076 keep their id with a `null` action, counted. 27 effects have no
description; the others' is the client's template, such as `#1{~1~2 à }#2 (dommages Eau)`. `characteristicId` is
written as the client does: 0 is the hit points, and also what the effects that change no characteristic name
(671 effects name 0, 501 have no operator). Six effects
name a characteristic the client lacks (146, 149 and 333 name 38; 4041 and 4042 name 197; 4055 names 200): counted,
kept as they are, and not checked by the app. 146 effects name an opposite, every one held. Categories 0 to 9, an
element on 118, `bonusType` 1 on 78 and -1 on 54, `boost` on 251, `active` on 172, `useInFight` on 31. Their icons,
their dice's display and how tooltips and sets show them are left out. The extraction fails on an operator other
than `+`, `-` and `/`, an id held twice or a missing opposite; the app refuses a folder where an id is held twice or
an opposite is missing.

**States** (measured on 3.7.14.18). 6,378, every one named; 4,317 without a description. `flags` lists the booleans
of `SpellStateData` a state sets, by the client's field names in an order of ours, as a cell's are: `preventsSpellCast`
5, `preventsFight` 13, `isSilent` 3,031, `cantBeMoved` 22, `cantBePushed` 25, `cantDealDamage` 5, `invulnerable` 26,
`invulnerableMelee` and `invulnerableRange` 14 each, `cantSwitchPosition` 18, `incurable` 9, `cantTackle` 19,
`cantBeTackled` 17, `displayTurnRemaining` 165, `isMainState` 5. `effects` are the kinds the client's tooltip lists, an
id and its name, 3,302 on 3,142 states (16, 3,032 times). 206 states name a spell level. Their icon's visibility mask
is left out. **Their icons**: `Content/Picto/Spells/spellstate_assets_all.bundle` holds 391 textures named by a word,
one level each: BC7 at 64 px, the Ecaflip's 16 cards BC7 at 48 by 64 px, the Jugement's two RGBA32 at 66 px. Each is
written under its name at the items' 32 px, its proportions kept and centred, the rest transparent. 1,112 states name
an icon; 7 by another case than its texture's (`StateEte`, `StateAutomne`, `StateOne`), which the app finds ignoring
case (inferred, not measured, of the client); 124 name one the bundle lacks, such as `10068`, `0`, `-1` or
`stateBombe2`: they keep the name, are counted, and have no icon in the app. The extraction fails on a state or a kind
of effect without a name, an id held twice, or a texture of another of these three shapes and formats, of a name other than ASCII
letters and digits, or of a name another has ignoring case; the app refuses a folder where a state's id is held twice
or a flag is one it does not know.

**Spells** (measured on 3.7.14.18; `main:docs/client.md`, "Fights' tables", for 3.7.12.12). 17,006 spells, a breed's
or a monster's, every one with its levels, written inside it: 34,318 levels, every spell's its own, grades 1 to their
count in order, 1 to 35 a spell; the 69 levels no spell lists are left out and counted. Spell 32,763 names text 0 and
has a `null` name; every other is named. `SpellFlags` and `SpellLevelFlags` name every bit set (ADR 0010). A level's
`statesCriterion` is the client's text, such as `HS=7105|HS=7106` (`HS=` and `HS!` a state, `&` and `|`), on 2,409
levels kept; the fight workstream reads it. A level's `spellBreed`, of no meaning measured, its preview zones, a spell's
type, order, scripts, preview zone and administrator's name, and the description of a spell no variant names,
are left out. 206 states name a level, 2 of them one the client lacks:
counted, kept, and not checked by the app. The extraction fails on a spell without a level, a level listed twice, of
another spell or grade, or missing, a bit its enum does not name, or a spell's id held twice; the app refuses a folder
where a spell's or a level's id is held twice, or a flag is one it does not know.

**A level's effects** (measured on 3.7.14.18): `effects` and, on a critical hit, `criticalEffects`, each in the
client's order: `uid` (the client's `effectUid`, unique), `effectId` (an id of `effects.json`), `diceNum`, `diceSide`,
`value`, `duration` (-1 the whole fight), `delay`, `random` (a draw's weight, 0 for none, not always whole), `group`,
`dispellable` (1, 2 or 3), `targetMask` and `triggers` (the client's texts, such as `a,A` and `I`), `elementId`,
`triggerDuration`, `flags` (`EffectInstanceFlags`) and `zone`: `shape` (its `SpellZoneShape`'s name, a named value),
`size` and `minSize` (`param1` and `param2`), `cells` (a custom or a whole map's zone's cells by id, on 12,712
effects, up to 161), `damageDecreaseStepPercent`, `maxDamageDecreaseApplyCount`, `stopAtTarget`, `forcedDirection`
(-1 for none), `includeCarried`, `onlyInSightLine`. 126,308 effects on the levels kept, 25,287 of them critical; 26 of
the 29 shapes. Every effect names an effect of `effects.json`, and its base effect, target and modifier are 0,
`displayZero` false and its spell its level's on all: the extraction fails on one that is not, on a shape the enum
does not name, or on a uid held twice. What the dice of a summon, a spell cast or a state name, the masks and the
triggers are the fight workstream's to read (`main:docs/client.md`, "Effects of a level" and "Zones"); an effect's
`order` (its list's) and the levels' preview zones are left out. The app refuses a folder where an effect's uid is held
twice, it names an effect the folder lacks, or a flag or a shape is one it does not know.

**The breeds' spells** (measured on 3.7.14.18). 431 variants, each a pair of spells of which a character uses one, the
first its breed's own of `BreedData.breedSpellsId`: 22 for each of the 19 breeds, and 13 of breed 19, which
`breeds.json` lacks, the spells every character has (*Maîtrise des Invocations*, *Liberté des Invocations*). 862
spells, none in two variants, each held, named, described and with its icon: their description is kept, the other
spells' left out (the owner, 2026-11-30). **Their icons**: `Content/Picto/Spells/spell_assets_1x.bundle` holds 3,128
textures `sort_<iconId>`, BC7 at 48 px, one level each, beside 13 of other names; the 862 the variants' spells name are
written at the items' 32 px (the 2x bundle's 96 px are left out, as D237 did). **The Roublard's bombs**: 10, keyed by
their monster, each with the spells it casts and the wall it draws with a bomb of its kind; 8 walls, each a spell, a
colour and its hops. Bombs 3103, 6737 and 8337 name spells, and 3103 and 8337 walls, the client lacks, and wall 12 a
spell it lacks: 12 references, counted and kept as they are, which the app does not check. The extraction fails on a
variant not a pair, a spell in two variants or lacking, a breed's spell without a description, an icon lacking or not
one level of BC7 at 48 px, or an id held twice; the app refuses a folder where a variant's spell is lacking or in two
variants, its icon is missing, or an id is held twice.

**Monsters in a fight** (measured on 3.7.14.18). Each grade's life, AP, MP and resistances, percent and flat, as its
record holds them (life 0 to 1,000,000,000, AP -1 to 100, MP -100 to 999, resistances -100 to 1,000 percent and -100
to 10,000 flat): what a hunt and the AI weigh before engaging; the server gives a fighter its own once in a fight
(`main:docs/client.md`, "Lua formulas"). 10,188 grades cast a spell level as the fight starts, 6 of them one the
client lacks. 14,489 spells of monsters, 14,469 on the monsters written, 37 of them a spell the client lacks: counted,
kept, and not checked by the app. Each spell's `spellGrades` text is pairs of the spell's grade and a level, such as
`1,16;1,17`: one pair a grade, of its level, on 13,427 spells; 1,062 have more pairs than grades, some of a level written `null`, such as
`1,640;2,800;3,960;4,1120;5,1280;2,1280;3,null`, written as they are for the fight workstream to read. The grades'
other characteristics, their summon bonus and the monster's characteristic ratios are left out. The extraction fails
on spells and texts of two counts or a text of other pairs; the app refuses a grade without five resistances of each.

**Items in a fight** (measured on 3.7.14.18; `main:docs/client.md`, "Items", and D219 for 3.7.12.12). An item names its
effects by reference, records of the items' table's registry the extractor reads with it: 45,173 effects on 12,392
items, up to 106 on one, the keyring (item 10207, 106 effects 814 each naming a key's item in `diceNum`). Of the
client's `EffectInstanceDice`, an effect keeps its effect, its base effect (the tooltip's group, equal to it on 754),
its dice and its value; every other field holds the same on all (flags 15, no mask, trigger, duration, draw or delay,
an element and a spell of -1, a circle of 1 as zone): the extraction fails on one that does not. 95 effects name an
effect the client lacks (205, 971, 233, 721, 2907, 2991): counted, kept, and not checked by the app. An item's
`criterion`, set on 2,261, is the client's text, such as a net's need of a job's level. The 769 weapons, of the 13
types of super type 2, keep their blow's AP, ranges, line, diagonal and line of sight, critical chance and bonus and
casts a turn; the zone a blow hits is its type's `rawZone`, such as `P` or `T1,10,1`, which the soul stones' and the
nets' types also set, 15 in all, how the client reads it not measured (D219). The app reads an item's or a type's
format 7 fields as none where a record lacks them, so that the items other workstreams' tests write by hand still read.

**Dungeons** (measured on 3.7.14.18; `main:docs/client.md`, "Dungeons", and D520 for the same build). 187, each named,
with its least and advised levels, its difficulty (0 to 5, 0 on the 60 expeditions), its rooms, its entrance and exit
maps (the only place the data says where a dungeon's door is), whether the keyring opens it (107) and the items it
asks for, 133 in all, one of each, 127 of them keys of type 84; 141 bosses, every one a monster held. 7 of the 1,137
maps the dungeons name have no position: counted, kept, not checked by the app. Which items are keys, and which keys
the keyring holds (item 10207's 106 effects 814, `items.json`), are the groups' workstream's to derive; a dungeon's
achievements and the group search's and lobby's flags are left out. The extraction fails on a dungeon without a name,
an id held twice, an item or a boss the folder lacks; the app refuses a folder where any of these breaks.

**Challenges** (measured on 3.7.14.18; `main:docs/client.md`, "Challenges", D466 and D497). 842, each named and
described by the client's template; categories 1 (a fight's own, 43), 3 and 17 (a dungeon's), 4, 9 (a boss's version of
one, 33), 11 and 12. A challenge keeps the client's criteria as text, its completion on every one and its activation on
817, the fight workstream's to read (their grammar in `main:docs/client.md`), the challenges it excludes and the
monster it names (713). 80 exclusions name a challenge the client lacks and 3 targets a monster the folder lacks:
counted, kept, not checked by the app. Their icon is left out. The extraction fails on a challenge without a name, a
description or a completion criterion, or an id held twice; the app refuses an id held twice.

**Recipes** (measured on 3.7.14.18). 4,743, keyed by the item each crafts: its job (15 jobs), its skill and its
ingredients, 1 to 8, each item once in a positive quantity, 24,591 in all; every item, job and skill they name is in
the folder. The result's name, type and level, which its item holds, are left out. The extraction fails on a recipe
keyed by another item, of ingredients and quantities of two counts, an ingredient twice or a quantity below 1, a result
crafted twice, or an item, job or skill the folder lacks; the app refuses a folder where any of these references breaks.

**Characteristics.** 123, ids -1 to 199, each with a keyword the client's code names it by, such as `actionPoints`,
unique; 17 and 109 name a text a language lacks and have a `null` name, counted. Their asset, order and scaling
formula are left out. The extraction fails on a characteristic without a keyword or a keyword held twice.

Three references the client breaks are left out and counted, the owner's choices of 2026-11-14 and 2026-11-17, rather
than failing the extraction: an item of a type the client lacks (item 34,569, type 264, on 3.7.13.17), a skill
gathering an item `items.json` lacks (skill 260, item 3,656), and a race of a super race the client lacks with its
monsters (race 347, super race 50, and its 6 monsters, which no sub-area lists); the extractor prints how many it left
out of each, and every other check fails as before, a duplicate id in these tables included. The app refuses a folder where an id is held twice in the items, their types,
the jobs or the skills, an item's type is missing, or a skill's job or gathered item is; the monsters' refusals are in
the paragraph above. Which jobs are harvesting professions (2, 24, 26, 28 and 36 on
3.7.13.17, whose skills gather what the sub-areas' `harvestables` list) will be derived in Rust by step 3's PR 4.

The app reads the whole folder once at start (`data::GameData`) and refuses it whole when a table cannot be read: the
status bar then says it has no data, and its hover why ([shell.md](shell.md)).

## The extractor

`tools/extractor`, a .NET 10 console app and its test project, built as a stack of PRs, each format with the step that reads it. The
owner chose its libraries: AssetsTools.NET for the client's bundles, Cpp2IL for the names of its enums and its protocol's schema, AssetRipper.TextureDecoder for the tiles' BC7,
SkiaSharp to encode them (with its Linux native assets for CI), System.CommandLine for its options, xUnit v3 for its
tests. CI and `bun run check` build it and run its tests, which need no client. It reads the client's facts as they are and fails when the client contradicts what it relies on (but for the two broken references above, left out and counted); what the
bot derives from them (harvestables, bankers) is computed in Rust by the step that needs it.

```sh
dotnet run --project tools/extractor/src -- --help
dotnet run --project tools/extractor/src                     # the installed client into artifacts/data/<build>/,
                                                             # and its protocol's schema (docs/protocol.md)
dotnet run --project tools/extractor/src -- --client <dir>   # another copy of the client
dotnet run --project tools/extractor/src -- --output <dir>   # another data folder
```

It writes the folder beside its target (`<target>.d3b-staging`), then swaps it in, and replaces only a folder that
holds a `manifest.json`. A file's path and its name are unique ignoring case.

Each run extracts everything again, in about 30 s on 3.7.13.17, tiles and icons included (its archive, 105 MB, the same bytes on each run). It also writes the folder's archive,
`artifacts/data/client-<build>-format<n>.tar.gz` whatever `--output` names: the folder's files at its root in order of their
paths, with a fixed date, so that two runs of one extractor on one OS give the same bytes (gzip's header names the
OS). It is the file the `data` skill publishes and `data:fetch` unpacks. Format 1's asset, published for 3.7.13.17, was
named `client-<build>.tar.gz`; format 2 added the breeds and their heads (the owner, 2026-11-13): since a published
asset is never replaced, a build's data in a new format is a second asset of the build's release, named by its format.
Format 3 adds the items, their types, the jobs and their skills, and the items' and jobs' icons (the owner,
2026-11-14); format 4 the world map's hints, their categories and their pictures (step 3's (9b), 2026-11-15); format 5
the monsters, their grades' levels, drops and flags, their races and super races (blueprints v2's (v2.10), 2026-11-17);
format 6 the NPCs, their actions and their dialogs' questions and replies (step 4's R7, 2026-11-23), which bring the
archive of 3.7.14.18 from 105.7 MB to 128.7 MB; format 7 what a fight reads (the owner, 2026-11-30, above). The C# version's tools on `main`
(`scripts/extract/`, `scripts/unity/`) and its measures (`docs/client.md`) are the sources it was rewritten from.

## Where it lives

- **From source**: `bun run data:fetch <build>` downloads the release asset of the format `.github/game-data.json`
  names (a Rust test keeps it equal to `data::FORMAT`) into `data/`, which Git ignores but for
  its README. Without it the app starts and says it has no game data.
- **In a release**: `release.yml` reads the build from `.github/game-data.json`, downloads the asset of its format into `data/`, and
  `tauri build` bundles it (`bundle.resources`). The app reads it from `resource_dir()/data`.
- **The client's build** is its `Dofus_Data/StreamingAssets/version` file: three `Key=Value` lines ending in CRLF,
  `Version` (digits and dots, such as `3.7.13.17`), `BuildDate` (ISO 8601 with its offset, such as
  `2026-11-03T14:09:52+00:00`) and `ConfigUrl` (measured on 3.7.13.17, 113 bytes). The extractor refuses a key twice,
  another date format, or a file over 4 KiB. The manifest's `extractor` is its version and commit, such as
  `0.1.0+54ea8c5…`.
- **The client's folder**, read by the extractor and by studies: `--client`, else the `DOFUS_CLIENT` environment
  variable, else `%LOCALAPPDATA%\Ankama\Dofus-dofus3` on Windows. On macOS and Linux, where Dofus 3 has native
  clients, it must be named: where their launchers install it, and whether they hold the same data, is not measured.

## Published

Each asset was added to the C# version's `client-<build>` release on the owner's go; `.github/game-data.json` names
the one `next` reads.

- `client-3.7.14.18-format7.tar.gz`, from `next` dbf6256 (SHA-256 `1661caf6…`, 136,132,365 bytes), on 2026-12-01:
  the one named today, what a fight reads. Fetched back by `bun run data:fetch 3.7.14.18` into a `data/` the app reads
  whole in 0.43 s in release (`reads_the_folder_the_app_ships_when_there_is_one`).
- `client-3.7.14.18-format6.tar.gz`, from `next` 3951826 (SHA-256 `ee48d3ea…`, 128,708,047 bytes), on 2026-11-23. Fetched back by `bun run data:fetch 3.7.14.18` into a `data/` the app reads, bankers
  found (`reads_the_folder_the_app_ships_when_there_is_one`).
- `client-3.7.14.18-format5.tar.gz`, from `next` 220473d (SHA-256 `331fe578…`, 105,692,906 bytes), on 2026-11-17.
- `client-3.7.13.17-format5.tar.gz`, on 2026-11-17 (from the monsters' PR's b9412ad).
- `client-3.7.13.17-format4.tar.gz`, from `next` 55e4be8 (SHA-256 `3c4f5060…`, 105,345,462 bytes), on 2026-11-16;
  format 3 was never published.
- `client-3.7.13.17-format2.tar.gz`, from `next` 2b0577c (SHA-256 `2e3ac196…`, 84,146,484 bytes), on 2026-11-13.
- `client-3.7.13.17.tar.gz` (format 1), from `next` f3104e9 (SHA-256 `74cfd3c3…`).

## Rules

- A published `client-<build>` asset is never replaced; a fix comes with a new format.
- A change of shape bumps `data::FORMAT` and the extractor's format in the same PR.
- The app refuses a folder in another format rather than reading half of it.
