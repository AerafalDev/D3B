import { cleanup, fireEvent, render, screen } from "@testing-library/react";
import i18next from "i18next";
import { afterEach, beforeAll, describe, expect, it, vi } from "vitest";

import { initI18n } from "@/i18n/i18n.ts";

vi.mock("@/bindings.ts", () => ({ commands: { blueprintGraphs: () => new Promise(() => {}) }, events: {} }));

const { RunStatusLine } = await import("./run-status-line.tsx");
const { useRuns } = await import("./run-store.ts");
const { usePlayed } = await import("@/characters/played/played-store.ts");
const { useHistory } = await import("./history/history-store.ts");
const { useLayout } = await import("@/shell/layout-store.ts");

describe("the run's status line", () => {
  beforeAll(async () => {
    initI18n();
    await i18next.changeLanguage("en");
  });
  afterEach(cleanup);

  it("names the run's own blueprint and says its node while it runs", () => {
    usePlayed.setState({ played: [{ key: "294-2", name: "Kalyx", blueprint: "other" } as never] });
    const doing = { blueprint: "mine", graph: "events", node: "until", since: Date.now(), until: null };
    useRuns.setState({ runs: { "294-2": { state: "running", waiting: null, doing } } });
    render(<RunStatusLine characterKey="294-2" />);
    const lines = screen.getByRole("status").querySelectorAll("span");
    expect([...lines].map((line) => line.textContent)).toEqual(["mine · running", "until · for 0 sec"]);
  });

  it("has one line when the run is not at work", () => {
    useRuns.setState({ runs: { "294-2": { state: "paused" } } });
    render(<RunStatusLine characterKey="294-2" />);
    expect(screen.getByRole("status").querySelectorAll("span")).toHaveLength(1);
  });

  it("names the run's own blueprint while it runs with no node told, the choice only after Stop", () => {
    usePlayed.setState({ played: [{ key: "294-2", name: "Kalyx", blueprint: "other" } as never] });
    useRuns.setState({ runs: { "294-2": { state: "running", waiting: null } }, blueprints: { "294-2": "mine" } });
    render(<RunStatusLine characterKey="294-2" />);
    expect(screen.getByRole("status").textContent).toBe("mine · running");
    cleanup();
    useRuns.setState({ runs: { "294-2": { state: "stopped" } }, blueprints: { "294-2": null } });
    render(<RunStatusLine characterKey="294-2" />);
    expect(screen.getByRole("status").textContent).toContain("other");
  });

  it("shows the character's History in the panel when clicked", () => {
    useLayout.setState({ panelView: null, visible: { primarySideBar: true, panel: false, secondarySideBar: false } });
    useRuns.setState({ runs: { "294-2": { state: "paused" } } });
    render(<RunStatusLine characterKey="294-2" />);
    fireEvent.click(screen.getByRole("button", { name: "Show this run's History" }));
    expect(useHistory.getState().picked?.key).toBe("294-2");
    expect([useLayout.getState().visible.panel, useLayout.getState().panelView]).toEqual([true, "history"]);
  });
});
