import { act, cleanup, fireEvent, render, screen } from "@testing-library/react";
import i18next from "i18next";
import { afterEach, beforeAll, beforeEach, describe, expect, it, vi } from "vitest";

import { initI18n } from "@/i18n/i18n.ts";

// The back end, faked: the items it finds by name, and those it gives back by id.
const backEnd = vi.hoisted(() => ({ findItems: vi.fn() }));
vi.mock("@/bindings.ts", () => ({ commands: { findItems: backEnd.findItems } }));
vi.mock("@tauri-apps/api/core", () => ({ convertFileSrc: (path: string) => `asset://${path}` }));

const { ItemField } = await import("./item-field.tsx");

const wheat = {
  id: 289,
  name: { fr: "Blé", en: "Wheat", de: "Wheat", es: "Wheat", pt: "Wheat" },
  level: 1,
  kind: { fr: "Céréale", en: "Cereal", de: "Cereal", es: "Cereal", pt: "Cereal" },
  icon: "data/icons/42011.png",
};
const seed = {
  ...wheat,
  id: 400,
  name: { fr: "Graine de blé", en: "Wheat seed", de: "Wheat seed", es: "Wheat seed", pt: "Wheat seed" },
  level: 5,
  icon: null,
};

describe("an item's field", () => {
  beforeAll(async () => {
    initI18n();
    await i18next.changeLanguage("fr");
  });

  beforeEach(() => {
    vi.useFakeTimers();
    backEnd.findItems.mockImplementation(async (query: string, ids: number[]) =>
      ids.length > 0 ? [wheat, seed].filter((item) => ids.includes(item.id)) : query === "ble" ? [wheat, seed] : [],
    );
  });

  afterEach(() => {
    cleanup();
    vi.useRealTimers();
    backEnd.findItems.mockReset();
  });

  const search = () => screen.getByRole("combobox", { name: "Objet : chercher un objet" });
  const searched = async (query: string) => {
    const onChange = vi.fn(async () => true);
    render(<ItemField value={null} onChange={onChange} label="Objet" />);
    fireEvent.click(screen.getByRole("combobox", { name: "Objet" }));
    fireEvent.change(search(), { target: { value: query } });
    await act(async () => {
      await vi.advanceTimersByTimeAsync(200);
    });
    return onChange;
  };

  it("finds items by name with their icon, type and level, and a click chooses one and closes the list", async () => {
    const onChange = await searched("ble");
    expect(screen.getByText("Céréale · niv. 5")).toBeTruthy();
    expect(document.querySelectorAll("[role=option] img")).toHaveLength(1);
    fireEvent.click(screen.getByRole("option", { name: /Graine de blé/ }));
    expect(onChange).toHaveBeenLastCalledWith("400");
    expect(screen.queryByRole("listbox")).toBeNull();
  });

  it("chooses the first found by Enter, and nothing when none is found", async () => {
    const onChange = await searched("ble");
    fireEvent.keyDown(search(), { key: "Enter" });
    expect(onChange).toHaveBeenLastCalledWith("289");
    cleanup();
    const none = await searched("épée");
    fireEvent.keyDown(search(), { key: "Enter" });
    expect(none).not.toHaveBeenCalled();
  });

  it("asks nothing within the pause, and Enter never takes an earlier search's first", async () => {
    const onChange = await searched("ble");
    backEnd.findItems.mockClear();
    fireEvent.change(search(), { target: { value: "bois" } });
    await act(async () => {
      await vi.advanceTimersByTimeAsync(100);
    });
    expect(backEnd.findItems).not.toHaveBeenCalled();
    fireEvent.keyDown(search(), { key: "Enter" });
    expect(onChange).not.toHaveBeenCalled();
  });

  it("says when nothing is found, and Escape closes the list and forgets the search", async () => {
    await searched("épée");
    expect(screen.getByRole("listbox").textContent).toContain("Aucun objet trouvé");
    fireEvent.keyDown(search(), { key: "Escape" });
    expect(screen.queryByRole("listbox")).toBeNull();
    fireEvent.click(screen.getByRole("combobox", { name: "Objet" }));
    expect((search() as HTMLInputElement).value).toBe("");
  });

  it("shows the item saved before when a choice is refused", async () => {
    const onChange = vi.fn(async () => false);
    render(<ItemField value="289" onChange={onChange} label="Objet" />);
    await act(async () => {
      await vi.advanceTimersByTimeAsync(0);
    });
    fireEvent.click(screen.getByRole("combobox", { name: "Objet" }));
    fireEvent.change(search(), { target: { value: "ble" } });
    await act(async () => {
      await vi.advanceTimersByTimeAsync(200);
    });
    fireEvent.click(screen.getByRole("option", { name: /Graine de blé/ }));
    await act(async () => {
      await vi.advanceTimersByTimeAsync(0);
    });
    expect(screen.getByRole("combobox", { name: "Objet" }).textContent).toBe("Blé · niv. 1");
  });

  it("shows the item chosen by its icon, name and level, else by its id without the data, or that one is to choose", async () => {
    render(<ItemField value="289" onChange={vi.fn()} label="Objet" />);
    await act(async () => {
      await vi.advanceTimersByTimeAsync(0);
    });
    const field = () => screen.getByRole("combobox", { name: "Objet" });
    expect(field().textContent).toBe("Blé · niv. 1");
    expect(field().querySelector("img")?.getAttribute("src")).toBe("asset://data/icons/42011.png");
    cleanup();
    backEnd.findItems.mockRejectedValue({ kind: "noData", reason: "no data" });
    render(<ItemField value="289" onChange={vi.fn()} label="Objet" />);
    await act(async () => {
      await vi.advanceTimersByTimeAsync(0);
    });
    expect(field().textContent).toBe("Objet 289");
    cleanup();
    render(<ItemField value={null} onChange={vi.fn()} label="Objet" />);
    expect(field().textContent).toBe("À choisir");
  });
});
