import i18next from "i18next";
import { initReactI18next } from "react-i18next";

/**
 * The languages of the interface; English is the reference every other locale is checked against. Each has its folder
 * `locales/<language>/`, with the same files as English's: adding a language is adding its folder and its tag here.
 */
export const languages = ["en", "fr", "de", "es", "pt"] as const;
export type Language = (typeof languages)[number];

type Words = Record<string, unknown>;

/**
 * Every locale file, by its path: `locales/<language>/<area>.json`. One file per area of the interface, so that work
 * on one area never writes another's words. `<area>.json` holds the words under the key `<area>` (`blueprint.json`'s
 * are `t("blueprint.…")`), but for `nodes.json`, the nodes' own namespace read by `nodeWord`.
 */
const files = import.meta.glob<Words>("./locales/*/*.json", { eager: true, import: "default" });

/** The language and area a locale file's path names, or `null` for a path outside `locales/<language>/<area>.json`. */
export function localeFile(path: string): { language: string; area: string } | null {
  const match = /^\.\/locales\/([^/]+)\/([^/]+)\.json$/.exec(path);
  const [, language, area] = match ?? [];
  return language === undefined || area === undefined ? null : { language, area };
}

function wordsOf(language: Language): { translation: Words; nodes: Words } {
  const translation: Words = {};
  let nodes: Words = {};
  for (const [path, words] of Object.entries(files)) {
    const file = localeFile(path);
    if (file?.language !== language) {
      continue;
    }
    if (file.area === "nodes") {
      nodes = words;
    } else {
      translation[file.area] = words;
    }
  }
  return { translation, nodes };
}

/** Each language's words: the app's, typed (`i18next.d.ts`), and the nodes' (`nodes`), read by `nodeWord`. */
// The entries are built from `languages` itself, so every language has its key.
export const resources = Object.fromEntries(languages.map((language) => [language, wordsOf(language)])) as Record<
  Language,
  { translation: Words; nodes: Words }
>;

/** The languages that have a folder under `locales/`, which `languages` must list. */
export const localeFolders = [
  ...new Set(Object.keys(files).flatMap((path) => localeFile(path)?.language ?? [])),
].sort();

/** The system's language when the app speaks it, English otherwise. */
export function systemLanguage(tags: readonly string[]): Language {
  for (const tag of tags) {
    const base = tag.split("-")[0]?.toLowerCase();
    const match = languages.find((language) => language === base);
    if (match !== undefined) {
      return match;
    }
  }
  return "en";
}

export function initI18n(): typeof i18next {
  i18next.use(initReactI18next).init({
    resources,
    lng: systemLanguage(navigator.languages),
    fallbackLng: "en",
    interpolation: { escapeValue: false },
  });
  return i18next;
}
