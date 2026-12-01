import i18next from "i18next";
import { toast } from "sonner";
import { create } from "zustand";

import { commands, events, type PlayError, type RunError, type RunStatus } from "@/bindings.ts";
import { isTauri } from "@/lib/tauri.ts";
import { notify } from "./run-notify.ts";

/** What the player asks of a character's run from its tab. */
export type RunCommand = "play" | "pause" | "stop";

interface RunStore {
  /** Each character's run as last told, by its key; a character never played since D3B started has none. */
  runs: Record<string, RunStatus>;
  /** The blueprint each character's run keeps its copy of, by its key; none without a run (B9b). */
  blueprints: Record<string, string | null>;
  /** A change the back end told. */
  told: (key: string, status: RunStatus, blueprint?: string | null) => void;
  /**
   * Tells the character's run `command`; a refusal is said in a notification, by the character's `name`. Whether it was
   * taken, so that a gesture of several steps stops at the first refused.
   */
  ask: (key: string, name: string, command: RunCommand) => Promise<boolean>;
  /** Hears each change, then reads every run once; returns what stops hearing. */
  follow: () => () => void;
}

/** What a refused Play says, in the player's language. */
export function playFailure(error: PlayError, name: string): string {
  switch (error.kind) {
    case "problems":
      return i18next.t("run.failed.problems", { name, count: error.count });
    case "notRunnable":
      return i18next.t("run.failed.notRunnable", { name, kind: error.kind_id });
    case "unset":
      return i18next.t("run.failed.unset", { name, variable: error.variable });
    case "notRead":
      return i18next.t("run.failed.notRead", { name, reason: error.reason });
    default:
      return i18next.t(`run.failed.${error.kind}`, { name });
  }
}

/** What a refused Pause or Stop says. */
function runFailure(error: RunError, name: string): string {
  return i18next.t(`run.failed.${error.kind}`, { name });
}

async function asked(command: RunCommand, key: string): Promise<null> {
  switch (command) {
    case "play":
      return commands.playCharacter(key);
    case "pause":
      return commands.pauseCharacter(key);
    case "stop":
      return commands.stopCharacter(key);
  }
}

export const useRuns = create<RunStore>((set) => ({
  runs: {},
  blueprints: {},

  told: (key, status, blueprint = null) =>
    set((store) => ({
      runs: { ...store.runs, [key]: status },
      blueprints: { ...store.blueprints, [key]: blueprint },
    })),

  ask: async (key, name, command) => {
    try {
      await asked(command, key);
      return true;
    } catch (error) {
      // The command rejects with its typed error; anything else is a bug, said as it came.
      const failure = error as PlayError | RunError;
      if (typeof failure?.kind !== "string") {
        toast.error(String(error));
      } else if (command === "play") {
        toast.error(playFailure(failure as PlayError, name));
      } else {
        toast.error(runFailure(failure as RunError, name));
      }
      return false;
    }
  },

  follow: () => {
    if (!isTauri()) {
      return () => {};
    }
    let live = true;
    // The listener first, then the first read: a change between the two is never lost, and a change told wins over
    // the read, which may have left before it.
    const unlisten = events.runChanged.listen((event) => {
      if (live) {
        const before = useRuns.getState().runs[event.payload.key];
        useRuns.getState().told(event.payload.key, event.payload.status, event.payload.blueprint);
        void notify(event.payload.key, before, event.payload.status);
      }
    });
    void unlisten.then(() =>
      commands.characterRuns().then(
        (list) => {
          if (live) {
            set((store) => ({
              runs: { ...Object.fromEntries(list.map((run) => [run.key, run.status])), ...store.runs },
              blueprints: {
                ...Object.fromEntries(list.map((run) => [run.key, run.blueprint ?? null])),
                ...store.blueprints,
              },
            }));
          }
        },
        (error: unknown) => console.error("the characters' runs could not be read", error),
      ),
    );
    return () => {
      live = false;
      void unlisten.then((stop) => stop());
    };
  },
}));
