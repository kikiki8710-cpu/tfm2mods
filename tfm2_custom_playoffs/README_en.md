# Playoff & International Format Editor

Edit domestic league playoffs and international events in Teamfight Manager 2 (game 0.7.4). The UI follows the game language (Korean, or English for any other language).

## How to use

1. Put the `tfm2_custom_playoffs` folder in the game's `mods` folder (or subscribe on the Workshop), enable it in the Mod Manager and restart the game.
2. In a career, open **ESC > Options > Competition** and press **Edit** next to **League Rules** or **Intl. Tourney Rules**.
3. Pick the competition, a format or preset and the number of teams.
   - Domestic: set **Groups**, **Swiss Round 1** pairs and the **Playoff Bracket** from regular-season ranks and the winner / loser of earlier matches. Picking a slot that is already used swaps the two.
   - International: start on **Entrants**. **Entrant Selection** has two modes:
     - **Game berths** (default for new rules): only the leagues and ranks the game gives this event are offered (for example KR Div 1 #1-3, JP Div 1 #1-2); you can reorder them. The allocation is shown at the top. If the game has not allocated this season yet, the latest allocation is shown as an estimate.
     - **Free pick**: any league and rank, for example an event with only Korean teams. Rules saved by versions before 0.2.4 open in this mode.
   - **Play-in** adds a single or double elimination qualifier (2-8 teams) whose winner takes a main-stage slot you choose.
   - Match length per match: BO1, BO3, BO5 or BO7.
4. Press the button at the bottom: **Apply to This Season**, **Apply to This Event** or **Apply When Drawn** (only the one that fits the current timing is shown). Save the game to keep the rules.

Domestic rules can be applied before the first playoff match day. International rules apply immediately if the bracket exists and has not started, otherwise when the next bracket is drawn. **Undo Last Change** reverts one step, and edits are kept while you switch between competitions. Save and reload to see a new bracket on the game's schedule screen (round names there follow the original league format).

On the Standings screen, picking the playoffs of a changed league shows a bracket drawn by the mod (match numbers, teams, set scores, "Winner of match N" slots and connector lines; group / Swiss stages appear as the first columns). Unchanged leagues and the regular season keep the game's own screen.

Final standings of a changed playoff (used for international qualifiers, trophies and team history) rank teams by how late they were eliminated; teams knocked out in the same round are ordered by regular-season rank. The season history shows the winner and runner-up of the final.

Presets: 6-team single elimination, LCK Cup 6-team semi-double, LCK 2025 6-team double, MSI 8-team double, 8-team Swiss, Worlds 16-team Swiss, 8-team group stage, Worlds 2022 16-team groups. 16-team presets need a league with at least 16 teams.

## Custom rules (JSON)

Copy `playoffs.example.json` to `playoffs.json` in the same folder, edit it and press **Import JSON**. The format is described in the Korean `README.md` (`knockout`, `groups`, `swiss`, `bracket` with `{"seed":n}` / `{"winner":n}` / `{"loser":n}` slots).

**Export JSON** saves the format and bracket you are editing as `playoffs_export.json` in the same folder. Rename it to `playoffs.json` to import it in another save or share it (international entrant seeds are not included).

## Notes

- Code mod (native DLL, Windows only) built for game 0.7.4; it needs an update for each game patch, and the game disables it on other versions.
- Rules are stored in the save.
