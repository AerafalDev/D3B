---
paths:
  - "src/**/*.tsx"
  - "src/index.css"
  - "components.json"
---

# React 19, shadcn and the interface

- **Components are functions**, one exported component per file, named after it (`status-bar.tsx` exports
  `StatusBar`); typed props; no default export, no component defined inside another.
- **shadcn** (`radix-nova` style, Lucide icons, Tailwind 4 with the theme's CSS variables). Add a component with
  `bunx --bun shadcn@latest add <name>`; it lands in `src/components/ui/`, which we do not edit by hand beyond the
  smallest fix the typecheck needs.
- **Styling**: Tailwind classes through `cn()`; no inline style objects, no CSS-in-JS. Dark only (the owner,
  2026-11-12): `index.html` sets the `dark` class and nothing switches it; colours are defined for it alone.
- **State**: `zustand` stores per domain, read through selectors; a blueprint's undo is Rust's, which writes each step
  (the owner, 2026-11-16). Server state from the back end arrives by typed events into a store. No React state for
  what changes per frame: use a ref and `requestAnimationFrame`.
- **Editor pieces**, the ones the code uses: `dockview-react` for the docked layout, `@xyflow/react` for node graphs,
  `@dnd-kit` for drag and drop, `react-hotkeys-hook` for shortcuts, `cmdk` for the command palette, `sonner` for
  toasts. Another library comes with the feature that needs it, through the `dependency` skill. Load the heavy ones
  (React Flow) with `React.lazy`.
- **Every visible string** goes through `useTranslation()`; one locale file per area and language,
  `src/i18n/locales/<language>/<area>.json`, its words under the key `<area>`, typed from English's (`i18next.d.ts`
  names each area once), and every language has the same files and keys (a test checks it); the nodes' sentences,
  descriptions and pin labels are the untyped namespace `nodes` (`locales/<language>/nodes.json`, read by `nodeWord`;
  the owner, 2026-11-17). No string concatenation for sentences: interpolation.
- **Accessible**: real buttons and labels, keyboard focus visible, every action reachable by keyboard; shortcuts are
  listed in the command palette.
- `react-best-practices` holds the general performance rules; this page wins where they differ.
