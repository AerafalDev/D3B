import { clearMocks } from "@tauri-apps/api/mocks";
import { cleanup, render, screen } from "@testing-library/react";
import i18next from "i18next";
import { afterEach, beforeAll, describe, expect, it } from "vitest";

import { TooltipProvider } from "@/components/ui/tooltip.tsx";
import { initI18n } from "@/i18n/i18n.ts";
import { FakeHostItem } from "./fake-host-item.tsx";

describe("the fake host's label", () => {
  beforeAll(async () => {
    initI18n();
    await i18next.changeLanguage("fr");
  });
  afterEach(() => {
    cleanup();
    clearMocks();
  });

  it("says nothing off the fake host, and « Faux hôte » on it", async () => {
    const { container } = render(<FakeHostItem />);
    expect(container.textContent).toBe("");
    cleanup();
    const { installFakeHost } = await import("./fake-host.ts");
    installFakeHost();
    render(
      <TooltipProvider>
        <FakeHostItem />
      </TooltipProvider>,
    );
    expect(screen.getByText("Faux hôte")).toBeTruthy();
  });
});
