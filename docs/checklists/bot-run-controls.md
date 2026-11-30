# Step 4, a character's run played from its tab

Status: open

**step 4's R1 and R2, the actor per character with its watchdog, and Play, Pause and Stop on the character's tab**
([bot.md](../bot.md#the-runtime), [play.md](../play.md#the-stack)), on Windows x64 with client 3.7.14.18, from
`bun run app` on `next` once #520 merged. No act sends yet (R3 brings the first walk): a run waits, and the watchdog
blocks it after 10 minutes. Never paste a capture. Turn on Advanced tools first (Affichage > Outils avancés).

1. Start D3B, then a client, and enter the game with a character that runs no blueprint: its tab's Lancer is greyed,
   its hover says "Choisis un plan pour lancer", a click does nothing, and the line under its name says the same;
2. choose a blueprint in the tab, then Lancer: the line says "<blueprint> · en cours" in green and the Characters
   view shows a green dot by the name; or, if the blueprint cannot run (a setting with no value, a problem), a
   notification at the bottom right says why and nothing starts;
3. Pause: "En pause · Lance pour reprendre", the dot gone; Lancer: "· en cours" again;
4. close the client: the tab turns offline and says "En attente · personnage déconnecté" in amber, the dot amber;
   start the client again and enter the same character: "· en cours" again, without pressing Lancer;
5. start a fight and play it by hand: "En attente · combat en cours, joue-le à la main" during it, "· en cours" after;
6. leave it running 10 minutes without touching anything: "Bloqué · rien envoyé au jeu depuis 10 min" in red, the dot
   red, and the character stays connected;
7. Arrêter: "Arrêté · Lance pour démarrer « <blueprint> »"; Lancer starts it again from the start;
8. through it all, the Protocol panel's header keeps "non fiables 0" and "perdus 0": D3B sent nothing to the game.
