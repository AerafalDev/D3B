import type { RelayStatus } from "@/bindings.ts";
import type { PlayedCharacter } from "@/characters/played/played-store.ts";

/** A first step, by its id: its words are `onboarding.steps.<id>`. */
export type StepId = "relay" | "client" | "character" | "blueprint";

/** A first step and whether it is done now. */
export interface Step {
  id: StepId;
  done: boolean;
}

/**
 * The first steps as they stand (E8, the owner, 2026-12-01), each checked live from what the app knows, nothing saved:
 * the relay ready, the client found by its build, a first character seen, a blueprint chosen for one. Where the relay
 * is unsupported (macOS and Linux for now), its two steps do not apply and are left out, so the list can end.
 */
export function firstSteps(relay: RelayStatus | null, played: readonly PlayedCharacter[]): Step[] {
  const relayed: Step[] =
    relay?.state === "unsupported"
      ? []
      : [
          { id: "relay", done: relay?.state === "ready" },
          { id: "client", done: relay?.clientBuild != null },
        ];
  return [
    ...relayed,
    { id: "character", done: played.length > 0 },
    { id: "blueprint", done: played.some((character) => character.blueprint !== null) },
  ];
}
