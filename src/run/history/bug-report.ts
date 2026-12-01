import i18next from "i18next";
import { toast } from "sonner";

import { commands, type ReportError } from "@/bindings.ts";

/** What the player reads of a report not saved. */
function failure(error: unknown): string {
  const known = error as ReportError | undefined;
  switch (known?.kind) {
    case "noSuchCharacter":
    case "noFolder":
      return i18next.t(`run.report.${known.kind}`);
    case "notSaved":
      return i18next.t("run.report.notSaved", { reason: known.reason });
    case "exists":
      return i18next.t("run.report.exists", { file: known.file });
    default:
      return i18next.t("run.report.notSaved", { reason: String(error) });
  }
}

/** Whether a report is being saved: a second click opens no second dialog. */
let saving = false;

/**
 * Saves the character `key`'s bug report (B9c; the owner, 2026-12-01) where the player chooses in the system's save
 * dialog, then says where in a notification, or why it was not saved. A cancelled dialog says nothing.
 */
export async function saveBugReport(key: string): Promise<void> {
  if (saving) {
    return;
  }
  saving = true;
  try {
    const path = await commands.saveBugReport(key);
    if (path !== null) {
      toast.success(i18next.t("run.report.saved", { file: path.split(/[\\/]/).pop() ?? path }));
    }
  } catch (error) {
    toast.error(failure(error));
  } finally {
    saving = false;
  }
}
