import { cleanup, fireEvent, render, screen } from "@testing-library/react";
import i18next from "i18next";
import { afterEach, beforeAll, beforeEach, describe, expect, it, vi } from "vitest";

import { initI18n } from "@/i18n/i18n.ts";

vi.mock("@/bindings.ts", () => ({ commands: {}, events: {} }));

const { HistoryHeader } = await import("./history-header.tsx");
const { useHistory } = await import("./history-store.ts");
const { usePlayed } = await import("@/characters/played/played-store.ts");
const { useEditors } = await import("@/shell/parts/editor-store.ts");

describe("the History's header", () => {
  beforeAll(async () => {
    initI18n();
    await i18next.changeLanguage("en");
  });
  beforeEach(() => {
    useHistory.setState({ histories: {}, picked: null });
    useEditors.setState({ active: "played:294-2" });
  });
  afterEach(cleanup);

  it("shows the active tab's character, and picks another for that tab", () => {
    usePlayed.setState({
      played: [{ key: "294-2", name: "Kalyx" } as never, { key: "294-9", name: "Orane" } as never],
    });
    render(<HistoryHeader />);
    const trigger = screen.getByRole("combobox", { name: "Character shown" });
    expect(trigger.textContent).toBe("Kalyx");
    fireEvent.click(trigger);
    fireEvent.click(screen.getByRole("option", { name: "Orane" }));
    expect(useHistory.getState().picked).toEqual({ key: "294-9", tab: "played:294-2" });
  });

  it("offers nothing when no character was ever played", () => {
    usePlayed.setState({ played: [] });
    render(<HistoryHeader />);
    expect(screen.queryByRole("combobox")).toBeNull();
  });
});
