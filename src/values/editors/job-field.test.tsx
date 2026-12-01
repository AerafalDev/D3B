import { act, cleanup, fireEvent, render, screen, within } from "@testing-library/react";
import i18next from "i18next";
import { afterEach, beforeAll, beforeEach, describe, expect, it, vi } from "vitest";

import type { Atlas_Serialize } from "@/bindings.ts";
import { initI18n } from "@/i18n/i18n.ts";

// The back end, faked: the atlas the field reads its professions from.
const backEnd = vi.hoisted(() => ({ atlas: vi.fn() }));
vi.mock("@/bindings.ts", () => ({ commands: { worldAtlas: backEnd.atlas } }));
vi.mock("@tauri-apps/api/core", () => ({ convertFileSrc: (path: string) => `asset://${path}` }));

const { JobField } = await import("./job-field.tsx");
const { useWorld } = await import("@/atlas/world-store.ts");

const ATLAS = {
  worlds: [],
  areas: [],
  resources: [],
  jobs: [
    {
      id: 2,
      name: { fr: "Bûcheron", en: "Lumberjack", de: "Lumberjack", es: "Lumberjack", pt: "Lumberjack" },
      icon: "data/icons/jobs/1.png",
    },
    { id: 28, name: { fr: "Paysan", en: "Farmer", de: "Farmer", es: "Farmer", pt: "Farmer" }, icon: null },
    { id: 24, name: { fr: "Mineur", en: "Miner", de: "Miner", es: "Miner", pt: "Miner" }, icon: null },
  ],
} as unknown as Atlas_Serialize;

async function shown(view: React.ReactElement) {
  render(view);
  // The atlas is read when the field mounts.
  await act(async () => {});
}

describe("a profession's field", () => {
  beforeAll(async () => {
    initI18n();
    await i18next.changeLanguage("fr");
  });
  beforeEach(() => {
    backEnd.atlas.mockReset().mockResolvedValue(ATLAS);
    useWorld.setState({ read: null, picked: null, world: 1, choosing: null });
  });
  afterEach(cleanup);

  it("says the profession chosen with its icon, or one the data lacks by its id, or that one is to choose", async () => {
    const { rerender } = render(<JobField value={2} onChange={() => {}} label="Métier" />);
    await act(async () => {});
    const field = () => screen.getByRole("combobox", { name: "Métier" });
    expect(field().textContent).toBe("Bûcheron");
    expect(field().querySelector("img")?.getAttribute("src")).toBe("asset://data/icons/jobs/1.png");
    rerender(<JobField value={99} onChange={() => {}} label="Métier" />);
    expect(field().textContent).toBe("Métier 99");
    rerender(<JobField value={null} onChange={() => {}} label="Métier" />);
    expect(field().textContent).toBe("À choisir");
  });

  it("lists the professions by name, searched without accents, and a choice or Enter takes one", async () => {
    const onChange = vi.fn();
    await shown(<JobField value={null} onChange={onChange} label="Métier" />);
    fireEvent.click(screen.getByRole("combobox", { name: "Métier" }));
    const items = () =>
      within(screen.getByRole("listbox"))
        .getAllByRole("option")
        .map((one) => one.textContent);
    expect(items()).toEqual(["Bûcheron", "Mineur", "Paysan"]);
    const search = screen.getByRole("combobox", { name: "Chercher un métier" });
    fireEvent.change(search, { target: { value: "bucher" } });
    expect(items()).toEqual(["Bûcheron"]);
    fireEvent.keyDown(search, { key: "Enter" });
    expect(onChange.mock.calls).toEqual([[2]]);
    expect(screen.queryByRole("listbox")).toBeNull();
    fireEvent.click(screen.getByRole("combobox", { name: "Métier" }));
    fireEvent.click(screen.getByRole("option", { name: "Paysan" }));
    expect(onChange.mock.calls[1]).toEqual([28]);
  });

  it("says why the list is empty without game data", async () => {
    backEnd.atlas.mockReset().mockRejectedValue({ kind: "noData", reason: "no folder" });
    await shown(<JobField value={null} onChange={() => {}} label="Métier" />);
    fireEvent.click(screen.getByRole("combobox", { name: "Métier" }));
    expect(screen.getByRole("listbox").textContent).toContain("Pas de données du jeu : no folder");
  });
});
