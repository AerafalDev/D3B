import i18next from "i18next";
import { describe, expect, it } from "vitest";

import { initI18n, languages, localeFile, localeFolders, resources, systemLanguage } from "./i18n.ts";

function keys(value: unknown, prefix = ""): string[] {
  if (typeof value !== "object" || value === null) {
    return [prefix];
  }
  return Object.entries(value).flatMap(([key, child]) => keys(child, prefix ? `${prefix}.${key}` : key));
}

describe("locales", () => {
  it.each(languages.filter((language) => language !== "en"))(
    "give %s every key English has, and no other",
    (language) => {
      expect(keys(resources[language].translation).sort()).toEqual(keys(resources.en.translation).sort());
      expect(keys(resources[language].nodes).sort()).toEqual(keys(resources.en.nodes).sort());
    },
  );

  it("are the languages the interface lists, each a folder", () => {
    expect(localeFolders).toEqual([...languages].sort());
    expect(Object.keys(resources.en.translation).length, "English has its areas").toBeGreaterThan(0);
    expect(Object.keys(resources.en.nodes).length, "and its nodes' words").toBeGreaterThan(0);
  });
});

describe("common", () => {
  it("serves a key read at run time through the nesting of its label", async () => {
    initI18n();
    await i18next.changeLanguage("fr");
    expect(i18next.t("blueprint.type.zone")).toBe("Zone");
    expect(i18next.t("character.legend.npc")).toBe("PNJ");
  });
});

describe("localeFile", () => {
  it("reads a locale file's language and area from its path", () => {
    expect(localeFile("./locales/fr/blueprint.json")).toEqual({ language: "fr", area: "blueprint" });
  });

  it("refuses a path outside a language's folder", () => {
    expect(localeFile("./locales/blueprint.json")).toBeNull();
    expect(localeFile("./locales/fr/deep/blueprint.json")).toBeNull();
  });
});

describe("systemLanguage", () => {
  it("takes the first language the app speaks", () => {
    expect(systemLanguage(["ja-JP", "de-DE", "fr-FR", "en-US"])).toBe("de");
  });

  it("falls back to English", () => {
    expect(systemLanguage(["ja-JP"])).toBe("en");
    expect(systemLanguage([])).toBe("en");
  });
});
