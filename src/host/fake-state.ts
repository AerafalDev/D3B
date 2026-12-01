import type {
  HistoryEntry_Serialize,
  PlayedCharacter_Serialize,
  RunStatus_Serialize,
  Settings,
  ZoneView,
} from "@/bindings.ts";
import type { FakeBlueprint } from "./fake-blueprints.ts";
import { mapAt, WORLD } from "./fake-world.ts";

/** A character's key as the back end writes it: its id's low 16 bits, then its id. */
export function keyOf(id: number): string {
  return `${id % 0x10000}-${id}`;
}

/** A character played on the invented world, seen `minutes` ago at `x`, `y`. */
function character(
  id: number,
  name: string,
  level: number,
  minutes: number,
  x: number,
  y: number,
  blueprint: string | null = null,
) {
  const map = mapAt(WORLD, x, y);
  return {
    key: keyOf(id),
    name,
    level,
    breedName: { fr: "Essayeur", en: "Trialist", de: "Trialist", es: "Trialist", pt: "Trialist" },
    head: null,
    sex: id % 2 === 0 ? "female" : "male",
    lastSeen: Date.now() - minutes * 60_000,
    place: {
      mapId: map?.id ?? null,
      at: { x, y },
      subArea: map?.subArea ?? null,
      area: { fr: "Plaine d'Essai", en: "Trial Plain", de: "Trial Plain", es: "Trial Plain", pt: "Trial Plain" },
    },
    blueprint,
    settings: {},
    dropped: [],
  } satisfies PlayedCharacter_Serialize;
}

/**
 * What the fake host holds, in memory only (the owner, 2026-12-01): it answers as the back end would, and starts again
 * from the same characters, zones and settings at each reload.
 */
export interface FakeState {
  settings: Settings;
  characters: PlayedCharacter_Serialize[];
  zones: ZoneView[];
  /** Each zone's change, so that Undo puts the zone back: its id and what it was, `null` when it did not exist. */
  zoneUndo: { id: string; was: ZoneView | null }[];
  zoneRedo: { id: string; was: ZoneView | null }[];
  runs: Map<string, { status: RunStatus_Serialize; blueprint: string | null }>;
  history: Map<string, HistoryEntry_Serialize[]>;
  /** My blueprints, by id; D3B's are read from `given-blueprints.json`. */
  blueprints: Map<string, FakeBlueprint>;
}

/** The fake host's state as it starts: three characters, one zone, the default settings. */
export function freshState(): FakeState {
  return {
    settings: { advancedTools: false, notifyRuns: true },
    characters: [
      character(70_001, "Aldric", 42, 3, -3, -3, "automatic-harvest"),
      character(70_002, "Brume", 12, 90, 0, -4),
      character(70_003, "Cèdre", 120, 60 * 24 * 3, 2, 2),
    ],
    zones: [
      {
        id: "champs-du-moulin",
        name: "Champs du Moulin",
        world: WORLD,
        maps: [
          [-5, -5],
          [-4, -5],
          [-4, -4],
        ],
      },
    ],
    zoneUndo: [],
    zoneRedo: [],
    runs: new Map(),
    history: new Map(),
    blueprints: new Map(),
  };
}
