import { useLibrary } from "@/blueprint/blueprints-store.ts";
import { blueprintName } from "@/blueprint/tab/open-blueprint.ts";
import { usePlayed } from "@/characters/played/played-store.ts";

/** The name of the blueprint `id` in the player's language, its id while the library does not list it; `null` for none. */
export function useBlueprintName(id: string | null): string | null {
  const blueprint = useLibrary((store) => (id === null ? undefined : store.blueprints.find((one) => one.id === id)));
  if (id === null) {
    return null;
  }
  return blueprint === undefined ? id : blueprintName(blueprint);
}

/**
 * The name of the blueprint the character `key`'s run works on: the run's own copy while it runs (B9), else the
 * blueprint the character runs now; `null` when it runs none.
 */
export function useRunBlueprint(key: string, running: string | null = null): string | null {
  const chosen = usePlayed((store) => store.played.find((one) => one.key === key)?.blueprint ?? null);
  return useBlueprintName(running ?? chosen);
}
