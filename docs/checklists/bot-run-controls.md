# Step 4, a character's run played from its tab, and its notification

Status: open

**step 4's R1, R2 and R2b: the actor per character with its watchdog, Play, Pause and Stop on the character's tab,
and the system notification of a run finished or blocked**
([bot.md](../bot.md#the-runtime), [play.md](../play.md#the-stack)), on Windows x64 with client 3.7.14.18, from
`bun run app` on `next` once R2b merged. No act sends yet (R3 brings the first walk): a run waits, and the watchdog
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
   red, and the character stays connected; Windows shows a notification "<name> est bloqué" with that line (allow
   D3B's notifications if Windows asks), whether D3B is in front or not;
7. Arrêter: "Arrêté · Lance pour démarrer « <blueprint> »"; Lancer starts it again from the start;
8. Affichage > "Notifier quand un run finit ou se bloque" off, then items 2 and 6 again: the run blocks with no
   notification; on again, the next block notifies; the choice is still there after restarting D3B;
9. while it runs, a second line under the first says the node at work by its sentence, "depuis <n> s" counting, and
   "au plus jusqu'à <hh:mm>" when it waits on the clock; after a pause or a fight its time starts again;
10. click the line under the name: the panel opens on "Historique", beside "Protocole", listing the run's states of
    items 2 to 9 with their time, the newest at the bottom; Advanced tools off, the panel and its History stay; the
    list is still there after restarting D3B; another character picked in its header shows its own;
11. the bug icon of the History's header, saved in a folder chosen: the notification names the `.d3breport`; open it
    in a text editor: the History of items 2 to 9, the blueprint played, the app's version and Windows, and the
    character's name nowhere;
12. through it all, the Protocol panel's header keeps "non fiables 0" and "perdus 0": D3B sent nothing to the game.
