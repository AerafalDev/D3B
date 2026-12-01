import { beforeEach, describe, expect, it, vi } from "vitest";

import type { HistoryEntry } from "@/bindings.ts";

// The back end, faked: what the History command answers, and the listener of the entries added.
const backEnd = vi.hoisted(() => ({
  history: vi.fn(),
  heard: null as null | ((event: { payload: { key: string; entries: unknown[] } }) => void),
}));
vi.mock("@/bindings.ts", () => ({
  commands: { characterHistory: backEnd.history },
  events: {
    historyAdded: {
      listen: (heard: typeof backEnd.heard) => {
        backEnd.heard = heard;
        return Promise.resolve(() => {});
      },
    },
  },
}));
vi.mock("@/lib/tauri.ts", () => ({ isTauri: () => true }));

const { HISTORY_VIEW, MOST, merged, revealHistory, useHistory } = await import("./history-store.ts");
const { useLayout } = await import("@/shell/layout-store.ts");
const { useEditors } = await import("@/shell/parts/editor-store.ts");

const KEY = "294-2";

function notice(at: number, text = "n"): HistoryEntry {
  return { kind: "notice", at, text };
}

describe("a character's History", () => {
  beforeEach(() => {
    backEnd.history.mockReset();
    useHistory.setState({ histories: {}, picked: null });
  });

  it("reads the journal once, then adds what it hears at its end", async () => {
    backEnd.history.mockResolvedValue([notice(1)]);
    await useHistory.getState().read(KEY);
    await useHistory.getState().read(KEY);
    expect(backEnd.history).toHaveBeenCalledOnce();
    useHistory.getState().heard(KEY, [notice(2), notice(3)]);
    expect(useHistory.getState().histories[KEY]).toEqual({
      state: "read",
      entries: [notice(1), notice(2), notice(3)],
      first: 0,
    });
  });

  it("keeps what it hears while it reads, without what the journal already holds", async () => {
    let answer: (entries: HistoryEntry[]) => void = () => {};
    backEnd.history.mockReturnValue(new Promise((resolve) => (answer = resolve)));
    const reading = useHistory.getState().read(KEY);
    useHistory.getState().heard(KEY, [notice(1), notice(2)]);
    answer([notice(1)]);
    await reading;
    expect(useHistory.getState().histories[KEY]).toEqual({ state: "read", entries: [notice(1), notice(2)], first: 0 });
  });

  it("hears nothing for a character not shown yet, whose journal it reads whole later", () => {
    useHistory.getState().heard(KEY, [notice(1)]);
    expect(useHistory.getState().histories).toEqual({});
  });

  it("drops the oldest past the most it holds, each kept entry keeping its number", async () => {
    backEnd.history.mockResolvedValue(Array.from({ length: MOST }, (_, at) => notice(at)));
    await useHistory.getState().read(KEY);
    useHistory.getState().heard(KEY, [notice(MOST), notice(MOST + 1)]);
    const history = useHistory.getState().histories[KEY];
    expect(history?.state === "read" && [history.entries.length, history.first, history.entries[0]]).toEqual([
      MOST,
      2,
      notice(2),
    ]);
  });

  it("says why a journal was not read, and reads it again when asked", async () => {
    backEnd.history.mockRejectedValueOnce({ kind: "noFolder" });
    await useHistory.getState().read(KEY);
    expect(useHistory.getState().histories[KEY]).toEqual({ state: "failed", error: { kind: "noFolder" } });
    backEnd.history.mockRejectedValueOnce(new Error("boom"));
    await useHistory.getState().read(KEY);
    expect(useHistory.getState().histories[KEY]).toEqual({
      state: "failed",
      error: { kind: "notRead", reason: "Error: boom" },
    });
  });

  it("merges a read with what was heard, leaving out what both hold", () => {
    expect(merged([notice(1), notice(2)], [notice(2), notice(3)])).toEqual([notice(1), notice(2), notice(3)]);
    expect(merged([], [notice(1, "a"), notice(1, "b")])).toEqual([notice(1, "a"), notice(1, "b")]);
  });

  it("hears the entries the back end adds, once followed", async () => {
    backEnd.history.mockResolvedValue([]);
    await useHistory.getState().read(KEY);
    const stop = useHistory.getState().follow();
    backEnd.heard?.({ payload: { key: KEY, entries: [notice(5)] } });
    stop();
    backEnd.heard?.({ payload: { key: KEY, entries: [notice(6)] } });
    expect(useHistory.getState().histories[KEY]).toEqual({ state: "read", entries: [notice(5)], first: 0 });
  });

  it("is revealed in the panel on a character, picked while the tab active stays so", () => {
    useEditors.setState({ active: "character:1" });
    useLayout.setState({ visible: { primarySideBar: true, panel: false, secondarySideBar: false }, panelView: null });
    revealHistory(KEY);
    expect(useHistory.getState().picked).toEqual({ key: KEY, tab: "character:1" });
    expect([useLayout.getState().visible.panel, useLayout.getState().panelView]).toEqual([true, HISTORY_VIEW]);
  });

  it("forgets a pick once another tab is active, so its tab shows its own character when back", () => {
    useEditors.setState({ active: "character:1" });
    useHistory.getState().pick(KEY);
    useEditors.setState({ active: "character:1" });
    expect(useHistory.getState().picked?.key).toBe(KEY);
    useEditors.setState({ active: "character:2" });
    useEditors.setState({ active: "character:1" });
    expect(useHistory.getState().picked).toBeNull();
  });
});
