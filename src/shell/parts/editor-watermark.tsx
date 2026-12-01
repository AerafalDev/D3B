import { useTranslation } from "react-i18next";
import { Kbd } from "@/components/ui/kbd.tsx";
import { useAppSettings } from "@/shell/app-settings.ts";
import appIcon from "../../../src-tauri/icons/128x128.png";
import { type CommandId, offered, shellCommands } from "../commands.ts";
import { CONTRIBUTED, type Welcome } from "../contributions.ts";
import { useShortcut } from "../use-shortcut.ts";

const MAIN: readonly CommandId[] = ["palette", "primarySideBar", "panel", "secondarySideBar"];

/**
 * What the editor area shows with no editor open, as VS Code's: the app's mark in relief and the main shortcuts, these
 * only when the area is wide enough for them, and only those offered now; an area's welcome (the first steps) takes
 * their place while it has something to say.
 */
export function EditorWatermark() {
  const { t } = useTranslation();
  const shortcut = useShortcut();
  const advancedTools = useAppSettings((store) => store.advancedTools);
  const shown = shellCommands
    .filter((command) => MAIN.includes(command.id) && offered(command, advancedTools))
    .map((command) => command.id);

  return (
    // A welcome shown takes the shortcuts' place.
    <div className="@container flex h-full flex-col items-center justify-center gap-8 overflow-hidden select-none [&:has([data-welcome])>dl]:hidden">
      <img src={appIcon} alt="" draggable={false} className="size-32 opacity-[0.12] grayscale" />
      {CONTRIBUTED.welcome.map((one) => (
        <WelcomeSlot key={one.id} welcome={one} />
      ))}
      <dl className="text-ui hidden grid-cols-[auto_auto] items-center gap-x-4 gap-y-2.5 @[480px]:grid">
        {shown.map((id) => (
          <div key={id} className="contents">
            <dt className="text-text-muted text-right whitespace-nowrap">{t(`shell.commands.${id}`)}</dt>
            <dd>
              <Kbd className="text-text-muted bg-hover shadow-key text-small h-5 rounded-sm px-1.5 font-sans">
                {shortcut(id)}
              </Kbd>
            </dd>
          </div>
        ))}
      </dl>
    </div>
  );
}

/** A welcome, while it has something to say, marked so that the shortcuts make way for it. */
function WelcomeSlot({ welcome }: { welcome: Welcome }) {
  const shown = welcome.useShown();
  const Shown = welcome.component;
  return shown ? (
    <div data-welcome className="flex w-full justify-center">
      <Shown />
    </div>
  ) : null;
}
