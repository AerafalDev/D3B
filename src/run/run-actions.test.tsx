import { cleanup, fireEvent, render, screen } from "@testing-library/react";
import i18next from "i18next";
import { afterEach, beforeAll, beforeEach, describe, expect, it, vi } from "vitest";

import { TooltipProvider } from "@/components/ui/tooltip.tsx";
import { initI18n } from "@/i18n/i18n.ts";

const backEnd = vi.hoisted(() => ({ play: vi.fn(), pause: vi.fn(), stop: vi.fn() }));
vi.mock("@/bindings.ts", () => ({
  commands: { playCharacter: backEnd.play, pauseCharacter: backEnd.pause, stopCharacter: backEnd.stop },
  events: {},
}));
vi.mock("sonner", () => ({ toast: { error: () => {} } }));

const { RunActions } = await import("./run-actions.tsx");
const { usePlayed } = await import("@/characters/played/played-store.ts");
const { useCharacters } = await import("@/characters/character-store.ts");

function kalyx(blueprint: string | null) {
  return {
    key: "294-2",
    name: "Kalyx",
    level: 54,
    breedName: null,
    head: null,
    sex: null,
    lastSeen: 0,
    place: null,
    blueprint,
    settings: {},
    dropped: [],
  };
}

function actions(tab: string) {
  return render(
    <TooltipProvider>
      <RunActions tab={tab} />
    </TooltipProvider>,
  );
}

describe("Play, Pause and Stop on a character's tab", () => {
  beforeAll(async () => {
    initI18n();
    await i18next.changeLanguage("en");
  });
  beforeEach(() => {
    for (const command of [backEnd.play, backEnd.pause, backEnd.stop]) {
      command.mockReset().mockResolvedValue(null);
    }
    useCharacters.setState({ views: {} });
  });
  afterEach(cleanup);

  it("tells the character's run each command from a played character's tab", () => {
    usePlayed.setState({ played: [kalyx("automatic-harvest")] });
    actions("played:294-2");
    fireEvent.click(screen.getByRole("button", { name: "Play" }));
    fireEvent.click(screen.getByRole("button", { name: "Pause" }));
    fireEvent.click(screen.getByRole("button", { name: "Stop" }));
    expect([backEnd.play, backEnd.pause, backEnd.stop].map((command) => command.mock.calls)).toEqual([
      [["294-2"]],
      [["294-2"]],
      [["294-2"]],
    ]);
  });

  it("finds the character of a connection's tab by its view's key", () => {
    usePlayed.setState({ played: [kalyx("automatic-harvest")] });
    useCharacters.setState({ views: { 3: { key: "294-2" } as never } });
    actions("character:3");
    fireEvent.click(screen.getByRole("button", { name: "Play" }));
    expect(backEnd.play).toHaveBeenCalledWith("294-2");
  });

  it("asks for a blueprint and plays nothing when none is chosen", () => {
    usePlayed.setState({ played: [kalyx(null)] });
    actions("played:294-2");
    fireEvent.click(screen.getByRole("button", { name: "Choose a blueprint to play" }));
    expect(backEnd.play).not.toHaveBeenCalled();
  });

  it("shows nothing for a character not known yet", () => {
    usePlayed.setState({ played: [] });
    actions("character:3");
    expect(screen.queryByRole("button")).toBeNull();
  });
});
