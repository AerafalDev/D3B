import { useTranslation } from "react-i18next";

import { useNow } from "@/characters/played/played-time.ts";
import { cn } from "@/lib/utils.ts";
import { useRunBlueprint } from "./naming/run-blueprint.ts";
import { useNodeSentence } from "./naming/run-node.ts";
import { useRuns } from "./run-store.ts";
import { type RunTone, runDetail, runLine } from "./run-text.ts";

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

/**
 * What the character's run does, under its name in its tab (the owner's mock-ups of 2026-12-01): its state, then,
 * while it runs, the node at work by its sentence, since when, and until when at the latest it waits (B9).
 */
export function RunStatusLine({ characterKey }: RunStatusLineProps) {
  const { t, i18n } = useTranslation();
  const status = useRuns((store) => store.runs[characterKey]);
  const doing = status?.state === "running" ? (status.doing ?? null) : null;
  const blueprint = useRunBlueprint(characterKey, doing?.blueprint ?? null);
  const sentence = useNodeSentence(doing);
  // Each second while a node is at work, so that "for 45 s" counts.
  const now = useNow(doing === null ? 60_000 : 1_000);
  const line = runLine(status, blueprint, t);
  const detail = runDetail(doing, sentence, now, i18n.language, t);
  return (
    <div role="status" className="min-w-0 text-xs">
      <p className={cn("truncate", TONE[line.tone])}>{line.text}</p>
      {detail !== null && <p className="text-text-muted truncate">{detail}</p>}
    </div>
  );
}
