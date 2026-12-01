import { useTranslation } from "react-i18next";

import { useNow } from "@/characters/played/played-time.ts";
import { cn } from "@/lib/utils.ts";
import { revealHistory } from "./history/history-store.ts";
import { useRunBlueprint } from "./naming/run-blueprint.ts";
import { useNodeSentence } from "./naming/run-node.ts";
import { useRuns } from "./run-store.ts";
import { type RunTone, runDetail, runLine } from "./run-text.ts";

const TONE: Record<RunTone, string> = {
  running: "text-success",
  waiting: "text-warning",
  blocked: "text-destructive",
  idle: "text-text-muted",
};

interface RunStatusLineProps {
  /** The character's key, `<server>-<id>`. */
  characterKey: string;
}

/**
 * What the character's run does, under its name in its tab (the owner's mock-ups of 2026-12-01): its state, then,
 * while it runs, the node at work by its sentence, since when, and until when at the latest it waits (B9). A click
 * shows its History in the panel (B9b).
 */
export function RunStatusLine({ characterKey }: RunStatusLineProps) {
  const { t, i18n } = useTranslation();
  const status = useRuns((store) => store.runs[characterKey]);
  const doing = status?.state === "running" ? (status.doing ?? null) : null;
  const own = useRuns((store) => store.blueprints[characterKey] ?? null);
  // The run's own copy while there is a run, which a choice changed meanwhile does not rename; the choice after Stop.
  const running = status === undefined || status.state === "stopped" ? null : (doing?.blueprint ?? own);
  const blueprint = useRunBlueprint(characterKey, running);
  const sentence = useNodeSentence(doing);
  // Each second while a node is at work, so that "for 45 s" counts.
  const now = useNow(doing === null ? 60_000 : 1_000);
  const line = runLine(status, blueprint, t);
  const detail = runDetail(doing, sentence, now, i18n.language, t);
  return (
    <div role="status" className="min-w-0 text-xs">
      {/* Named by what it does, not by the live line, which changes each second while a node is at work. */}
      <button
        type="button"
        aria-label={t("run.history.show")}
        title={t("run.history.show")}
        onClick={() => revealHistory(characterKey)}
        className="hover:bg-hover focus-visible:outline-focus -mx-1 block max-w-full min-w-0 rounded px-1 text-left focus-visible:outline-1"
      >
        <span className={cn("block truncate", TONE[line.tone])}>{line.text}</span>
        {detail !== null && <span className="text-text-muted block truncate">{detail}</span>}
      </button>
    </div>
  );
}
