import type { TFunction } from "i18next";

import type { BlockReason, RunStatus } from "@/bindings.ts";

/** How a run's line is coloured: green running, amber waiting, red blocked, grey otherwise. */
export type RunTone = "running" | "waiting" | "blocked" | "idle";

/** The line of a character's run, and its tone. */
export interface RunLine {
  text: string;
  tone: RunTone;
}

/** Why a run blocked, in the player's words; an action's reason id it does not know is said as it came. */
function blocked(reason: BlockReason, t: TFunction): string {
  switch (reason.kind) {
    case "failed":
      return reason.reason === "no_progress_for_15_min" ? t("run.reason.noProgress") : reason.reason;
    case "said":
    case "fault":
      return reason.reason;
    default:
      return t(`run.reason.${reason.kind}`);
  }
}

/**
 * The line under a character's name (the owner's mock-up of 2026-12-01, variant A): what its run does, `status` as
 * last told or none before it was played, `blueprint` the name of the blueprint the character runs, `null` when it
 * runs none. The name is the character's choice now: a run under way keeps its copy, so a choice changed meanwhile
 * shows until Stop (R2b may carry the run's own).
 */
export function runLine(status: RunStatus | undefined, blueprint: string | null, t: TFunction): RunLine {
  if (status === undefined || status.state === "stopped") {
    return blueprint === null
      ? { text: t("run.line.noBlueprint"), tone: "idle" }
      : { text: t("run.line.stopped", { blueprint }), tone: "idle" };
  }
  switch (status.state) {
    case "running":
      if (status.waiting === "away") {
        return { text: t("run.line.away"), tone: "waiting" };
      }
      if (status.waiting === "fight") {
        return { text: t("run.line.fight"), tone: "waiting" };
      }
      return blueprint === null
        ? { text: t("run.line.runningUnnamed"), tone: "running" }
        : { text: t("run.line.running", { blueprint }), tone: "running" };
    case "paused":
      return { text: t("run.line.paused"), tone: "idle" };
    case "finished":
      return { text: t("run.line.finished"), tone: "idle" };
    case "blocked":
      return { text: t("run.line.blocked", { reason: blocked(status.reason, t) }), tone: "blocked" };
  }
}
