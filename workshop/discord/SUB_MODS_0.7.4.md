# SUB's Mods for 0.7.4

12 mods for Teamfight Manager 2, each one a separate item on the Steam Workshop. Subscribe only to the ones you want. All of them are built for the Windows build of TFM **0.7.4**.

## Install

1. Subscribe on the Workshop page.
2. Open **Mods** on the title screen and enable the mod.
3. Confirm the **Code Mod Warning** (they are native DLL code mods).
4. Restart the game fully.

## Match & Gameplay

### Champion Level Cap 18
- Champions keep leveling past 12 in matches. The default cap is 18.
- Stats keep growing per level the same way as the base game. XP for levels 1-12 is unchanged.
- The cap and the XP needed for 13+ are set in `tfm2_level_cap.cfg`.

### Elemental & Elder Serpen
- Every Serpen gets one of six elements (Fire, Earth, Wind, Ocean, Hextech, Chemtech), with its own sprite.
- The killing team gets a permanent, stacking buff for that element. The order follows the LoL dragon rule.
- At 4 stacks the Elder Serpen appears: a strong buff plus 60 s of executing enemies below 20% HP.
- Hover the Serpen counter in the match header to see each team's stacks.

### Inhibitors & Super Minions
- An inhibitor behind each lane's second tower. Nexus towers can only be hit while an inhibitor is down.
- A downed inhibitor adds a super minion to every enemy wave in that lane. It respawns after 5 minutes.
- The AI knows the new rules. Applies to every 5v5 match, background matches included.

### Champion Position Lock
- Choose which champions may play Top, Jungle, Mid, Bottom and Support.
- In the draft, champions that would make a legal lineup impossible are greyed out, like Fearless.
- AI teams, head coach delegation and background matches follow the same rules.
- It never gets stuck: if a position runs out of champions, that position is treated as unrestricted.

### Detail Tactics
- A Detail Tactics window on the Team Tactics screen: 63 AI decision thresholds in 8 tabs (retreat HP, ganks, pushing, base defense and more).
- Each one is set to Default / Low / High, per position or team-wide. Default runs the game's own logic.
- Only your team is affected. Settings are saved in the save file.

## Management

### Transfer & Salary Fix
- Removes the AI's minimum asking price of 2.59x the base value. The markup now follows the market, usually around 1.25x.
- Caps the yearly salary / player value multiplier (default 5.0x), so values can't run away.

### Champion Additions Control
- Pick unreleased champions that season patches will never add, or block new champions entirely.
- Balance changes and other new champions work as normal. The list is stored per save.

### Composition Test Unlocked
- No daily limit, no stamina cost, and duplicate players allowed.
- One Start Test runs up to 10 matches at once with a live scoreboard. Every result goes to History.

## Screens & UI

### Ban/Pick View Plus
- A larger champion grid with tiers, position icons and buff (green) / nerf (red) name colors.
- Hover a champion for an 8-axis stat radar. A bottom panel shows every stat and the skill cards.
- Pick slots become large splash cards. Splash art is not bundled: use art pack mods or your own PNGs.

### View Plus (Integrated)
- Roster, Coaching Staff and Recruitment get ability columns, colored by value.
- Training: Bulk Champ Training sets each lane's top-tier champions in one click.
- Facilities: Restock All / Produce New for merchandise.
- Champ Info: Assign Custom Tiers fills S-D tiers from champion stats, with adjustable settings.

### Mod List Reorder
- Reorder the Mod Manager list with Ctrl + Up / Down. The order is remembered.
- Display only: load order, gameplay and saves are not affected.

## VR

### TFM2 VR
- Play in a PC VR headset (OpenXR). Tested with Quest 3 + Air Link.
- Matches stand on a 3D table you can grab, turn and zoom. Every other screen opens on a big curved screen.
- The viewer takes the game's own picture, so the game itself runs exactly as usual.

## Known limitations

- Built for 0.7.4. On any other game version the game turns these mods off automatically. I update them after each patch.
- Both View Plus mods are ported from daram2's (다람이) originals. If you used the old standalone View Plus mods, disable them first.
- AI disclosure: these mods and their descriptions were made with the help of AI (LLM) tools.
- Bug reports and feedback are welcome in this thread or in each Workshop item's comments.
