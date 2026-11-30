import type { IDockviewHeaderActionsProps } from "dockview-react";
import type { ComponentType } from "react";

import { CONTRIBUTED } from "../contributions.ts";

// The actions each editor has, by the name `openEditor` gives its component, as their areas contribute them.
const ACTIONS: Record<string, ComponentType<{ tab: string }>> = Object.fromEntries(
  Object.entries(CONTRIBUTED.editors).flatMap(([name, editor]) =>
    editor.actions === undefined ? [] : [[name, editor.actions]],
  ),
);

/**
 * VS Code's editor actions, at the right of a group's tabs: those of the editor its active tab holds (the owner,
 * 2026-11-14), none for an editor that has none.
 */
export function EditorActions({ activePanel }: IDockviewHeaderActionsProps) {
  const Actions = activePanel === undefined ? undefined : ACTIONS[activePanel.view.contentComponent];
  if (activePanel === undefined || Actions === undefined) {
    return null;
  }
  return (
    <div className="flex h-full items-center gap-0.5 pr-2">
      <Actions tab={activePanel.id} />
    </div>
  );
}
