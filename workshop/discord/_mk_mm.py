# 디스코드 #mod-showcase: Mod Manager (Folders) 추가분 원고 + 붙여넣기 js (2026-12-10)
import io, json

s = io.open('_080_first.txt', encoding='utf-8').read()


def rep(a, b):
    global s
    assert s.count(a) == 1, a
    s = s.replace(a, b)


rep('All 16 of my mods and tools are on the Workshop, built for **0.8.0**. Each is a separate item; subscribe only to what you want. Details: each Workshop page.',
    'All 17 of my mods and tools are on the Workshop, built for **0.8.0**. Each is a separate item; subscribe to what you want.')
rep('- [Mod List Reorder](<https://steamcommunity.com/sharedfiles/filedetails/?id=3846486307>)\n',
    '- [Mod Manager (Folders)](<https://steamcommunity.com/sharedfiles/filedetails/?id=3853602895>)\n'
    '- [Mod List Reorder](<https://steamcommunity.com/sharedfiles/filedetails/?id=3846486307>)\n')
rep(' - standalone match replayer / simulator, not a mod', ' - standalone replayer / simulator, not a mod')
rep('*AI disclosure: these mods and this post were made with the help of AI (LLM) tools.*',
    '*Made with the help of AI (LLM) tools.*')
first = s

n = ('**New mod: Mod Manager (Folders)**\n'
     'The **Mods** button on the title screen now opens a mod list with folders:\n'
     '• Create folders and folders inside folders; drag mods and folders around.\n'
     '• Turn a whole folder on or off with one click.\n'
     '• Reorder with ▲ / ▼ (or Ctrl + Up / Down).\n'
     '• Rename mods for display only (F2) - the mod files are not touched, and search finds both names.\n'
     '• Closing the window reminds you to restart if you changed which mods are on.\n'
     "Press F8 on the title screen to switch back to the game's own mod list. English and Korean follow the game language. "
     'Your folders are kept in `ModData' + chr(92) + "tfm2_mod_manager` in the game folder, so Workshop updates don't reset them. "
     "You don't need Mod List Reorder with this one.\n\n"
     'Workshop: <https://steamcommunity.com/sharedfiles/filedetails/?id=3853602895>\n'
     'Zip & source: <https://github.com/kikiki8710-cpu/tfm2-sub-mods/releases/tag/game-0.8.0>')

JS = ('(()=>{const t=%s;const dt=new DataTransfer();dt.setData("text/plain",t);'
      'document.activeElement.dispatchEvent(new ClipboardEvent("paste",{clipboardData:dt,bubbles:true,cancelable:true}));'
      'return document.activeElement.getAttribute("role")+" "+t.length})()')
for name, t in (('_mm_first', first), ('_mm_n', n)):
    bad = [hex(ord(c)) for c in t if ord(c) < 32 and c != '\n']
    assert not bad, (name, bad)
    assert len(t) <= 2000, (name, len(t))
    io.open(name + '.txt', 'w', encoding='utf-8', newline='\n').write(t)
    io.open(name + '.js', 'w', encoding='utf-8', newline='\n').write(JS % json.dumps(t, ensure_ascii=False))
    print(name, len(t), t.count('steamcommunity'))
