import { useEffect } from "react";

import { useRuns } from "./run-store.ts";

/** Mounted beside the shell: hears each character's run from the start, so a tab opened later shows it. */
export function RunFollow() {
  const follow = useRuns((store) => store.follow);
  useEffect(() => follow(), [follow]);
  return null;
}
