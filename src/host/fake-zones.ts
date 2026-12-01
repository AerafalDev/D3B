import type { Stroke, ZoneStepped_Serialize, ZoneView } from "@/bindings.ts";
import type { FakeState } from "./fake-state.ts";

/** A zone's id from its name, as the back end writes its file's: in lower case, its words joined by hyphens. */
function idFor(state: FakeState, name: string): string {
  const base =
    name
      .normalize("NFD")
      .replace(/\p{Diacritic}/gu, "")
      .toLowerCase()
      .replace(/[^a-z0-9]+/g, "-")
      .replace(/^-|-$/g, "") || "zone";
  let id = base;
  for (let n = 2; state.zones.some((zone) => zone.id === id); n += 1) {
    id = `${base}-${n}`;
  }
  return id;
}

function find(state: FakeState, id: string): ZoneView {
  const zone = state.zones.find((one) => one.id === id);
  if (zone === undefined) {
    throw { kind: "noSuchZone" };
  }
  return zone;
}

/**
 * Writes `zone` (or removes the zone `id` when `null`), remembering what it was so that Undo puts it back; a change
 * that changes nothing is no step, as the back end's.
 */
function write(state: FakeState, id: string, zone: ZoneView | null): void {
  const was = state.zones.find((one) => one.id === id) ?? null;
  if (JSON.stringify(was) === JSON.stringify(zone)) {
    return;
  }
  state.zoneUndo.push({ id, was });
  state.zoneRedo = [];
  state.zones =
    zone === null ? state.zones.filter((one) => one.id !== id) : [...state.zones.filter((one) => one.id !== id), zone];
}

/** Steps back or forth through the zones' changes: the zone it changed as it now is. */
function step(state: FakeState, from: "zoneUndo" | "zoneRedo"): ZoneStepped_Serialize | null {
  const change = state[from].pop();
  if (change === undefined) {
    return null;
  }
  const now = state.zones.find((one) => one.id === change.id) ?? null;
  (from === "zoneUndo" ? state.zoneRedo : state.zoneUndo).push({ id: change.id, was: now });
  state.zones =
    change.was === null
      ? state.zones.filter((one) => one.id !== change.id)
      : [...state.zones.filter((one) => one.id !== change.id), change.was];
  return { id: change.id, zone: change.was };
}

/** A zone's name as the back end keeps it: trimmed, and never empty. */
function named(name: string): string {
  const trimmed = name.trim();
  if (trimmed === "") {
    throw { kind: "emptyName" };
  }
  return trimmed;
}

/** A zone's maps as the back end keeps them: each once, by column then row. */
function sorted(maps: [number, number][]): [number, number][] {
  return [...maps].sort(([ax, ay], [bx, by]) => ax - bx || ay - by);
}

/** The zones' commands of the fake host, by name. */
export const zoneCommands = {
  zones: (state: FakeState) => ({ zones: state.zones, kept: [] }),
  create_zone: (state: FakeState, args: { name: string; world: number }) => {
    const name = named(args.name);
    const zone: ZoneView = { id: idFor(state, name), name, world: args.world, maps: [] };
    write(state, zone.id, zone);
    return zone;
  },
  rename_zone: (state: FakeState, args: { id: string; name: string }) => {
    const zone = { ...find(state, args.id), name: named(args.name) };
    write(state, zone.id, zone);
    return zone;
  },
  paint_zone: (state: FakeState, args: { id: string; stroke: Stroke }) => {
    const zone = find(state, args.id);
    const key = ([x, y]: [number, number]) => `${x},${y}`;
    const stroked = new Set(args.stroke.maps.map(key));
    const kept = zone.maps.filter((map) => !stroked.has(key(map)));
    const added = args.stroke.erase
      ? []
      : args.stroke.maps.filter((map) => !zone.maps.some((one) => key(one) === key(map)));
    const painted = { ...zone, maps: sorted(args.stroke.erase ? kept : [...zone.maps, ...added]) };
    write(state, zone.id, painted);
    return painted;
  },
  delete_zone: (state: FakeState, args: { id: string }) => {
    find(state, args.id);
    write(state, args.id, null);
    return null;
  },
  undo_zone: (state: FakeState) => step(state, "zoneUndo"),
  redo_zone: (state: FakeState) => step(state, "zoneRedo"),
};
