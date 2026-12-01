import { useEditors } from "@/shell/parts/editor-store.ts";
import { useTabCharacter } from "../run-key.ts";
import { useHistory } from "./history-store.ts";

/**
 * The character whose History the view shows (the owner, 2026-12-01): the one picked while its tab stays active, else
 * the active tab's; `null` when the active tab shows no character and none is picked.
 */
export function useHistoryCharacter(): string | null {
  const active = useEditors((store) => store.active);
  const ofTab = useTabCharacter(active ?? "");
  const picked = useHistory((store) => store.picked);
  return picked !== null && picked.tab === active ? picked.key : ofTab;
}
