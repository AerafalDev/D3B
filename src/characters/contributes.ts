import { RunActions } from "@/run/run-actions.tsx";
import type { Contributions } from "@/shell/contributions.ts";
import { CharactersView } from "./characters-view.tsx";
import { PlayedTab } from "./played/played-tab.tsx";
import { CharacterTab } from "./tab/character-tab.tsx";

/** A connected character's tab, a character played's tab, and the Characters view, first in the activity bar. */
export const contributes: Contributions = {
  editors: {
    character: { component: CharacterTab, actions: RunActions },
    played: { component: PlayedTab, actions: RunActions },
  },
  sideViews: [{ id: "characters", order: 10, icon: "user", title: "characters.title", component: CharactersView }],
};
