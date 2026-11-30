import i18next from "i18next";
import { beforeAll, beforeEach, describe, expect, it, vi } from "vitest";

import { initI18n } from "@/i18n/i18n.ts";

// The back end and the notifications, faked: what each command asks, and what a refusal says.
const backEnd = vi.hoisted(() => ({
  play: vi.fn(),
  pause: vi.fn(),
  stop: vi.fn(),
  runs: vi.fn(),
  notify: vi.fn(),
  heard: null as null | ((event: { payload: unknown }) => void),
  toasts: [] as string[],
}));
vi.mock("@/bindings.ts", () => ({
  commands: {
    playCharacter: backEnd.play,
    pauseCharacter: backEnd.pause,
    stopCharacter: backEnd.stop,
    characterRuns: backEnd.runs,
  },
  events: {
    runChanged: {
      listen: (heard: (event: { payload: unknown }) => void) => {
        backEnd.heard = heard;
        return Promise.resolve(() => {});
      },
    },
  },
}));
vi.mock("@/lib/tauri.ts", () => ({ isTauri: () => true }));
vi.mock("./run-notify.ts", () => ({ notify: backEnd.notify }));
vi.mock("sonner", () => ({ toast: { error: (text: string) => backEnd.toasts.push(text) } }));

const { useRuns } = await import("./run-store.ts");

describe("a character's run from its tab", () => {
  beforeAll(async () => {
    initI18n();
    await i18next.changeLanguage("en");
  });
  beforeEach(() => {
    for (const command of [backEnd.play, backEnd.pause, backEnd.stop, backEnd.runs, backEnd.notify]) {
      command.mockReset();
    }
    backEnd.toasts.length = 0;
    useRuns.setState({ runs: {} });
  });

  it("asks the back end to play, pause and stop, and says nothing when it did", async () => {
    for (const command of [backEnd.play, backEnd.pause, backEnd.stop]) {
      command.mockResolvedValue(null);
    }
    await useRuns.getState().ask("294-2", "Kalyx", "play");
    await useRuns.getState().ask("294-2", "Kalyx", "pause");
    await useRuns.getState().ask("294-2", "Kalyx", "stop");
    expect([backEnd.play, backEnd.pause, backEnd.stop].map((command) => command.mock.calls)).toEqual([
      [["294-2"]],
      [["294-2"]],
      [["294-2"]],
    ]);
    expect(backEnd.toasts).toEqual([]);
  });

  it("says why Play or Pause was refused in a notification", async () => {
    backEnd.play.mockRejectedValueOnce({ kind: "noBlueprint" });
    await useRuns.getState().ask("294-2", "Kalyx", "play");
    backEnd.play.mockRejectedValueOnce({ kind: "problems", count: 2 });
    await useRuns.getState().ask("294-2", "Kalyx", "play");
    backEnd.pause.mockRejectedValueOnce({ kind: "busy" });
    await useRuns.getState().ask("294-2", "Kalyx", "pause");
    expect(backEnd.toasts).toEqual([
      "Kalyx did not play: choose a blueprint first.",
      "Kalyx did not play: its blueprint has 2 problems, listed in its editor.",
      "Kalyx's run takes no command right now. Try again.",
    ]);
  });

  it("says the refusals that carry their own words, and an untyped rejection as it came", async () => {
    backEnd.play.mockRejectedValueOnce({ kind: "notRunnable", kind_id: "zaap" });
    await useRuns.getState().ask("294-2", "Kalyx", "play");
    backEnd.play.mockRejectedValueOnce({ kind: "unset", variable: "zone" });
    await useRuns.getState().ask("294-2", "Kalyx", "play");
    backEnd.play.mockRejectedValueOnce({ kind: "notRead", reason: "the disk is full" });
    await useRuns.getState().ask("294-2", "Kalyx", "play");
    backEnd.stop.mockRejectedValueOnce(new Error("a bug"));
    await useRuns.getState().ask("294-2", "Kalyx", "stop");
    expect(backEnd.toasts).toEqual([
      "Kalyx did not play: this version cannot run the node zaap yet.",
      "Kalyx did not play: the variable zone has no value.",
      "Kalyx did not play: the disk is full",
      "Error: a bug",
    ]);
  });

  it("keeps what it heard when the first read fails", async () => {
    const errors = vi.spyOn(console, "error").mockImplementation(() => {});
    backEnd.runs.mockRejectedValue(new Error("gone"));
    const stop = useRuns.getState().follow();
    backEnd.heard?.({ payload: { key: "294-2", status: { state: "paused" } } });
    await vi.waitFor(() => expect(errors).toHaveBeenCalled());
    expect(useRuns.getState().runs).toEqual({ "294-2": { state: "paused" } });
    stop();
    errors.mockRestore();
  });

  it("hears each change, and a change heard wins over the first read", async () => {
    let read: (runs: unknown) => void = () => {};
    backEnd.runs.mockReturnValue(new Promise((resolve) => (read = resolve)));
    const stop = useRuns.getState().follow();
    await vi.waitFor(() => expect(backEnd.runs).toHaveBeenCalled());
    backEnd.heard?.({ payload: { key: "294-2", status: { state: "paused" } } });
    read([
      { key: "294-2", status: { state: "running", waiting: null } },
      { key: "294-3", status: { state: "finished" } },
    ]);
    await vi.waitFor(() => expect(Object.keys(useRuns.getState().runs)).toHaveLength(2));
    expect(useRuns.getState().runs).toEqual({ "294-2": { state: "paused" }, "294-3": { state: "finished" } });
    // Only what was heard is notified, with the state it left: the first read never notifies.
    expect(backEnd.notify.mock.calls).toEqual([["294-2", undefined, { state: "paused" }]]);
    stop();
  });
});
