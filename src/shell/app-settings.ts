import i18next from "i18next";
import { toast } from "sonner";
import { create } from "zustand";

import { commands, type Settings, type SettingsError } from "@/bindings.ts";
import { isTauri } from "@/lib/tauri.ts";
import { useLayout } from "@/shell/layout-store.ts";

interface AppSettingsStore extends Settings {
  /** Whether the player changed a setting this session. */
  changed: boolean;
  /** The settings the player changed this session: the read at start leaves them as they are and brings the others. */
  touched: readonly (keyof Settings)[];
  /** Reads the settings of the player's folder, once at start; the defaults in the browser preview. */
  load: () => Promise<void>;
  /**
   * Shows or hides the Protocol view and its panel, the panel's only view until step 4's History; saved at once, and
   * kept for the session when it cannot be. Off closes the panel; on leaves its opening to the active tab.
   */
  setAdvancedTools: (on: boolean) => void;
  /** Turns the system notification of a run finished or blocked on or off (B6); saved at once, as Advanced tools. */
  setNotifyRuns: (on: boolean) => void;
}

/** What a failed save says, in the player's language. */
function failure(error: unknown): string {
  // The command rejects with its `SettingsError`; anything else is a bug, said as it came.
  const failed = error as SettingsError;
  if (failed?.kind === "notSaved") {
    return i18next.t("appSettings.notSaved", { reason: failed.reason });
  }
  if (failed?.kind === "noFolder") {
    return i18next.t("appSettings.notSaved", { reason: i18next.t("appSettings.noFolder") });
  }
  return String(error);
}

// The saves, one after another: the back end writes them off the webview's thread, so two sent at once could land in
// either order and leave the older value in the file.
let saving: Promise<unknown> = Promise.resolve();

/** The settings as they are now, every one: the file is written whole. */
function current(): Settings {
  const { advancedTools, notifyRuns } = useAppSettings.getState();
  return { advancedTools, notifyRuns };
}

/**
 * Saves every setting after the saves before and after the read at start, with their values when it is sent: a
 * setting changed before the read lands never writes the other's default over the file.
 */
function save(): void {
  if (isTauri()) {
    saving = saving.then(() =>
      commands.setAppSettings(current()).catch((error: unknown) => toast.error(failure(error))),
    );
  }
}

/** The app's settings (`docs/shell.md`, "Settings"): `settings.json` in the player's folder. */
export const useAppSettings = create<AppSettingsStore>((set, get) => ({
  advancedTools: false,
  notifyRuns: true,
  changed: false,
  touched: [],

  load: async () => {
    if (!isTauri()) {
      return;
    }
    const reading = commands.appSettings();
    // The saves wait for the read, so that they write what it brought for the settings left untouched.
    saving = saving.then(() => reading.catch(() => undefined));
    try {
      const { settings, kept } = await reading;
      if (kept !== null) {
        toast.error(i18next.t("appSettings.kept", { reason: kept }));
      }
      const untouched = Object.fromEntries(
        Object.entries(settings).filter(([name]) => !get().touched.includes(name as keyof Settings)),
      ) as Partial<Settings>;
      set(untouched);
    } catch (error) {
      console.error("the app's settings could not be read", error);
    }
  },

  setAdvancedTools: (advancedTools) => {
    set((store) => ({ advancedTools, changed: true, touched: [...store.touched, "advancedTools"] }));
    // On, the panel opens only with a connected character's tab active (`src/inspector/use-panel-opening.ts`).
    if (!advancedTools) {
      useLayout.getState().setVisible("panel", false);
    }
    save();
  },

  setNotifyRuns: (notifyRuns) => {
    set((store) => ({ notifyRuns, changed: true, touched: [...store.touched, "notifyRuns"] }));
    save();
  },
}));
