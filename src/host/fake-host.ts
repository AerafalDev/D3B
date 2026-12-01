import { mockIPC, mockWindows } from "@tauri-apps/api/mocks";
import type { AppInfo_Serialize, RelayStatus_Serialize, Settings } from "@/bindings.ts";
import { blueprintCommands } from "./fake-blueprints.ts";
import { markFakeHost } from "./fake-flag.ts";
import { runCommands } from "./fake-runs.ts";
import { type FakeState, freshState } from "./fake-state.ts";
import { ATLAS, findItems, findMaps, mapAt, mapCells } from "./fake-world.ts";
import { zoneCommands } from "./fake-zones.ts";

type Handler = (state: FakeState, args: never) => unknown;

const relay: RelayStatus_Serialize = {
  state: "ready",
  reason: null,
  clientBuild: "0.0.0.0",
  gameConnections: 0,
  notUnderstood: 0,
  connections: [],
};

/** Every command the fake host answers, by the name the back end registers it under. */
export const FAKE_COMMANDS: Record<string, Handler> = {
  app_info: (): AppInfo_Serialize => ({ version: "fake", gameBuild: "0.0.0.0", dataError: null, os: "windows" }),
  app_settings: (state) => ({ settings: state.settings, kept: null }),
  set_app_settings: (state, args: { settings: Settings }) => {
    state.settings = args.settings;
    return null;
  },
  relay_status: () => relay,
  relay_restore: () => null,
  world_atlas: () => ATLAS,
  map_cells: (_, args: { mapId: number }) => mapCells(args.mapId),
  map_at: (_, args: { world: number; x: number; y: number }) => mapAt(args.world, args.x, args.y),
  find_maps: (_, args: { ids: number[] }) => findMaps(args.ids),
  find_items: (_, args: { query: string; ids: number[] }) => findItems(args.query, args.ids),
  // The Protocol view watches no frame: the fake host relays no game.
  inspector_watch: () => [],
  inspector_frame: () => ({ kind: "gone" }),
  ...blueprintCommands,
  ...zoneCommands,
  ...runCommands,
};

/** What the fake host answers `command` with, or why it cannot, as the back end rejects a command. */
export function answer(state: FakeState, command: string, args: unknown): unknown {
  // The window's and the other plugins' commands: the browser has no window to move or close.
  if (command.startsWith("plugin:")) {
    return null;
  }
  const handler = FAKE_COMMANDS[command];
  if (handler === undefined) {
    throw `The fake host does not answer ${command} yet.`;
  }
  return handler(state, (args ?? {}) as never);
}

/**
 * U7's fake host (the owner, 2026-12-01): in a browser, `bun run dev` answers the back end's commands and events from
 * a small invented world held in memory, so that every screen can be used without Rust or the client. The shipped app
 * never loads it (`main.tsx`).
 */
export function installFakeHost(): FakeState {
  const state = freshState();
  markFakeHost();
  mockWindows("main");
  mockIPC((command, args) => answer(state, command, args), { shouldMockEvents: true });
  // The pictures are the fake host's own files, which the browser reads as they are.
  // `mockIPC` has just made `__TAURI_INTERNALS__`, which Tauri's own `convertFileSrc` reads.
  const internals = (globalThis as unknown as { __TAURI_INTERNALS__: Record<string, unknown> }).__TAURI_INTERNALS__;
  internals["convertFileSrc"] = (path: string) => path;
  return state;
}
