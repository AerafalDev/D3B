import { describe, expect, it } from "vitest";
import { coloursIn, isChecked } from "./colours-text.ts";

describe("U2's colour rule", () => {
  it("finds a hexadecimal colour in a class, a style or a constant, with its line", () => {
    const text = 'const a = "bg-[#2a2c30] text-text";\nborder: 1px solid #333;\nconst b = "#39c5bb88";\nfill="#FFF"';
    expect(coloursIn("src/a.tsx", text)).toEqual([
      { file: "src/a.tsx", line: 1, text: "#2a2c30" },
      { file: "src/a.tsx", line: 2, text: "#333" },
      { file: "src/a.tsx", line: 3, text: "#39c5bb88" },
      { file: "src/a.tsx", line: 4, text: "#FFF" },
    ]);
  });

  it("finds a colour function, Tailwind's arbitrary shadow among them", () => {
    const text =
      "shadow-[0_6px_20px_rgb(0_0_0/45%)]\nbox-shadow: 0 2px 8px rgba(0, 0, 0, 0.3);\ncolor: hsl(0 0% 50%) oklch(0.5 0 0);";
    expect(coloursIn("src/a.css", text).map((colour) => [colour.line, colour.text])).toEqual([
      [1, "rgb("],
      [2, "rgba("],
      [3, "hsl("],
      [3, "oklch("],
    ]);
  });

  it("finds a shade of Tailwind's default palette, the slip beside the tokens of the same names", () => {
    const text = 'className="text-teal-400 hover:bg-amber-500/50 border-zinc-950"';
    expect(coloursIn("src/a.tsx", text).map((colour) => colour.text)).toEqual([
      "text-teal-400",
      "bg-amber-500",
      "border-zinc-950",
    ]);
  });

  it("leaves tokens, named colours, ids and anchors alone", () => {
    const text = [
      "bg-selected border-input text-warning bg-bar/85 text-teal bg-black/10 text-white rounded-teal-2",
      "color: var(--type, var(--type-text)); fill: white;",
      'href="#terminal" id="#12345" "#1{~1~2 à }#2" #region',
      "color-mix(in srgb, var(--error) 55%, var(--text-faint))",
    ].join("\n");
    expect(coloursIn("src/a.tsx", text)).toEqual([]);
  });

  it("reads the front end's code and styles, but the palette, the bindings and the tests", () => {
    expect(isChecked("src/blueprint/blueprint-graph.css")).toBe(true);
    expect(isChecked("src\\shell\\menu-bar.tsx")).toBe(true);
    expect(isChecked("src/lib/names.ts")).toBe(true);
    expect(isChecked("src/index.css")).toBe(false);
    expect(isChecked("src/bindings.ts")).toBe(false);
    expect(isChecked("src/run/run-dot.test.tsx")).toBe(false);
    expect(isChecked("scripts/notices.ts")).toBe(false);
    expect(isChecked("src/assets/logo.svg")).toBe(false);
  });
});
