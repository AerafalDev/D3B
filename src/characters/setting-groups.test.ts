import { describe, expect, it } from "vitest";

import type { VariableView_Serialize } from "@/bindings.ts";
import { settingGroups } from "./setting-groups.ts";

const variable = (id: string, more: Partial<VariableView_Serialize> = {}): VariableView_Serialize => ({
  id,
  name: id,
  valueType: "number",
  default: "0",
  bounds: null,
  perCharacter: true,
  memory: false,
  help: "",
  ...more,
});

describe("a character's settings in groups", () => {
  it("puts the blueprint's own first, then each block in the order it comes, its advanced ones apart", () => {
    const groups = settingGroups([
      variable("pods", { block: "bank" }),
      variable("zone"),
      variable("spare", { block: "bank", advanced: true }),
      variable("heal", { block: "care" }),
      variable("goal", { perCharacter: false }),
    ]);
    expect(
      groups.map((group) => [group.block, group.visible.map((one) => one.id), group.advanced.map((one) => one.id)]),
    ).toEqual([
      [null, ["zone"], []],
      ["bank", ["pods"], ["spare"]],
      ["care", ["heal"], []],
    ]);
  });

  it("gives no group of its own to a blueprint whose settings are all a block's", () => {
    expect(settingGroups([variable("pods", { block: "bank" })]).map((group) => group.block)).toEqual(["bank"]);
    expect(settingGroups([])).toEqual([]);
  });
});
