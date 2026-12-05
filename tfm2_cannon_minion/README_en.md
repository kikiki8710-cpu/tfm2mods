# Cannon Minions (tfm2_cannon_minion)

League of Legends-style cannon (siege) minions for Teamfight Manager 2 5v5 matches.

## What it does
- Every 3rd minion wave brings one extra cannon cart in each lane (every 2nd wave from 5:00, every wave from 8:00).
  LoL uses 15:00 / 25:00, but matches here usually end in 6-12 minutes, so the defaults are shorter.
  Everything can be changed in the settings file (15 and 25 = LoL timing).
- A cannon has its own sprite, 1.8x the attack and 3x the health of a ranged minion, and +20 armor / magic resist.
- With the Morgard buff, a cannon turns pink and gets 50000 more range (towers reach 75000), so it hits towers from outside their range.
- The gold for killing a cannon can be set to an exact amount (default: same as a ranged minion).
- With the Inhibitors mod (v0.3.0 or later): in a lane whose enemy inhibitor is down, the super minion takes the cannon's place, like LoL.

## Install
1. Unzip and put the `tfm2_cannon_minion` folder into the game's `mods` folder.
2. Start the game, enable the mod in the mod settings (accept the code mod warning), and restart the game.

## Settings
`config/cannon_minion.cfg` (open with Notepad; comments in English and Korean). Restart the game after editing.
Delete the file to get the defaults back. Main settings:
- `cannon_every_early` / `_mid` / `_late` = 3 / 2 / 1 waves (0 = never in that phase)
- `cannon_mid_min` = 5, `cannon_late_min` = 8 (match clock minutes; decimals like 4.5 are fine; 15 and 25 = LoL timing)
- `cannon_attack_pct` = 80, `cannon_hp_pct` = 200, `cannon_defence` = 20, `cannon_magic_resist` = 20, `cannon_size_pct` = 20
- `cannon_morgard_range` = 50000 (0 = no extra range)
- `cannon_gold` = -1 (exact gold for killing a cannon; -1 = same as a ranged minion; only the last hitter gets it, with the game's usual position rule)
- `yield_to_super` = 1 (no cannon in a wave that brings an inhibitor-mod super minion; 0 = always add the cannon)

When this settings file is first created, cannon settings from the Inhibitors mod's settings file
(`mods\tfm2_inhibitor\config\inhibitor.cfg`) are copied over if present.

## With the Inhibitors mod
- Cannon minions were part of the Inhibitors mod v0.2.1-v0.2.4 and moved to this mod in Inhibitors v0.3.0.
- With Inhibitors v0.2.4 or older you get twice the cannons. Update the Inhibitors mod to v0.3.0 or later,
  or set `cannon_minion = 0` in its settings file. `cannon_minion_status.txt` tells you when this happens.

## Notes
- Built for game 0.8.0. On other versions the game turns the mod off.
- Only 5v5 matches change. 2v2, 3v3 and the tutorial stay vanilla.
- If no cannons appear, open `cannon_minion_status.txt` in the mod folder: it names the reason.
- Code mod (native DLL), Windows only.
