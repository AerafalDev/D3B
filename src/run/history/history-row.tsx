import { useTranslation } from "react-i18next";

import type { HistoryEntry } from "@/bindings.ts";
import { cn } from "@/lib/utils.ts";
import { useBlueprintName } from "../naming/run-blueprint.ts";
import { useNodeSentence } from "../naming/run-node.ts";
import { type RunTone, runLine } from "../run-text.ts";

const TONE: Record<RunTone, string> = {
  running: "text-success",
  waiting: "text-warning",
  blocked: "text-destructive",
  idle: "text-text-muted",
};

function RunRow({ entry }: { entry: Extract<HistoryEntry, { kind: "run" }> }) {
  const { t } = useTranslation();
  const blueprint = useBlueprintName(entry.blueprint ?? null);
  const doing = entry.status.state === "running" ? (entry.status.doing ?? null) : null;
  const sentence = useNodeSentence(doing);
  const line = runLine(entry.status, blueprint, t);
  return (
    <>
      <span className={cn("shrink-0", TONE[line.tone])}>{line.text}</span>
      {doing !== null && <span className="text-text-muted truncate">{sentence ?? doing.node}</span>}
    </>
  );
}

/**
 * One entry of a character's History (B9b, the owner, 2026-12-01): its time, then what the run became, coloured as its
 * status line, and the node it went to; or the text a Notify node told.
 */
export function HistoryRow({ entry }: { entry: HistoryEntry }) {
  const { i18n } = useTranslation();
  const time = new Intl.DateTimeFormat(i18n.language, { hour: "2-digit", minute: "2-digit", second: "2-digit" });
  return (
    <li className="flex min-w-0 gap-3 px-3 py-0.5 text-xs">
      <time className="text-text-muted shrink-0 tabular-nums">{time.format(entry.at ?? 0)}</time>
      {entry.kind === "run" ? <RunRow entry={entry} /> : <span className="min-w-0 break-words">{entry.text}</span>}
    </li>
  );
}
