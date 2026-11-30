import type { Contributions } from "@/shell/contributions.ts";
import { LibraryHeader } from "./library-header.tsx";
import { LibraryView } from "./library-view.tsx";

/** The Library's view, with its Import in the side bar's header. */
export const contributes: Contributions = {
  sideViews: [
    {
      id: "library",
      order: 20,
      icon: "libraryView",
      title: "library.title",
      component: LibraryView,
      header: LibraryHeader,
    },
  ],
};
