import type { IDockviewPanelProps } from "dockview-react";
import type { ParseKeys } from "i18next";
import type { ComponentType, FunctionComponent } from "react";

import type { IconName } from "@/icons/icons.ts";

/** An editor a tab can hold, and the actions shown at the right of its group's tabs while it is active. */
export interface EditorContribution {
  component: FunctionComponent<IDockviewPanelProps>;
  actions?: ComponentType<{ tab: string }>;
}

/** A view of the primary side bar: its activity bar entry and what it shows. */
export interface SideView {
  id: string;
  /** Its place in the activity bar, smallest first. */
  order: number;
  /** A 20 px icon, as IntelliJ's side bars use. */
  icon: IconName;
  /** Its name, in the activity bar's hover and the side bar's header. */
  title: ParseKeys;
  component: ComponentType;
  /** What it adds to the side bar's header after its name, such as the Library's Import. */
  header?: ComponentType;
}

/** A view of the panel, under the editor area. */
export interface PanelView {
  id: string;
  /** Its place among the panel's views, smallest first. */
  order: number;
  title: ParseKeys;
  component: ComponentType;
  header?: ComponentType;
  /** Shown only with Advanced tools on, as the Protocol view. */
  advanced: boolean;
}

/**
 * What an area adds to the shell, in its own `src/<area>/contributes.ts` exporting `contributes` (the owner,
 * 2026-11-30): the shell names no area, so that each workstream adds its tabs and views without touching another's
 * files.
 */
export interface Contributions {
  /** The editors, by the name `openEditor` gives their component. */
  editors?: Readonly<Record<string, EditorContribution>>;
  sideViews?: readonly SideView[];
  panelViews?: readonly PanelView[];
  statusItems?: readonly StatusBarItem[];
  /** Components always mounted beside the shell, each by its id: a dialog, or what renders nothing but holds an effect. */
  mounted?: readonly Mounted[];
  /** What the editor area's watermark shows in place of its shortcuts while it has something to say, as the first steps. */
  welcome?: readonly Welcome[];
}

/**
 * A part of the watermark, shown in place of the main shortcuts while `useShown` says so: a hook, called on each render
 * in the order the areas come.
 */
export interface Welcome {
  id: string;
  component: ComponentType;
  useShown: () => boolean;
}

/** An item of the status bar, on its left (the app's state) or its right (its context), as in VS Code. */
export interface StatusBarItem {
  id: string;
  side: "left" | "right";
  /** Its place on its side, smallest first, after the shell's own (the version on the left, the data on the right). */
  order: number;
  component: ComponentType;
}

/** A component always mounted beside the shell. */
export interface Mounted {
  id: string;
  component: ComponentType;
}

/** Every area's contributions together, and the names two areas gave, which a test keeps at none. */
export interface Collected {
  editors: Record<string, EditorContribution>;
  sideViews: SideView[];
  panelViews: PanelView[];
  statusItems: StatusBarItem[];
  mounted: Mounted[];
  welcome: Welcome[];
  duplicates: string[];
}

/** Gathers the contributions of `areas`, by their files' paths: in the order of their paths, the first name kept. */
export function collect(areas: Record<string, Contributions>): Collected {
  const collected: Collected = {
    editors: {},
    sideViews: [],
    panelViews: [],
    statusItems: [],
    mounted: [],
    welcome: [],
    duplicates: [],
  };
  const seen = new Set<string>();
  const once = (name: string) => {
    if (seen.has(name)) {
      collected.duplicates.push(name);
      return false;
    }
    seen.add(name);
    return true;
  };
  for (const path of Object.keys(areas).sort()) {
    const area = areas[path] ?? {};
    for (const [name, editor] of Object.entries(area.editors ?? {})) {
      if (once(`editor:${name}`)) {
        collected.editors[name] = editor;
      }
    }
    collected.sideViews.push(...(area.sideViews ?? []).filter((view) => once(`side:${view.id}`)));
    collected.panelViews.push(...(area.panelViews ?? []).filter((view) => once(`panel:${view.id}`)));
    collected.statusItems.push(...(area.statusItems ?? []).filter((item) => once(`status:${item.id}`)));
    collected.mounted.push(...(area.mounted ?? []).filter((one) => once(`mounted:${one.id}`)));
    collected.welcome.push(...(area.welcome ?? []).filter((one) => once(`welcome:${one.id}`)));
  }
  collected.sideViews.sort((a, b) => a.order - b.order);
  collected.panelViews.sort((a, b) => a.order - b.order);
  collected.statusItems.sort((a, b) => a.order - b.order);
  return collected;
}

/** What every area contributes, found by its `contributes.ts`. */
export const CONTRIBUTED = collect(
  import.meta.glob<Contributions>("../*/contributes.ts", { eager: true, import: "contributes" }),
);
