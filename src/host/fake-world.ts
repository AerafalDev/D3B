import type { Atlas_Serialize, ItemView_Serialize, MapCells, MapView_Serialize, Names, WorldMaps } from "@/bindings.ts";
import item from "./pictures/item.svg";
import job from "./pictures/job.svg";
import world from "./pictures/world.svg";

// U7's world (the owner, 2026-12-01): a small one invented by hand, nothing read from the client, so that it can be
// committed and every screen shows the same thing on every machine.

// The invented names are written in French and English; the other languages read the English.
const names = (fr: string, en: string): Names => ({ fr, en, de: en, es: en, pt: en });

/** The one world: maps of 100 by 70 pixels, from (-5, -5) to (4, 4). */
export const WORLD = 1;
const MAP = [100, 70] as const;
const SPAN = 10;

/** The map at `x`, `y`: its id is made of its coordinates, so that it reads in a test. */
export function mapId(x: number, y: number): number {
  return 1000 + (x + 5) * 10 + (y + 5);
}

// Each sub-area, its maps given as a rectangle of coordinates.
const SUB_AREAS = [
  {
    id: 11,
    name: names("Champs du Moulin", "Mill Fields"),
    level: 5,
    area: 1,
    from: [-5, -5],
    to: [-2, -2],
    resources: [101, 102],
    monsters: 3,
  },
  {
    id: 12,
    name: names("Village du Port", "Harbour Village"),
    level: 1,
    area: 1,
    from: [-1, -5],
    to: [1, -3],
    resources: [],
    monsters: 0,
  },
  {
    id: 21,
    name: names("Bois des Frênes", "Ash Wood"),
    level: 15,
    area: 2,
    from: [-5, 0],
    to: [-1, 4],
    resources: [201, 202],
    monsters: 6,
  },
  {
    id: 22,
    name: names("Clairière", "Glade"),
    level: 25,
    area: 2,
    from: [0, 0],
    to: [4, 4],
    resources: [201],
    monsters: 4,
  },
];

function rectangle([x0, y0]: number[], [x1, y1]: number[]): [number, number][] {
  const maps: [number, number][] = [];
  for (let x = x0 ?? 0; x <= (x1 ?? 0); x += 1) {
    for (let y = y0 ?? 0; y <= (y1 ?? 0); y += 1) {
      maps.push([x, y]);
    }
  }
  return maps;
}

const JOBS = [
  { id: 901, name: names("Paysan", "Farmer"), icon: job },
  { id: 902, name: names("Bûcheron", "Lumberjack"), icon: job },
];

const RESOURCES = [
  { id: 101, name: names("Blé", "Wheat"), level: 1, job: 901, kind: names("Céréale", "Cereal") },
  { id: 102, name: names("Orge", "Barley"), level: 10, job: 901, kind: names("Céréale", "Cereal") },
  { id: 201, name: names("Frêne", "Ash"), level: 1, job: 902, kind: names("Bois", "Wood") },
  { id: 202, name: names("Châtaignier", "Chestnut"), level: 20, job: 902, kind: names("Bois", "Wood") },
];

/** The items the fake host finds: the resources, and a few things to keep or sell. */
export const ITEMS: ItemView_Serialize[] = [
  ...RESOURCES.map((resource) => ({
    id: resource.id,
    name: resource.name,
    level: resource.level,
    kind: resource.kind,
    icon: item,
  })),
  { id: 301, name: names("Pain d'Essai", "Trial Bread"), level: 5, kind: names("Pain", "Bread"), icon: item },
  { id: 302, name: names("Potion de Rappel", "Recall Potion"), level: 1, kind: names("Potion", "Potion"), icon: item },
];

const areaName = (id: number) =>
  id === 1 ? names("Plaine d'Essai", "Trial Plain") : names("Forêt d'Essai", "Trial Forest");

/** The atlas of the invented world: one world, two areas of two sub-areas each, two professions. */
export const ATLAS: Atlas_Serialize = {
  worlds: [
    {
      id: WORLD,
      name: names("Île d'Essai", "Trial Isle"),
      origin: [500, 350],
      mapSize: [...MAP],
      size: [MAP[0] * SPAN, MAP[1] * SPAN],
      minScale: 0.5,
      maxScale: 4,
      startScale: 1,
      zooms: [{ percent: 100, width: MAP[0] * SPAN, height: MAP[1] * SPAN, columns: 1, rows: 1, tiles: [world] }],
      hints: [
        { id: 1, kind: "bank", name: names("Banque du Port", "Harbour Bank"), at: [0, -4], level: 0, picture: null },
      ],
    },
  ],
  areas: [1, 2].map((area) => ({
    id: area,
    name: areaName(area),
    subAreas: SUB_AREAS.filter((subArea) => subArea.area === area).map((subArea) => {
      const maps: WorldMaps = { world: WORLD, at: rectangle(subArea.from, subArea.to), priority: [] };
      return {
        id: subArea.id,
        name: subArea.name,
        level: subArea.level,
        maps: [maps],
        resources: subArea.resources,
        monsters: subArea.monsters,
      };
    }),
  })),
  jobs: JOBS,
  resources: RESOURCES.map(({ id, name, level, job }) => ({ id, name, level, job, icon: item })),
};

/** The map at `x`, `y` of the invented world, or none outside it. */
export function mapAt(world: number, x: number, y: number): MapView_Serialize | null {
  const subArea = SUB_AREAS.find((one) => rectangle(one.from, one.to).some(([mx, my]) => mx === x && my === y));
  return world === WORLD && subArea !== undefined
    ? { id: mapId(x, y), at: [x, y], world, subArea: subArea.name }
    : null;
}

/** The maps of `ids` the invented world holds, in that order. */
export function findMaps(ids: readonly number[]): MapView_Serialize[] {
  return ids.flatMap((id) => {
    const x = Math.floor((id - 1000) / 10) - 5;
    const y = ((id - 1000) % 10) - 5;
    const map = mapAt(WORLD, x, y);
    return map === null || map.id !== id ? [] : [map];
  });
}

/** A map's cells: 560 walkable ones, a border of exits, and a resource here and there. */
export function mapCells(id: number): MapCells {
  const flags = Array.from({ length: 560 }, (_, cell) => (cell % 37 === 0 ? 0 : 3));
  const exits = Array.from({ length: 14 }, (_, column) => column);
  return {
    flags,
    exits,
    elements: [
      { id: id * 10, cell: 200 },
      { id: id * 10 + 1, cell: 300 },
    ],
  };
}

/** Up to 50 items whose French or English name holds `query`, or those of `ids` in their order. */
export function findItems(query: string, ids: readonly number[]): ItemView_Serialize[] {
  if (ids.length > 0) {
    return ids.flatMap((id) => ITEMS.filter((item) => item.id === id));
  }
  const folded = (text: string) =>
    text
      .normalize("NFD")
      .replace(/\p{Diacritic}/gu, "")
      .toLowerCase();
  const sought = folded(query.trim());
  return ITEMS.filter((item) => folded(item.name.fr).includes(sought) || folded(item.name.en).includes(sought)).slice(
    0,
    50,
  );
}
