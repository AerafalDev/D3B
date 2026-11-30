import { isPermissionGranted, requestPermission, sendNotification } from "@tauri-apps/plugin-notification";
import i18next from "i18next";

import type { RunStatus } from "@/bindings.ts";
import { usePlayed } from "@/characters/played/played-store.ts";
import { useAppSettings } from "@/shell/app-settings.ts";
import { runLine } from "./run-text.ts";

/**
 * The system notification a run's change gives (B6, the owner, 2026-11-30): one when it turns finished or blocked
 * from another state, never for a pause, whether D3B is in front or not, unless the app's setting turns it off. Its
 * title names the character, its body is the run's line. `null` when the change gives none.
 */
export function notice(
  key: string,
  before: RunStatus | undefined,
  after: RunStatus,
): { title: string; body: string } | null {
  if ((after.state !== "finished" && after.state !== "blocked") || before?.state === after.state) {
    return null;
  }
  const name = usePlayed.getState().played.find((one) => one.key === key)?.name ?? key;
  const title = i18next.t(`run.notice.${after.state}`, { name });
  return { title, body: runLine(after, null, i18next.t).text };
}

// Whether the system lets D3B notify, asked once; a refusal is kept for the session.
let allowed: Promise<boolean> | null = null;

async function permitted(): Promise<boolean> {
  allowed ??= isPermissionGranted().then(async (granted) => granted || (await requestPermission()) === "granted");
  return allowed;
}

/** Notifies the change of `key`'s run from `before` to `after`, when it gives a notice and the setting allows it. */
export async function notify(key: string, before: RunStatus | undefined, after: RunStatus): Promise<void> {
  const shown = notice(key, before, after);
  if (shown === null || !useAppSettings.getState().notifyRuns) {
    return;
  }
  try {
    if (await permitted()) {
      sendNotification(shown);
    }
  } catch (error) {
    console.error("the run's notification could not be shown", error);
  }
}
