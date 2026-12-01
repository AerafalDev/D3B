import { describe, expect, it } from "vitest";
import { cn } from "./utils.ts";

describe("cn", () => {
  it("keeps a colour beside the theme's type size, which is no colour", () => {
    expect(cn("text-text-faint text-small")).toBe("text-text-faint text-small");
    expect(cn("text-text", "text-ui")).toBe("text-text text-ui");
  });

  it("lets the theme's type size replace a registry component's own", () => {
    expect(cn("text-sm", "text-ui")).toBe("text-ui");
    expect(cn("text-muted-foreground text-xs", "text-small text-text-muted")).toBe("text-small text-text-muted");
  });

  it("lets the theme's letter spacing and shadows replace the default ones", () => {
    expect(cn("tracking-wide", "tracking-label")).toBe("tracking-label");
    expect(cn("shadow-md", "shadow-float")).toBe("shadow-float");
  });
});
