import type { VariableView_Serialize as VariableView } from "@/bindings.ts";

/** A group of a character's settings: a block's (ADR 0060), or the blueprint's own with no block; visible, then advanced. */
export interface SettingGroup {
  block: string | null;
  visible: VariableView[];
  advanced: VariableView[];
}

/**
 * A blueprint's settings set per character, in groups (ADR 0060): its own first, then each block it holds, in the order
 * the blueprint lists them, each group's advanced settings apart, for the tab to fold.
 */
export function settingGroups(variables: readonly VariableView[]): SettingGroup[] {
  const groups: SettingGroup[] = [];
  const own: SettingGroup = { block: null, visible: [], advanced: [] };
  for (const variable of variables.filter((one) => one.perCharacter)) {
    const block = variable.block ?? null;
    let group = block === null ? own : groups.find((one) => one.block === block);
    if (group === undefined) {
      group = { block, visible: [], advanced: [] };
      groups.push(group);
    }
    (variable.advanced === true ? group.advanced : group.visible).push(variable);
  }
  return own.visible.length + own.advanced.length > 0 ? [own, ...groups] : groups;
}
