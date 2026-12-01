import { act, cleanup, fireEvent, render, screen } from "@testing-library/react";
import i18next from "i18next";
import { afterEach, beforeAll, beforeEach, describe, expect, it, vi } from "vitest";

import type { BlueprintSummary_Serialize, PlayedCharacter_Serialize } from "@/bindings.ts";
import { initI18n } from "@/i18n/i18n.ts";

// The back end, faked: what the gesture asks, in order.
const backEnd = vi.hoisted(() => ({ asked: [] as string[] }));
vi.mock("@/bindings.ts", () => ({
  commands: {
    setCharacterBlueprint: async (key: string, blueprint: string | null) => {
      backEnd.asked.push(`blueprint ${key} ${blueprint}`);
      return null;
    },
    playCharacter: async (key: string) => {
      backEnd.asked.push(`play ${key}`);
      return null;
    },
    stopCharacter: async (key: string) => {
      backEnd.asked.push(`stop ${key}`);
      return null;
    },
    pauseCharacter: async () => null,
  },
  events: {},
}));
const toasts = vi.hoisted(() => ({ said: [] as string[] }));
vi.mock("sonner", () => ({
  toast: Object.assign((text: string) => toasts.said.push(text), { error: (text: string) => toasts.said.push(text) }),
}));

const { PlayOn } = await import("./play-on.tsx");
const { usePlayed } = await import("@/characters/played/played-store.ts");
const { useCharacters } = await import("@/characters/character-store.ts");
const { useLibrary } = await import("@/blueprint/blueprints-store.ts");
const { useRuns } = await import("@/run/run-store.ts");

const blueprint = (id: string, name: string, problems = 0): BlueprintSummary_Serialize => ({
  id,
  name,
  description: "",
  given: false,
  version: 1,
  basedOn: null,
  problems,
  variables: [],
});
const HUNT = blueprint("hunt-mine", "Ma chasse");
const HARVEST = blueprint("harvest-mine", "Ma récolte");

const character = (key: string, name: string, runs: string | null): PlayedCharacter_Serialize => ({
  key,
  name,
  level: 42,
  breedName: null,
  head: null,
  sex: null,
  lastSeen: 1,
  place: null,
  blueprint: runs,
  settings: {},
  dropped: [],
});

/** Opens the menu as a press of the mouse does: Radix opens it on pointer down. */
function open() {
  fireEvent.pointerDown(screen.getByRole("button", { name: /Jouer sur/ }), { button: 0, ctrlKey: false });
}

describe("« Jouer sur… » in a blueprint's header", () => {
  beforeAll(async () => {
    initI18n();
    await i18next.changeLanguage("fr");
  });
  beforeEach(() => {
    backEnd.asked = [];
    toasts.said = [];
    useLibrary.setState({ blueprints: [HUNT, HARVEST] });
    usePlayed.setState({
      played: [
        character("1-1", "Brume", null),
        character("2-2", "Aldric", "harvest-mine"),
        character("3-3", "Cèdre", null),
      ],
    });
    // Aldric and Brume in the game, Cèdre's client closed.
    useCharacters.setState({ views: { 7: { key: "2-2" }, 8: { key: "1-1" } } as never });
    useRuns.setState({ runs: { "2-2": { state: "running", waiting: null, doing: null } } });
  });
  afterEach(cleanup);

  it("lists the characters in the game first with what they run, the others greyed", () => {
    render(<PlayOn blueprint={HUNT} />);
    open();
    const items = screen.getAllByRole("menuitem");
    expect(items.map((item) => item.textContent)).toEqual([
      "Brumeniv. 42Aucun blueprint",
      "Aldricniv. 42lance Ma récolte",
      "Cèdreniv. 42hors ligne",
    ]);
    expect(items.map((item) => item.getAttribute("aria-disabled"))).toEqual([null, null, "true"]);
  });

  it("plays the blueprint on a character free, switching it to it first", async () => {
    render(<PlayOn blueprint={HUNT} />);
    open();
    await act(async () => fireEvent.click(screen.getByRole("menuitem", { name: /Brume/ })));
    expect(backEnd.asked).toEqual(["blueprint 1-1 hunt-mine", "play 1-1"]);
    expect(toasts.said).toEqual([]);
  });

  it("stops a run under way, switches, plays, and says so", async () => {
    render(<PlayOn blueprint={HUNT} />);
    open();
    await act(async () => fireEvent.click(screen.getByRole("menuitem", { name: /Aldric/ })));
    expect(backEnd.asked).toEqual(["stop 2-2", "blueprint 2-2 hunt-mine", "play 2-2"]);
    expect(toasts.said).toEqual(["Aldric arrête Ma récolte et lance Ma chasse."]);
  });

  it("does nothing for a blueprint with problems, and says why", () => {
    render(<PlayOn blueprint={blueprint("broken", "Cassé", 2)} />);
    const button = screen.getByRole("button", { name: /Jouer sur/ });
    expect(button.hasAttribute("disabled")).toBe(true);
    expect(button.getAttribute("title")).toBe("2 problèmes à corriger d'abord");
    open();
    expect(screen.queryByRole("menuitem")).toBeNull();
  });
});
