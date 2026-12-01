import { describe, expect, it } from "vitest";

/** The front end's sources but the tests and the generated bindings, their text by their path under `src/`. */
const SOURCES = import.meta.glob<string>(["/src/**/*.{ts,tsx}", "!/src/**/*.test.{ts,tsx}", "!/src/bindings.ts"], {
  query: "?raw",
  import: "default",
  eager: true,
});

// U3 (the lessons of `main`, which had seven ways to start a bot): one intention, one action. Every Play, Pause and
// Stop goes through the run store's `ask`, which RunActions shows, and the keyboard and the palette will call it too.
describe("a run's commands", () => {
  it("are sent to the back end by the run store alone", () => {
    const callers = Object.entries(SOURCES)
      .filter(([, text]) => /\b(playCharacter|pauseCharacter|stopCharacter)\b/.test(text))
      .map(([path]) => path);
    expect(callers).toEqual(["/src/run/run-store.ts"]);
  });
});
