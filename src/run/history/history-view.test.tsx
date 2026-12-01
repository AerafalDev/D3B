import { act, cleanup, fireEvent, render, screen } from "@testing-library/react";
import i18next from "i18next";
import { afterEach, beforeAll, beforeEach, describe, expect, it, vi } from "vitest";

import { initI18n } from "@/i18n/i18n.ts";

vi.mock("@/bindings.ts", () => ({
  commands: { characterHistory: () => new Promise(() => {}), blueprintGraphs: () => new Promise(() => {}) },
  events: {},
}));

const { HistoryView } = await import("./history-view.tsx");
const { useHistory } = await import("./history-store.ts");
const { useEditors } = await import("@/shell/parts/editor-store.ts");

// 2026-12-01 at 10:00:05 UTC.
const AT = 1_796_119_205_000;

describe("the History view", () => {
  beforeAll(async () => {
    initI18n();
    await i18next.changeLanguage("en");
  });
  beforeEach(() => {
    useHistory.setState({ histories: {}, picked: null });
    useEditors.setState({ active: "played:294-2" });
  });
  afterEach(cleanup);

  it("lists the active tab's character's entries, its run coloured as its line, a Notify's text", () => {
    const doing = { blueprint: "harvest", graph: "events", node: "walk", since: AT, until: null };
    useHistory.setState({
      histories: {
        "294-2": {
          state: "read",
          first: 0,
          entries: [
            { kind: "run", at: AT, status: { state: "running", waiting: null, doing }, blueprint: "harvest" },
            { kind: "notice", at: AT + 1_000, text: "Bank full" },
          ],
        },
      },
    });
    render(<HistoryView />);
    const rows = screen.getAllByRole("listitem");
    expect(rows.map((row) => [...row.children].slice(1).map((part) => part.textContent))).toEqual([
      ["harvest · running", "walk"],
      ["Bank full"],
    ]);
    expect(rows[0]?.children[1]?.className).toContain("text-success");
    expect(rows.every((row) => row.querySelector("time") !== null)).toBe(true);
  });

  it("follows its end as entries come, until the player scrolls up", () => {
    const entries = [{ kind: "notice" as const, at: AT, text: "a" }];
    useHistory.setState({ histories: { "294-2": { state: "read", first: 0, entries } } });
    render(<HistoryView />);
    const list = screen.getByRole("list").parentElement as HTMLElement;
    // happy-dom lays nothing out: the list's heights are set by hand.
    Object.defineProperties(list, {
      scrollHeight: { configurable: true, value: 500 },
      clientHeight: { configurable: true, value: 100 },
    });
    const add = (text: string) =>
      act(() => {
        useHistory.getState().heard("294-2", [{ kind: "notice", at: AT, text }]);
      });
    add("b");
    expect(list.scrollTop).toBe(500);
    list.scrollTop = 100;
    fireEvent.scroll(list);
    add("c");
    expect(list.scrollTop).toBe(100);
  });

  it("shows the character picked while its tab stays active, then the active tab's again", () => {
    useHistory.setState({
      histories: {
        "294-2": { state: "read", first: 0, entries: [] },
        "294-9": { state: "read", first: 0, entries: [{ kind: "notice", at: AT, text: "other" }] },
      },
      picked: { key: "294-9", tab: "played:294-2" },
    });
    render(<HistoryView />);
    expect(screen.getByText("other")).toBeTruthy();
    cleanup();
    useEditors.setState({ active: "played:294-3" });
    useHistory.setState((store) => ({
      histories: { ...store.histories, "294-3": { state: "read", first: 0, entries: [] } },
    }));
    render(<HistoryView />);
    expect(screen.queryByText("other")).toBeNull();
  });

  it("says when there is no character, nothing yet, or why the journal was not read", () => {
    useEditors.setState({ active: null });
    render(<HistoryView />);
    expect(screen.getByText(/Open a character's tab/)).toBeTruthy();
    cleanup();
    useEditors.setState({ active: "played:294-2" });
    useHistory.setState({ histories: { "294-2": { state: "read", first: 0, entries: [] } } });
    render(<HistoryView />);
    expect(screen.getByText(/Nothing in the last 24 hours/)).toBeTruthy();
    cleanup();
    useHistory.setState({ histories: { "294-2": { state: "failed", error: { kind: "notRead", reason: "denied" } } } });
    render(<HistoryView />);
    expect(screen.getByText("The History could not be read: denied")).toBeTruthy();
    fireEvent.click(screen.getByRole("button", { name: "Try again" }));
    expect(screen.getByText("Reading the History…")).toBeTruthy();
  });
});
