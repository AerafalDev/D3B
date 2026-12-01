import { cleanup, fireEvent, render, screen, within } from "@testing-library/react";
import i18next from "i18next";
import { useState } from "react";
import { afterEach, beforeAll, describe, expect, it, vi } from "vitest";

import { initI18n } from "@/i18n/i18n.ts";
import { Picker } from "./picker.tsx";
import type { PickerGroup } from "./picker-search.tsx";

/** A picker over `count` monsters, filtered by name as a caller does, and what it chose. */
function Monsters({ count, onChosen, empty }: { count: number; onChosen: (id: number) => void; empty?: boolean }) {
  const [query, setQuery] = useState("");
  const all = Array.from({ length: count }, (_, id) => ({ id, name: `Monstre ${id}` }));
  const groups: PickerGroup[] = [
    {
      key: "all",
      heading: "Tous les monstres",
      empty: <p>Aucun monstre ici</p>,
      options: empty
        ? []
        : all
            .filter((monster) => monster.name.includes(query))
            .map((monster) => ({
              key: String(monster.id),
              label: monster.name,
              detail: `niv. ${monster.id}`,
              onSelect: () => onChosen(monster.id),
            })),
    },
  ];
  return (
    <Picker
      label="Monstre"
      chosen="À choisir"
      search="Chercher un monstre"
      query={query}
      onQuery={setQuery}
      groups={groups}
      notice={query === "zzz" ? "Rien ne correspond" : undefined}
      aside={<button type="button">À côté</button>}
    />
  );
}

describe("the one picker", () => {
  beforeAll(async () => {
    initI18n();
    await i18next.changeLanguage("fr");
  });
  afterEach(cleanup);

  it("says the choice closed, and opens under the field a list in groups, with each line's detail and the keys", () => {
    render(<Monsters count={3} onChosen={() => {}} />);
    const field = screen.getByRole("combobox", { name: "Monstre" });
    expect(field.textContent).toBe("À choisir");
    expect(screen.getByRole("button", { name: "À côté" })).toBeTruthy();
    fireEvent.click(field);
    const list = screen.getByRole("listbox");
    expect([...list.querySelectorAll("[cmdk-group-heading]")].map((one) => one.textContent)).toEqual([
      "Tous les monstres",
    ]);
    expect(
      within(list)
        .getAllByRole("option")
        .map((one) => one.textContent),
    ).toEqual(["Monstre 0niv. 0", "Monstre 1niv. 1", "Monstre 2niv. 2"]);
    expect(screen.getByText("↑ ↓ Entrée · Échap")).toBeTruthy();
  });

  it("holds every line of a long list in one list that scrolls, as main's picker did not past fifteen (#468)", () => {
    render(<Monsters count={500} onChosen={() => {}} />);
    fireEvent.click(screen.getByRole("combobox", { name: "Monstre" }));
    const list = screen.getByRole("listbox");
    expect(within(list).getAllByRole("option")).toHaveLength(500);
    expect(list.className).toContain("max-h-75");
    expect(list.className).toContain("overflow-y-auto");
  });

  it("chooses by a click or by Enter, closes, and forgets the search", () => {
    const onChosen = vi.fn();
    render(<Monsters count={20} onChosen={onChosen} />);
    fireEvent.click(screen.getByRole("combobox", { name: "Monstre" }));
    fireEvent.click(screen.getByRole("option", { name: /Monstre 7/ }));
    expect(onChosen.mock.calls).toEqual([[7]]);
    expect(screen.queryByRole("listbox")).toBeNull();
    fireEvent.click(screen.getByRole("combobox", { name: "Monstre" }));
    const search = screen.getByRole("combobox", { name: "Chercher un monstre" }) as HTMLInputElement;
    expect(search.value).toBe("");
    fireEvent.change(search, { target: { value: "Monstre 1" } });
    fireEvent.keyDown(search, { key: "ArrowDown" });
    fireEvent.keyDown(search, { key: "Enter" });
    expect(onChosen.mock.calls[1]).toEqual([10]);
  });

  it("says a group's emptiness and the caller's notice", () => {
    render(<Monsters count={0} onChosen={() => {}} empty />);
    fireEvent.click(screen.getByRole("combobox", { name: "Monstre" }));
    expect(screen.getByRole("listbox").textContent).toContain("Aucun monstre ici");
    fireEvent.change(screen.getByRole("combobox", { name: "Chercher un monstre" }), { target: { value: "zzz" } });
    expect(screen.getByRole("listbox").textContent).toContain("Rien ne correspond");
  });
});
