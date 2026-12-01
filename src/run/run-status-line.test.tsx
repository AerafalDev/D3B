import { cleanup, render, screen } from "@testing-library/react";
import i18next from "i18next";
import { afterEach, beforeAll, describe, expect, it, vi } from "vitest";

import { initI18n } from "@/i18n/i18n.ts";

vi.mock("@/bindings.ts", () => ({ commands: { blueprintGraphs: () => new Promise(() => {}) }, events: {} }));

const { RunStatusLine } = await import("./run-status-line.tsx");
const { useRuns } = await import("./run-store.ts");
const { usePlayed } = await import("@/characters/played/played-store.ts");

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
    const lines = screen.getByRole("status").querySelectorAll("p");
    expect([...lines].map((line) => line.textContent)).toEqual(["mine · running", "until · for 0 sec"]);
  });

  it("has one line when the run is not at work", () => {
    useRuns.setState({ runs: { "294-2": { state: "paused" } } });
    render(<RunStatusLine characterKey="294-2" />);
    expect(screen.getByRole("status").querySelectorAll("p")).toHaveLength(1);
  });
});
