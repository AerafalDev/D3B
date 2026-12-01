import type { ReactNode } from "react";
import { useTranslation } from "react-i18next";

import { Icon } from "@/icons/icon.tsx";
import { cn } from "@/lib/utils.ts";
import { IconButton } from "../icon-button.tsx";
import { type Part, useLayout } from "../layout-store.ts";
import { useShortcut } from "../use-shortcut.ts";

interface PartFrameProps {
  part: Part;
  /** The view it shows, named in its header; without one, it says its views come with the features. */
  title?: string;
  /** What its view adds to the header after its name, such as the inspector's counts. */
  header?: ReactNode;
  /** Its views, when it offers more than one: their names become tabs in place of the title, as VS Code's panel. */
  tabs?: readonly FrameTab[];
  /** The id of the view shown among `tabs`. */
  selected?: string;
  /** Shows the view `id`, from a click on its tab. */
  onSelect?: (id: string) => void;
  children?: ReactNode;
}

/** A view a part offers among others, by its id and its name. */
export interface FrameTab {
  id: string;
  title: string;
}

/**
 * A side bar's or the panel's frame: its 35 px header with its view's name, what the view adds there, and the button
 * that hides it, then its view; before any view, a line saying the views come with the features.
 */
export function PartFrame({ part, title, header, tabs, selected, onSelect, children }: PartFrameProps) {
  const { t } = useTranslation();
  const toggle = useLayout((store) => store.toggle);
  const shortcut = useShortcut();
  const name = t(`shell.parts.${part}`);

  return (
    <section aria-label={name} className="flex min-h-0 min-w-0 flex-1 flex-col">
      <div className="flex h-8.75 shrink-0 items-center gap-2 pr-2 pl-3">
        {tabs !== undefined && tabs.length > 1 ? (
          <div role="tablist" aria-label={name} className="flex shrink-0 items-center gap-3">
            {tabs.map((tab) => (
              <button
                key={tab.id}
                type="button"
                role="tab"
                aria-selected={tab.id === selected}
                onClick={() => onSelect?.(tab.id)}
                className={cn(
                  "truncate border-b border-transparent py-1 text-xs",
                  tab.id === selected ? "text-text border-focus" : "text-text-muted hover:text-text",
                )}
              >
                {tab.title}
              </button>
            ))}
          </div>
        ) : (
          title !== undefined && <h2 className="text-text-muted truncate text-xs">{title}</h2>
        )}
        <div className="flex min-w-0 flex-1 items-center overflow-hidden">{header}</div>
        <IconButton label={t(`shell.hide.${part}`)} shortcut={shortcut(part)} onClick={() => toggle(part)}>
          <Icon name="close" />
        </IconButton>
      </div>
      {children ?? (
        <p className="text-text-muted flex flex-1 items-center justify-center px-6 pb-8.75 text-center text-xs">
          {t("shell.empty")}
        </p>
      )}
    </section>
  );
}
