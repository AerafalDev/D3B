import { clearMocks } from "@tauri-apps/api/mocks";
import { afterEach, describe, expect, it } from "vitest";

import { commands, events, type RunChanged } from "@/bindings.ts";
import { onFakeHost } from "./fake-flag.ts";
import { answer, installFakeHost } from "./fake-host.ts";
import { freshState, keyOf } from "./fake-state.ts";
import { findMaps, mapAt, mapId, WORLD } from "./fake-world.ts";

describe("the fake host", () => {
  afterEach(() => clearMocks());

  it("answers the back end's commands through Tauri's own bindings, and says it is installed", async () => {
    installFakeHost();
    expect(onFakeHost()).toBe(true);
    expect((await commands.appInfo()).version).toBe("fake");
    expect((await commands.playedCharacters()).characters.map((one) => one.name)).toEqual(["Aldric", "Brume", "Cèdre"]);
    expect((await commands.worldAtlas()).areas.flatMap((area) => area.subAreas)).toHaveLength(4);
  });

  it("refuses a command it does not answer yet, as the back end rejects one, and answers the window's with nothing", () => {
    const state = freshState();
    expect(() => answer(state, "blueprint_graphs", { id: "x" })).toThrow("does not answer blueprint_graphs yet");
    expect(answer(state, "plugin:window|close", {})).toBeNull();
  });

  it("finds the invented world's maps by their place and their id, and none outside it", () => {
    const map = mapAt(WORLD, -3, -3);
    expect(map?.subArea?.fr).toBe("Champs du Moulin");
    expect(findMaps([mapId(-3, -3), mapId(9, 9), 1])).toEqual([map]);
    expect(mapAt(WORLD, 9, 9)).toBeNull();
    expect(mapAt(2, -3, -3)).toBeNull();
  });

  it("finds items by either name, accents aside, or by their ids in their order", () => {
    const state = freshState();
    const names = (found: unknown) => (found as { name: { en: string } }[]).map((item) => item.name.en);
    expect(names(answer(state, "find_items", { query: "ble", ids: [] }))).toEqual(["Wheat"]);
    expect(names(answer(state, "find_items", { query: "", ids: [302, 101] }))).toEqual(["Recall Potion", "Wheat"]);
  });

  it("creates, paints, renames and deletes a zone in memory, and undoes and redoes each step", () => {
    const state = freshState();
    const created = answer(state, "create_zone", { name: "Nouvelle zone", world: WORLD }) as { id: string };
    expect(created.id).toBe("nouvelle-zone");
    expect((answer(state, "create_zone", { name: "Nouvelle zone", world: WORLD }) as { id: string }).id).toBe(
      "nouvelle-zone-2",
    );
    answer(state, "paint_zone", {
      id: "nouvelle-zone",
      stroke: {
        maps: [
          [0, 0],
          [1, 0],
        ],
        erase: false,
      },
    });
    const erased = answer(state, "paint_zone", { id: "nouvelle-zone", stroke: { maps: [[0, 0]], erase: true } });
    expect(erased).toMatchObject({ maps: [[1, 0]] });
    expect(answer(state, "undo_zone", {})).toMatchObject({
      id: "nouvelle-zone",
      zone: {
        maps: [
          [0, 0],
          [1, 0],
        ],
      },
    });
    expect(answer(state, "redo_zone", {})).toMatchObject({ zone: { maps: [[1, 0]] } });
    answer(state, "delete_zone", { id: "nouvelle-zone" });
    expect(state.zones.map((zone) => zone.id)).toEqual(["champs-du-moulin", "nouvelle-zone-2"]);
  });

  it("refuses an unknown zone and an empty name with the back end's errors, and trims a name", () => {
    const state = freshState();
    const refused = (command: string, args: object) => {
      try {
        answer(state, command, args);
      } catch (error) {
        return error;
      }
      return "answered";
    };
    expect(refused("rename_zone", { id: "none", name: "x" })).toEqual({ kind: "noSuchZone" });
    expect(refused("paint_zone", { id: "none", stroke: { maps: [], erase: false } })).toEqual({ kind: "noSuchZone" });
    expect(refused("delete_zone", { id: "none" })).toEqual({ kind: "noSuchZone" });
    expect(refused("create_zone", { name: "  ", world: WORLD })).toEqual({ kind: "emptyName" });
    expect(answer(state, "rename_zone", { id: "champs-du-moulin", name: "  Bois  " })).toMatchObject({ name: "Bois" });
  });

  it("keeps no step for a change that changes nothing, keeps the maps in order, and forgets the redo at a change", () => {
    const state = freshState();
    expect(answer(state, "undo_zone", {})).toBeNull();
    expect(answer(state, "redo_zone", {})).toBeNull();
    answer(state, "paint_zone", { id: "champs-du-moulin", stroke: { maps: [[-5, -5]], erase: false } });
    expect(state.zoneUndo).toEqual([]);
    const painted = answer(state, "paint_zone", { id: "champs-du-moulin", stroke: { maps: [[-6, 1]], erase: false } });
    expect(painted).toMatchObject({
      maps: [
        [-6, 1],
        [-5, -5],
        [-4, -5],
        [-4, -4],
      ],
    });
    answer(state, "undo_zone", {});
    answer(state, "rename_zone", { id: "champs-du-moulin", name: "Moulin" });
    expect(answer(state, "redo_zone", {})).toBeNull();
  });

  it("refuses to play a character without a blueprint, and tells a run's changes as the back end's events", async () => {
    const state = installFakeHost();
    const told: RunChanged[] = [];
    const stop = await events.runChanged.listen((event) => {
      told.push(event.payload);
    });
    const key = keyOf(70_001);
    await expect(commands.playCharacter(key)).rejects.toEqual({ kind: "noBlueprint" });
    await commands.setCharacterBlueprint(key, "harvest");
    await commands.playCharacter(key);
    await commands.pauseCharacter(key);
    stop();
    expect(told.map((one) => one.status.state)).toEqual(["running", "paused"]);
    expect(await commands.characterRuns()).toEqual([{ key, status: { state: "paused" }, blueprint: "harvest" }]);
    expect((await commands.characterHistory(key)).map((entry) => entry.kind)).toEqual(["run", "run"]);
    expect(state.characters[0]?.blueprint).toBe("harvest");
  });

  it("does nothing at Pause or Stop without a run, resumes a paused run with its blueprint, and stops it without one", () => {
    const state = installFakeHost();
    const key = keyOf(70_002);
    expect(answer(state, "pause_character", { key })).toBeNull();
    expect(answer(state, "stop_character", { key })).toBeNull();
    expect(state.runs.size).toBe(0);
    answer(state, "set_character_blueprint", { key, blueprint: "harvest" });
    answer(state, "play_character", { key });
    answer(state, "pause_character", { key });
    answer(state, "set_character_blueprint", { key, blueprint: null });
    answer(state, "play_character", { key });
    expect(state.runs.get(key)).toEqual({
      status: { state: "running", waiting: null, doing: null },
      blueprint: "harvest",
    });
    answer(state, "stop_character", { key });
    expect(state.runs.get(key)).toEqual({ status: { state: "stopped" }, blueprint: null });
    expect(() => answer(state, "pause_character", { key: "1-1" })).toThrow();
  });

  it("keeps a character's own setting, and resets it to the blueprint's default", () => {
    const state = installFakeHost();
    const key = keyOf(70_001);
    answer(state, "set_character_setting", { key, variable: "pods", value: "80" });
    expect(state.characters[0]?.settings).toEqual({ pods: "80" });
    answer(state, "set_character_setting", { key, variable: "pods", value: null });
    expect(state.characters[0]?.settings).toEqual({});
  });
});
