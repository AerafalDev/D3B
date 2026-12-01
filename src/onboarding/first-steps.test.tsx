import { act, cleanup, render, screen } from "@testing-library/react";
import i18next from "i18next";
import { afterEach, beforeAll, beforeEach, describe, expect, it } from "vitest";

import type { PlayedCharacter_Serialize, RelayStatus_Serialize } from "@/bindings.ts";
import { usePlayed } from "@/characters/played/played-store.ts";
import { initI18n } from "@/i18n/i18n.ts";
import { useRelay } from "@/relay/relay-store.ts";
import { EditorWatermark } from "@/shell/parts/editor-watermark.tsx";
import { firstSteps } from "./first-steps-state.ts";

const relay = (state: RelayStatus_Serialize["state"], clientBuild: string | null): RelayStatus_Serialize => ({
  state,
  reason: null,
  clientBuild,
  gameConnections: 0,
  notUnderstood: 0,
  connections: [],
});

const character = (blueprint: string | null): PlayedCharacter_Serialize => ({
  key: "1-1",
  name: "Aldric",
  level: 42,
  breedName: null,
  head: null,
  sex: null,
  lastSeen: 1,
  place: null,
  blueprint,
  settings: {},
  dropped: [],
});

describe("the first steps", () => {
  beforeAll(async () => {
    initI18n();
    await i18next.changeLanguage("fr");
  });
  beforeEach(() => {
    useRelay.setState({ status: null });
    usePlayed.setState({ played: [] });
  });
  afterEach(cleanup);

  it("checks each step live from the relay and the characters played", () => {
    const done = (status: RelayStatus_Serialize | null, played: PlayedCharacter_Serialize[]) =>
      firstSteps(status, played).map((step) => step.done);
    expect(done(null, [])).toEqual([false, false, false, false]);
    expect(done(relay("failed", "3.7.14.18"), [])).toEqual([false, true, false, false]);
    expect(done(relay("ready", null), [character(null)])).toEqual([true, false, true, false]);
    expect(done(relay("ready", "3.7.14.18"), [character("hunt")])).toEqual([true, true, true, true]);
    // Where the relay is unsupported, its two steps do not apply, so the list can end.
    const unsupported = firstSteps(relay("unsupported", null), [character("hunt")]);
    expect(unsupported.map((step) => [step.id, step.done])).toEqual([
      ["character", true],
      ["blueprint", true],
    ]);
  });

  it("shows in the watermark in the shortcuts' place, ticking the done steps and saying how to do the next", () => {
    useRelay.setState({ status: relay("ready", "3.7.14.18") });
    render(<EditorWatermark />);
    const steps = screen.getByRole("region", { name: "Premiers pas" });
    expect(steps.closest("[data-welcome]")).not.toBeNull();
    expect(screen.getAllByRole("listitem").map((item) => item.textContent)).toEqual([
      "Le relais est prêt (fait)",
      "Dofus trouvé (fait)",
      "Un premier personnage vu (à faire)Lance Dofus après D3B et connecte-toi : chaque personnage joué apparaît dans Personnages.",
      // Only the next step says how.
      "Un blueprint choisi (à faire)",
    ]);
  });

  it("is gone once every step is done, the shortcuts back, and comes back when one falls back", () => {
    useRelay.setState({ status: relay("ready", "3.7.14.18") });
    usePlayed.setState({ played: [character("hunt")] });
    render(<EditorWatermark />);
    expect(screen.queryByRole("region", { name: "Premiers pas" })).toBeNull();
    expect(document.querySelector("[data-welcome]")).toBeNull();
    act(() => useRelay.setState({ status: relay("stopped", "3.7.14.18") }));
    expect(screen.getByRole("region", { name: "Premiers pas" })).toBeTruthy();
  });
});
