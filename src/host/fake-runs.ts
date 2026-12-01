import { emit } from "@tauri-apps/api/event";
import type { HistoryEntry_Serialize, RunStatus_Serialize } from "@/bindings.ts";
import type { FakeState } from "./fake-state.ts";

/** A character's run moved to `status`: kept, told in its History, and sent as the back end's events are. */
function tell(state: FakeState, key: string, status: RunStatus_Serialize, blueprint: string | null): null {
  state.runs.set(key, { status, blueprint });
  const entry: HistoryEntry_Serialize = { kind: "run", at: Date.now(), status, blueprint };
  state.history.set(key, [...(state.history.get(key) ?? []), entry]);
  void emit("run-changed", { key, status, blueprint });
  void emit("history-added", { key, entries: [entry] });
  return null;
}

function known(state: FakeState, key: string) {
  const character = state.characters.find((one) => one.key === key);
  if (character === undefined) {
    throw { kind: "noSuchCharacter" };
  }
  return character;
}

/** The characters' and their runs' commands of the fake host, by name. */
export const runCommands = {
  played_characters: (state: FakeState) => ({ characters: state.characters, kept: [] }),
  forget_character: (state: FakeState, args: { key: string }) => {
    known(state, args.key);
    state.characters = state.characters.filter((one) => one.key !== args.key);
    void emit("played-changed", null);
    return null;
  },
  set_character_blueprint: (state: FakeState, args: { key: string; blueprint: string | null }) => {
    known(state, args.key).blueprint = args.blueprint;
    void emit("played-changed", null);
    return null;
  },
  set_character_setting: (state: FakeState, args: { key: string; variable: string; value: string | null }) => {
    const character = known(state, args.key);
    const { [args.variable]: _, ...others } = character.settings;
    character.settings = args.value === null ? others : { ...others, [args.variable]: args.value };
    void emit("played-changed", null);
    return null;
  },
  dismiss_dropped_settings: (state: FakeState, args: { key: string }) => {
    known(state, args.key).dropped = [];
    return null;
  },
  // A run on the fake host does nothing but say it runs: there is no game to act in. A paused run resumes with the
  // blueprint it keeps, whatever the character's is now, as the back end's.
  play_character: (state: FakeState, args: { key: string }) => {
    const character = known(state, args.key);
    const run = state.runs.get(args.key);
    if (run?.status.state === "paused") {
      return tell(state, args.key, { state: "running", waiting: null, doing: null }, run.blueprint);
    }
    if (character.blueprint === null) {
      throw { kind: "noBlueprint" };
    }
    return tell(state, args.key, { state: "running", waiting: null, doing: null }, character.blueprint);
  },
  // Pause and Stop without a run under way do nothing; a stopped run keeps no blueprint.
  pause_character: (state: FakeState, args: { key: string }) => {
    known(state, args.key);
    const run = state.runs.get(args.key);
    return run?.status.state === "running" ? tell(state, args.key, { state: "paused" }, run.blueprint) : null;
  },
  stop_character: (state: FakeState, args: { key: string }) => {
    known(state, args.key);
    const now = state.runs.get(args.key)?.status.state;
    return now === "running" || now === "paused" ? tell(state, args.key, { state: "stopped" }, null) : null;
  },
  character_runs: (state: FakeState) => [...state.runs].map(([key, run]) => ({ key, ...run })),
  character_history: (state: FakeState, args: { key: string }) => state.history.get(args.key) ?? [],
};
