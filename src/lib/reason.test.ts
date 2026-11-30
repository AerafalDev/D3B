import { describe, expect, it } from "vitest";

import { reasonOf } from "./reason.ts";

describe("reasonOf", () => {
  it("reads the reason of a typed error", () => {
    expect(reasonOf({ kind: "notListed", reason: "the task panicked" })).toBe("the task panicked");
  });

  it("writes anything else as String does", () => {
    expect(reasonOf(new TypeError("refused"))).toBe("TypeError: refused");
    expect(reasonOf("no data")).toBe("no data");
    expect(reasonOf({ kind: "noSuchMap" })).toBe("[object Object]");
    expect(reasonOf({ reason: 7 })).toBe("[object Object]");
  });
});
