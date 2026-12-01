import { describe, expect, it } from "vitest";
import { duplicatedLabels, flatWords, forbiddenSynonyms, isNotion, type Notion, registerSlips } from "./words-text.ts";

const ROUTE: Notion = {
  notion: "route",
  words: { en: "route", fr: "route" },
  forbidden: { en: ["path"], fr: ["itinéraire", "trajet"] },
};

describe("U5's rule", () => {
  it("reads a locale file's words by their dotted keys under the area", () => {
    expect(flatWords({ title: "Détails", value: { no: "Non" } }, "library")).toEqual([
      ["library.title", "Détails"],
      ["library.value.no", "Non"],
    ]);
  });

  it("refuses a synonym the glossary forbids, in any case and in the plural, in its language only", () => {
    const refused = forbiddenSynonyms([ROUTE], "fr", [
      ["blueprint.type.route", "Itinéraire"],
      ["share.routes", "{{count}} trajets"],
      ["share.route", "{{count}} route"],
      ["world.path", "path"],
    ]);
    expect(refused.map((one) => [one.key, one.reason])).toEqual([
      ["blueprint.type.route", "« itinéraire » for route: say « route »"],
      ["share.routes", "« trajet » for route: say « route »"],
    ]);
  });

  it("leaves a forbidden word inside another word, an interpolation or a nested key alone", () => {
    const words: [string, string][] = [
      ["a", "Les trajectoires"],
      ["b", "{{trajet}} est loin"],
      ["c", "$t(common.trajet)"],
      ["d", "à l'arrière-trajet"],
    ];
    expect(forbiddenSynonyms([ROUTE], "fr", words)).toEqual([]);
  });

  it("counts a plural in « x » as the word", () => {
    const bureau: Notion = { notion: "office", words: { fr: "local" }, forbidden: { fr: ["bureau"] } };
    expect(forbiddenSynonyms([bureau], "fr", [["a", "Deux bureaux"]]).map((one) => one.key)).toEqual(["a"]);
  });

  it("knows a notion's shape, so that a malformed glossary cannot run rather than pass", () => {
    expect(isNotion(ROUTE)).toBe(true);
    expect(isNotion({ notion: "route", words: { fr: "route" } })).toBe(false);
    expect(isNotion({ notion: "route", words: { fr: "route" }, forbidden: { fr: "trajet" } })).toBe(false);
    expect(isNotion(null)).toBe(false);
  });

  it("refuses the French that says « vous », its pronouns and its imperatives in « -ez »", () => {
    const refused = registerSlips("fr", [
      ["relay.startAfter", "Lancez Dofus après D3B."],
      ["share.noFolder", "pas de dossier pour vos fichiers."],
      ["character.legend.me", "Vous"],
      ["shell.palette", "Tape le nom d'une commande"],
      ["world.near", "Assez près, chez un PNJ"],
    ]);
    expect(refused.map((one) => [one.key, one.reason.split(" is formal")[0]])).toEqual([
      ["relay.startAfter", "« Lancez »"],
      ["share.noFolder", "« vos »"],
      ["character.legend.me", "« Vous »"],
    ]);
  });

  it("refuses the other languages' formal address, German's by its capital, and checks no register in English", () => {
    const slips = (language: string, text: string) => registerSlips(language, [["a", text]]).map((one) => one.reason);
    expect(slips("de", "Starten Sie Dofus")).toEqual(["« Sie » is formal: the interface says « du » (ADR 0031)"]);
    expect(slips("de", "Wenn sie kämpfen, starte Dofus")).toEqual([]);
    // A « Sie » for « she » that opens a sentence is refused too: the German words it otherwise.
    expect(slips("de", "Die Zone fehlt: Sie wurde gelöscht.")).toHaveLength(1);
    expect(slips("es", "Inicie usted Dofus")).toHaveLength(1);
    expect(slips("es", "Inicia Dofus")).toEqual([]);
    expect(slips("pt", "O senhor inicia o Dofus")).toHaveLength(1);
    expect(slips("pt", "Você inicia o Dofus")).toEqual([]);
    expect(slips("en", "You start Dofus, vous")).toEqual([]);
  });

  it("finds a short label written under two keys with the same text in every language", () => {
    const groups = duplicatedLabels({
      en: [
        ["library.delete", "Delete"],
        ["zone.delete", "Delete"],
        ["world.open", "Open"],
        ["zone.open", "Open"],
      ],
      fr: [
        ["library.delete", "Supprimer"],
        ["zone.delete", "Supprimer"],
        ["world.open", "Ouvrir"],
        ["zone.open", "Ouvert"],
      ],
    });
    expect(groups).toEqual([["library.delete", "zone.delete"]]);
  });

  it("leaves sentences, interpolations, nested keys and the areas of data alone", () => {
    const en: [string, string][] = [
      ["a.help", "Where to drop the items off."],
      ["b.help", "Where to drop the items off."],
      ["a.count", "{{count}} node"],
      ["b.count", "{{count}} node"],
      ["a.family", "$t(common.functions)"],
      ["b.family", "$t(common.functions)"],
      ["given.hunt.zone", "Zone"],
      ["nodes.kinds.zone", "Zone"],
    ];
    expect(duplicatedLabels({ en, fr: en })).toEqual([]);
  });
});
