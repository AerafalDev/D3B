import { cleanup, render, screen } from "@testing-library/react";
import i18next from "i18next";
import { afterEach, beforeAll, describe, expect, it, vi } from "vitest";

import type { RunStatus } from "@/bindings.ts";
import { initI18n } from "@/i18n/i18n.ts";

vi.mock("@/bindings.ts", () => ({ commands: {}, events: {} }));

const { RunDot } = await import("./run-dot.tsx");
const { useRuns } = await import("./run-store.ts");

function dot(status: RunStatus | undefined) {
  useRuns.setState({ runs: status === undefined ? {} : { "294-2": status } });
  return render(<RunDot characterKey="294-2" />);
}

describe("the run's dot in the Characters view", () => {
  beforeAll(async () => {
    initI18n();
    await i18next.changeLanguage("en");
  });
  afterEach(cleanup);

  it("marks a running, waiting or blocked run, its line as its name", () => {
    dot({ state: "running", waiting: null });
    expect(screen.getByRole("img").className).toContain("bg-[#3fb950]");
    cleanup();
    dot({ state: "running", waiting: "fight" });
    expect(screen.getByRole("img", { name: "Waiting · fight under way, play it by hand" }).className).toContain(
      "bg-[#d29922]",
    );
    cleanup();
    dot({ state: "blocked", reason: { kind: "died" }, graph: "events", node: "w" });
    expect(screen.getByRole("img").className).toContain("bg-[#f85149]");
  });

  it("marks nothing never played, stopped, paused or finished", () => {
    for (const status of [undefined, { state: "stopped" }, { state: "paused" }, { state: "finished" }] as const) {
      const { container } = dot(status);
      expect(container.innerHTML).toBe("");
      cleanup();
    }
  });
});
