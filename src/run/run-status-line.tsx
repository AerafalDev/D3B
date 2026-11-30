import { useTranslation } from "react-i18next";

import { cn } from "@/lib/utils.ts";
import { useRunBlueprint } from "./run-blueprint.ts";
import { useRuns } from "./run-store.ts";
import { type RunTone, runLine } from "./run-text.ts";

const TONE: Record<RunTone, string> = {
  running: "text-[#3fb950]",
  waiting: "text-[#d29922]",
  blocked: "text-[#f85149]",
  idle: "text-text-muted",
};

interface RunStatusLineProps {
  /** The character's key, `<server>-<id>`. */
  characterKey: string;
}

/** What the character's run does, under its name in its tab (the owner's mock-up of 2026-12-01, variant A). */
export function RunStatusLine({ characterKey }: RunStatusLineProps) {
  const { t } = useTranslation();
  const status = useRuns((store) => store.runs[characterKey]);
  const blueprint = useRunBlueprint(characterKey);
  const line = runLine(status, blueprint, t);
  return (
    <p role="status" className={cn("truncate text-xs", TONE[line.tone])}>
      {line.text}
    </p>
  );
}
