import i18next from "i18next";
import { beforeAll, beforeEach, describe, expect, it, vi } from "vitest";

import { initI18n } from "@/i18n/i18n.ts";

// The system's notifications, faked: whether D3B may notify, and what it showed.
const system = vi.hoisted(() => ({ granted: true, failing: false, asked: 0, shown: [] as unknown[] }));
vi.mock("@tauri-apps/plugin-notification", () => ({
  isPermissionGranted: () => (system.failing ? Promise.reject(new Error("no")) : Promise.resolve(system.granted)),
  requestPermission: () => {
    system.asked += 1;
    return Promise.resolve("denied");
  },
  sendNotification: (shown: unknown) => system.shown.push(shown),
}));
vi.mock("@/bindings.ts", () => ({ commands: {}, events: {} }));

const { notice, notify } = await import("./run-notify.ts");
const { usePlayed } = await import("@/characters/played/played-store.ts");
const { useAppSettings } = await import("@/shell/app-settings.ts");

const BLOCKED = { state: "blocked", reason: { kind: "nothingSent" }, graph: "events", node: "w" } as const;

describe("the system notification of a run", () => {
  beforeAll(async () => {
    initI18n();
    await i18next.changeLanguage("en");
  });
  beforeEach(() => {
    system.shown.length = 0;
    usePlayed.setState({ played: [{ key: "294-2", name: "Kalyx" } as never] });
    useAppSettings.setState({ notifyRuns: true });
  });

  it("names the character and says why when a run blocks or finishes", () => {
    expect(notice("294-2", { state: "running", waiting: null }, BLOCKED)).toEqual({
      title: "Kalyx is blocked",
      body: "Blocked · nothing sent to the game for 10 min",
    });
    expect(notice("294-2", undefined, { state: "finished" })?.title).toBe("Kalyx finished");
  });

  it("gives none for a pause, a run starting or waiting, or a state told again", () => {
    expect(notice("294-2", { state: "running", waiting: null }, { state: "paused" })).toBeNull();
    expect(notice("294-2", { state: "stopped" }, { state: "running", waiting: "away" })).toBeNull();
    expect(notice("294-2", BLOCKED, BLOCKED)).toBeNull();
  });

  it("shows it unless the setting is off", async () => {
    await notify("294-2", { state: "running", waiting: null }, { state: "finished" });
    expect(system.shown).toHaveLength(1);
    useAppSettings.setState({ notifyRuns: false });
    await notify("294-2", { state: "running", waiting: null }, BLOCKED);
    expect(system.shown).toHaveLength(1);
  });
});

describe("a notification the system fails to show", () => {
  it("is said in the log, never thrown", async () => {
    vi.resetModules();
    system.granted = true;
    system.failing = true;
    const errors = vi.spyOn(console, "error").mockImplementation(() => {});
    const fresh = await import("./run-notify.ts");
    const { useAppSettings: settings } = await import("@/shell/app-settings.ts");
    settings.setState({ notifyRuns: true });
    await expect(fresh.notify("294-2", undefined, { state: "finished" })).resolves.toBeUndefined();
    expect(errors).toHaveBeenCalled();
    errors.mockRestore();
    system.failing = false;
  });
});

describe("a system that does not let D3B notify", () => {
  it("is asked once, and nothing shows", async () => {
    vi.resetModules();
    system.granted = false;
    system.shown.length = 0;
    const fresh = await import("./run-notify.ts");
    const { useAppSettings: settings } = await import("@/shell/app-settings.ts");
    settings.setState({ notifyRuns: true });
    await fresh.notify("294-2", undefined, { state: "finished" });
    await fresh.notify("294-2", undefined, BLOCKED);
    expect([system.asked, system.shown.length]).toEqual([1, 0]);
  });
});
