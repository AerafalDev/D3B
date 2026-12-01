import i18next from "i18next";
import { beforeAll, describe, expect, it } from "vitest";

import { initI18n } from "@/i18n/i18n.ts";
import { givenText } from "./given-text.ts";

describe("a text of D3B's blueprints", () => {
  beforeAll(async () => {
    initI18n();
    await i18next.changeLanguage("fr");
  });

  it("reads its blueprint's words, a block's setting the block's, and the file's English for none", () => {
    expect(givenText("hunt", "name", "Hunt")).toBe("Chasse");
    expect(givenText("hunt", "variables.zone.help", "x")).toBe("Où chasser.");
    expect(givenText("hunt", "variables.pods.name", "Bank at")).toBe("Banque à");
    expect(givenText("job-harvest", "variables.keep.help", "x")).toBe("Ce qui reste dans le sac à la banque.");
    expect(givenText("hunt", "variables.unknown.name", "Unknown")).toBe("Unknown");
  });
});
