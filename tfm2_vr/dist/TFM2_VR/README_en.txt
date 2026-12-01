TFM2 VR 0.1.1 - Teamfight Manager 2 in a PC VR headset
========================================================

TFM2 VR shows Teamfight Manager 2 inside a PC VR headset.
It takes the game's own picture and draws it in VR, so the game itself runs as usual.

- Matches: the arena stands on a table in 3D. Grab it to move, turn and resize it.
- Title screen, management screens, ban/pick: a large curved screen in front of you.
  Windows and buttons pop out slightly.
- Ban/pick card animations fly out toward you in VR.
- The game is not changed. Saves and match results stay exactly the same.


What you need
-------------
- Windows 10/11, 64-bit
- Teamfight Manager 2 on Steam, version **0.7.4**
  (on any other version the game turns this mod off automatically)
- A PC VR headset with an OpenXR runtime
    * Tested: Quest 3 with Air Link.
    * Quest Link (cable), Virtual Desktop and SteamVR headsets (Index etc.)
      should work too, but are not tested.
    * Standalone Quest (no PC) does not work.
- Microsoft Visual C++ Redistributable (x64), if the program does not start.


Install (once)
--------------
1. Extract the zip anywhere (it does not have to be the game folder).
2. Close the game and run `Install_Bridge.bat`.
   It finds the game folder and puts the mod into `mods\tfm2_vr_bridge`.
   If it cannot find the game, copy the whole `bridge\tfm2_vr_bridge` folder
   into `<game folder>\mods\` yourself.
3. Start the game, enable **TFM2 VR** in the Mods menu, and restart the game.
   (Accept the Code Mod Warning.)


Run
---
1. Connect the headset to the PC (Air Link, Link, ...). The headset's PC app
   must be the PC's "default OpenXR runtime".
   (Meta app: Settings > General > OpenXR Runtime, SteamVR: Settings > OpenXR)
2. Run `TFM2_VR.bat`. The game starts through Steam by itself.
   If the game is already running, VR attaches to it.
3. To quit, close the game or the black window.


Controls
--------
Point with the controller laser. It works like a mouse.

| Button  | Pointing at a window | Pointing at nothing                         |
|---------|----------------------|---------------------------------------------|
| Trigger | Click                | Grab the table (screen)                     |
| Grip    | Grab the table       | Grab the table                              |
| Stick   | Scroll               | Left: distance/height  Right: turn/size     |
| A / X   | Re-center            |                                             |
| B / Y   | Open/close keyboard  |                                             |

- Grab with both hands and pull apart or turn to change size and direction.
- The small panel at the bottom left: Curved <-> Flat screen, Re-center, Keyboard.
  The screen shape you pick is saved in `play_settings.txt`.


Language
--------
VR text (status messages, buttons, keyboard) follows the game's language setting:
Korean if the game is in Korean, English otherwise.
To force it, set `lang = en` (or `ko`, `auto`) in `viewer.toml`.
Game screens are drawn by the game, so they always match the game's language.


FAQ
---
- Black screen / only the game starts and VR is empty
  -> Check that TFM2 VR is enabled in the game's Mods menu.
  -> Check that the headset app is the default OpenXR runtime.
- "Windows protected your PC" warning
  -> The program is not signed. Click "More info > Run anyway".
- The game was updated
  -> When the game version changes, the mod turns off. Get the build for the new version.
- If something goes wrong, please send the newest file in `_tmp\logs`.
- Most other mods show up as they are. Modded champions look exactly as the game draws them.


Uninstall
---------
- Delete `<game folder>\mods\tfm2_vr_bridge`.
- Delete the folder you extracted this zip into.
- Temporary files the game uses to hand pictures over: `%LOCALAPPDATA%\tfm2_vr`


Notes
-----
- Unofficial fan mod. Not affiliated with the game's developer.
- `openxr_loader.dll` is the Khronos Group OpenXR loader (Apache License 2.0).
