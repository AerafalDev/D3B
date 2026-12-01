import { StrictMode } from "react";
import { createRoot } from "react-dom/client";

import "./index.css";
import { Toaster } from "@/components/ui/sonner.tsx";
import { TooltipProvider } from "@/components/ui/tooltip.tsx";
import { App } from "./app/app.tsx";
import { initI18n } from "./i18n/i18n.ts";
import { isTauri } from "./lib/tauri.ts";

// U7: in a browser, the fake host answers what the back end would; the shipped app, built without `DEV`, leaves it out.
if (import.meta.env.DEV && !isTauri()) {
  const { installFakeHost } = await import("./host/fake-host.ts");
  installFakeHost();
}

initI18n();

const root = document.getElementById("root");
if (root === null) {
  throw new Error("index.html has no #root element");
}

createRoot(root).render(
  <StrictMode>
    {/* Dark only (the owner): index.html sets the `dark` class once; nothing switches it. */}
    <TooltipProvider delayDuration={300}>
      <App />
      <Toaster theme="dark" />
    </TooltipProvider>
  </StrictMode>,
);
