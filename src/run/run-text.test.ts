import i18next from "i18next";
import { beforeAll, describe, expect, it } from "vitest";

import { initI18n } from "@/i18n/i18n.ts";
import { runLine } from "./run-text.ts";

describe("a run's line", () => {
  beforeAll(async () => {
    initI18n();
    await i18next.changeLanguage("en");
  });
  const t = i18next.t;

  it("asks for a blueprint before anything is chosen, and names it once chosen", () => {
    expect(runLine(undefined, null, t)).toEqual({ text: "Choose a blueprint to play", tone: "idle" });
    expect(runLine({ state: "stopped" }, "Harvest", t)).toEqual({
      text: "Stopped · Play to start “Harvest”",
      tone: "idle",
    });
  });

  it("says a running run green, and why it waits in amber", () => {
    expect(runLine({ state: "running", waiting: null }, "Harvest", t)).toEqual({
      text: "Harvest · running",
      tone: "running",
    });
    expect(runLine({ state: "running", waiting: "away" }, "Harvest", t).tone).toBe("waiting");
    expect(runLine({ state: "running", waiting: "fight" }, "Harvest", t).text).toBe(
      "Waiting · fight under way, play it by hand",
    );
  });

  it("says paused and finished in grey", () => {
    expect(runLine({ state: "paused" }, "Harvest", t)).toEqual({ text: "Paused · Play to resume", tone: "idle" });
    expect(runLine({ state: "finished" }, "Harvest", t).text).toBe("Finished · the character stays connected");
  });

  it("says why a run blocked in red, an unknown action's reason as it came", () => {
    const blocked = (reason: Parameters<typeof runLine>[0] & { state: "blocked" }) => runLine(reason, "Harvest", t);
    expect(blocked({ state: "blocked", reason: { kind: "nothingSent" }, graph: "events", node: "w" })).toEqual({
      text: "Blocked · nothing sent to the game for 10 min",
      tone: "blocked",
    });
    const stalled = { kind: "failed", reason: "no_progress_for_15_min" } as const;
    expect(blocked({ state: "blocked", reason: stalled, graph: "events", node: "h" }).text).toBe(
      "Blocked · no progress for 15 min",
    );
    const other = { kind: "failed", reason: "not_seen_yet" } as const;
    expect(blocked({ state: "blocked", reason: other, graph: "events", node: "h" }).text).toBe(
      "Blocked · not_seen_yet",
    );
  });
});

describe("a running run whose character runs no blueprint any more", () => {
  it("says it runs without a name", async () => {
    initI18n();
    await i18next.changeLanguage("en");
    expect(runLine({ state: "running", waiting: null }, null, i18next.t)).toEqual({ text: "Running", tone: "running" });
  });
});
