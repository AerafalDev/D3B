import { describe, expect, it } from "vitest";
import { isChecked, writtenIn } from "./tokens-text.ts";

/** The colours `writtenIn` finds, as file, line and text. */
function colours(file: string, text: string) {
  return writtenIn(file, text)
    .filter((written) => written.kind === "colour")
    .map(({ file: where, line, text: what }) => ({ file: where, line, text: what }));
}

describe("U2's rule", () => {
  it("finds a hexadecimal colour in a class, a style or a constant, with its line", () => {
    const text = 'const a = "bg-[#2a2c30] text-text";\nborder: 1px solid #333;\nconst b = "#39c5bb88";\nfill="#FFF"';
    expect(colours("src/a.tsx", text)).toEqual([
      { file: "src/a.tsx", line: 1, text: "#2a2c30" },
      { file: "src/a.tsx", line: 2, text: "#333" },
      { file: "src/a.tsx", line: 3, text: "#39c5bb88" },
      { file: "src/a.tsx", line: 4, text: "#FFF" },
    ]);
  });

  it("finds a colour function, Tailwind's arbitrary shadow among them", () => {
    const text =
      "shadow-[0_6px_20px_rgb(0_0_0/45%)]\nbox-shadow: 0 2px 8px rgba(0, 0, 0, 0.3);\ncolor: hsl(0 0% 50%) oklch(0.5 0 0);";
    expect(colours("src/a.css", text).map((colour) => [colour.line, colour.text])).toEqual([
      [1, "rgb("],
      [2, "rgba("],
      [3, "hsl("],
      [3, "oklch("],
    ]);
  });

  it("finds a shade of Tailwind's default palette, the slip beside the tokens of the same names", () => {
    const text = 'className="text-teal-400 hover:bg-amber-500/50 border-zinc-950"';
    expect(colours("src/a.tsx", text).map((colour) => colour.text)).toEqual([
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
    expect(colours("src/a.tsx", text)).toEqual([]);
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

  it("finds a Tailwind arbitrary value of one length, a size, a radius, a type size or a letter spacing", () => {
    const text =
      'className="h-[26px] rounded-[5px] data-[size=sm]:text-[11.5px] tracking-[.04em] ml-[-0.3rem] -mt-[3px]"';
    expect(writtenIn("src/a.tsx", text).map((written) => [written.kind, written.text])).toEqual([
      ["length", "h-[26px]"],
      ["length", "rounded-[5px]"],
      ["length", "text-[11.5px]"],
      ["length", "tracking-[.04em]"],
      ["length", "ml-[-0.3rem]"],
      ["length", "-mt-[3px]"],
    ]);
  });

  it("leaves the scales, calc(), clamp(), min(), percentages and grid templates alone", () => {
    const text = [
      "h-6.5 w-85 rounded-md text-small tracking-label leading-[1.55]",
      "w-[calc(100%-0.5rem)] w-[clamp(80px,15vw,190px)] max-w-[min(280px,calc(50%-4.5rem))] max-w-[40%]",
      "grid-cols-[64px_84px_18px_minmax(0,1fr)] grid-cols-[1fr_auto]",
      "@[480px]:grid rounded-[min(var(--radius-md),12px)]",
    ].join("\n");
    expect(writtenIn("src/a.tsx", text)).toEqual([]);
  });

  it("leaves the registry's components their own lengths, not their colours", () => {
    const text = 'className="p-[3px] h-[18.4px] bg-[#123456]"';
    expect(writtenIn("src/components/ui/switch.tsx", text).map((written) => written.text)).toEqual(["#123456"]);
  });

  it("leaves a comment's lines alone, an issue's number among them, but not the code beside them", () => {
    const text = [
      " * the list scrolls whatever its length (`main`'s #468);",
      "// as #fff was, h-[26px] once",
      "/* #abc */",
      'const tone = "#468";',
      "/* reset */ color: #fff;",
      "* { border-color: #222; }",
    ].join("\n");
    expect(writtenIn("src/a.tsx", text).map((written) => [written.line, written.text])).toEqual([
      [4, "#468"],
      [5, "#fff"],
      [6, "#222"],
    ]);
  });
});
