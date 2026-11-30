import type { Names, Place } from "@/bindings.ts";
import { systemLanguage } from "@/i18n/i18n.ts";

/**
 * A name in the interface's language, English for a language the app does not speak. The game data names in every
 * language the interface lists: one added to `languages` without its names in `Names` is a type error here.
 */
export function named(names: Names | null | undefined, language: string): string | null {
  if (names == null) {
    return null;
  }
  return names[systemLanguage([language])];
}

/** Where a character is, as its row says it: its coordinates, then its sub-area. */
export function placeName(place: Place | null | undefined, language: string): string | null {
  const at = place?.at;
  if (at == null) {
    return null;
  }
  const subArea = named(place?.subArea, language);
  return subArea === null ? `${at.x}, ${at.y}` : `${at.x}, ${at.y} · ${subArea}`;
}

/** The avatar's letters: the name's first two, the second in lower case. */
export function initials(name: string): string {
  const letters = [...name.replace(/[^\p{L}\p{N}]/gu, "")];
  return `${(letters[0] ?? "?").toUpperCase()}${(letters[1] ?? "").toLowerCase()}`;
}
