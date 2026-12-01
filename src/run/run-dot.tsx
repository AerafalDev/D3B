import { useTranslation } from "react-i18next";

import { cn } from "@/lib/utils.ts";
import { useRunBlueprint } from "./naming/run-blueprint.ts";
import { useRuns } from "./run-store.ts";
import { type RunTone, runLine } from "./run-text.ts";

const TONE: Record<RunTone, string> = {
  running: "bg-[#3fb950]",
  waiting: "bg-[#d29922]",
  blocked: "bg-[#f85149]",
  idle: "",
};

interface RunDotProps {
  characterKey: string;
}

/**
 * The run's mark beside a character's name in the Characters view (the owner, 2026-12-01): green running, amber
 * waiting, red blocked; none when it is not running. Its title says the run's line.
 */
export function RunDot({ characterKey }: RunDotProps) {
  const { t } = useTranslation();
  const status = useRuns((store) => store.runs[characterKey]);
  const blueprint = useRunBlueprint(characterKey);
  const line = runLine(status, blueprint, t);
  if (line.tone === "idle") {
    return null;
  }
  return (
    <span
      role="img"
      aria-label={line.text}
      title={line.text}
      className={cn("ml-1.5 inline-block size-1.5 rounded-full align-middle", TONE[line.tone])}
    />
  );
}
