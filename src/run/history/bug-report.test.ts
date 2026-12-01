import i18next from "i18next";
import { beforeAll, beforeEach, describe, expect, it, vi } from "vitest";

import { initI18n } from "@/i18n/i18n.ts";

const backEnd = vi.hoisted(() => ({ save: vi.fn(), success: vi.fn(), error: vi.fn() }));
vi.mock("@/bindings.ts", () => ({ commands: { saveBugReport: backEnd.save }, events: {} }));
vi.mock("sonner", () => ({ toast: { success: backEnd.success, error: backEnd.error } }));

const { saveBugReport } = await import("./bug-report.ts");

describe("saving a bug report", () => {
  beforeAll(async () => {
    initI18n();
    await i18next.changeLanguage("en");
  });
  beforeEach(() => {
    vi.clearAllMocks();
  });

  it("says the file saved by its name", async () => {
    backEnd.save.mockResolvedValue(String.raw`C:\Users\me\d3b-294-2-2026-12-01.d3breport`);
    await saveBugReport("294-2");
    expect(backEnd.save).toHaveBeenCalledWith("294-2");
    expect(backEnd.success).toHaveBeenCalledWith(
      "Bug report saved: d3b-294-2-2026-12-01.d3breport. Attach it to your message on Discord.",
    );
  });

  it("says nothing when the dialog was cancelled", async () => {
    backEnd.save.mockResolvedValue(null);
    await saveBugReport("294-2");
    expect([backEnd.success.mock.calls, backEnd.error.mock.calls]).toEqual([[], []]);
  });

  it("opens one dialog at a time, however many clicks", async () => {
    let answer: (path: string | null) => void = () => {};
    backEnd.save.mockReturnValueOnce(new Promise((resolve) => (answer = resolve)));
    const first = saveBugReport("294-2");
    await saveBugReport("294-2");
    expect(backEnd.save).toHaveBeenCalledOnce();
    answer(null);
    await first;
    backEnd.save.mockResolvedValueOnce(null);
    await saveBugReport("294-2");
    expect(backEnd.save).toHaveBeenCalledTimes(2);
  });

  it("says why a report was not saved", async () => {
    backEnd.save.mockRejectedValueOnce({ kind: "notSaved", reason: "denied" });
    await saveBugReport("294-2");
    backEnd.save.mockRejectedValueOnce({ kind: "noFolder" });
    await saveBugReport("294-2");
    backEnd.save.mockRejectedValueOnce({ kind: "exists", file: "crash.d3breport" });
    await saveBugReport("294-2");
    expect(backEnd.error.mock.calls).toEqual([
      ["The bug report was not saved: denied"],
      ["The bug report was not saved: the system names no folder for your files."],
      ["The bug report was not saved: crash.d3breport is already there. Choose another name."],
    ]);
  });
});
