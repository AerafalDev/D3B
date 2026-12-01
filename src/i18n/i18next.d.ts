import "i18next";

import type app from "./locales/en/app.json";
import type appSettings from "./locales/en/appSettings.json";
import type blocks from "./locales/en/blocks.json";
import type blueprint from "./locales/en/blueprint.json";
import type character from "./locales/en/character.json";
import type characters from "./locales/en/characters.json";
import type common from "./locales/en/common.json";
import type given from "./locales/en/given.json";
import type host from "./locales/en/host.json";
import type inspector from "./locales/en/inspector.json";
import type library from "./locales/en/library.json";
import type onboarding from "./locales/en/onboarding.json";
import type relay from "./locales/en/relay.json";
import type run from "./locales/en/run.json";
import type settings from "./locales/en/settings.json";
import type share from "./locales/en/share.json";
import type shell from "./locales/en/shell.json";
import type status from "./locales/en/status.json";
import type updates from "./locales/en/updates.json";
import type values from "./locales/en/values.json";
import type world from "./locales/en/world.json";
import type zone from "./locales/en/zone.json";

// Keys are typed from the English locale, one file per area (`i18n.ts`): a key missing from it is a type error. A new
// area's file is named here once.
declare module "i18next" {
  interface CustomTypeOptions {
    resources: {
      translation: {
        app: typeof app;
        appSettings: typeof appSettings;
        blocks: typeof blocks;
        blueprint: typeof blueprint;
        character: typeof character;
        characters: typeof characters;
        common: typeof common;
        given: typeof given;
        host: typeof host;
        inspector: typeof inspector;
        library: typeof library;
        onboarding: typeof onboarding;
        relay: typeof relay;
        run: typeof run;
        settings: typeof settings;
        share: typeof share;
        shell: typeof shell;
        status: typeof status;
        updates: typeof updates;
        values: typeof values;
        world: typeof world;
        zone: typeof zone;
      };
    };
  }
}
