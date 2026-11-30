import { useLibrary } from "@/blueprint/blueprints-store.ts";
import { blueprintName } from "@/blueprint/tab/open-blueprint.ts";
import { usePlayed } from "@/characters/played/played-store.ts";

/** The name of the blueprint the character `key` runs, in the player's language; `null` when it runs none. */
export function useRunBlueprint(key: string): string | null {
  const id = usePlayed((store) => store.played.find((one) => one.key === key)?.blueprint ?? null);
  const blueprint = useLibrary((store) => (id === null ? undefined : store.blueprints.find((one) => one.id === id)));
  if (id === null) {
    return null;
  }
  // A blueprint the library does not list (yet) is named by its id.
  return blueprint === undefined ? id : blueprintName(blueprint);
}
