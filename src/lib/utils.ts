import { createCn } from "cn/config";

/**
 * Joins class names and merges the Tailwind ones that conflict, as tailwind-merge does, knowing the theme's own type
 * sizes, letter spacing and shadows (U2, `src/index.css`): without them it takes `text-small` for a text colour, drops
 * the colour before it and keeps a registry component's own size beside it.
 */
export const cn = createCn({
  extend: {
    classGroups: {
      "font-size": [{ text: ["small", "ui", "title"] }],
      tracking: [{ tracking: ["label"] }],
      shadow: [{ shadow: ["float", "node", "key"] }],
    },
  },
});
