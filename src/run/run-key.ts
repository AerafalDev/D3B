import { useCharacters } from "@/characters/character-store.ts";
import { characterOf } from "@/characters/characters-view.tsx";

const PLAYED = "played:";

/** The key of the character a tab shows, `<server>-<id>`: a connection's once its character is known, or a played one's. */
export function useTabCharacter(tab: string): string | null {
  const connection = characterOf(tab);
  const live = useCharacters((store) => (connection === null ? null : (store.views[connection]?.key ?? null)));
  if (connection !== null) {
    return live;
  }
  return tab.startsWith(PLAYED) ? tab.slice(PLAYED.length) : null;
}
