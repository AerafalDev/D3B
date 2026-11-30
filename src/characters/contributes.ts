import type { Contributions } from "@/shell/contributions.ts";
import { CharactersView } from "./characters-view.tsx";
import { PlayedTab } from "./played/played-tab.tsx";
import { CharacterTab } from "./tab/character-tab.tsx";

/** A connected character's tab, a character played's tab, and the Characters view, first in the activity bar. */
export const contributes: Contributions = {
  editors: { character: { component: CharacterTab }, played: { component: PlayedTab } },
  sideViews: [{ id: "characters", order: 10, icon: "user", title: "characters.title", component: CharactersView }],
};
