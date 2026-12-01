import { useEffect } from "react";

import { useHistory } from "./history/history-store.ts";
import { useRuns } from "./run-store.ts";

/**
 * Mounted beside the shell: hears each character's run from the start, so a tab opened later shows it, and the entries
 * added to the Histories shown.
 */
export function RunFollow() {
  const follow = useRuns((store) => store.follow);
  const followHistory = useHistory((store) => store.follow);
  useEffect(() => follow(), [follow]);
  useEffect(() => followHistory(), [followHistory]);
  return null;
}
