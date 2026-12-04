"""Build the Morgard cannon frames and comparison sheets with Pillow."""

import json
from collections import Counter

from PIL import Image, ImageChops

from prepare_art import ANIMS, BLUE, FLASH, OUT, RED, STEEL, TEAMS, montage, vanilla

CANVAS = (36, 30)
ANCHOR = (18, 29)
BALL_CANVAS = (9, 9)
BALL_ANCHOR = (4, 4)
BALL_COUNT = 3
PADDING = (1, 1)

# The collar follows the muzzle through the cart bob, aiming, and recoil.
COLLARS = {
    "idle": ((25, 14),),
    "run": ((25, 14), (25, 13), (25, 14), (25, 13)),
    "attack": ((25, 13), (25, 14), (23, 14), (25, 14)),
    "dead": ((25, 15), (19, 18), (26, 20)),
}


def glow_ring(mask):
    expanded = Image.new("L", mask.size)
    for dx, dy in ((0, -1), (-1, 0), (1, 0), (0, 1)):
        expanded.paste(255, (dx, dy, dx + mask.width, dy + mask.height), mask)
    return ImageChops.subtract(expanded, mask)


def palette(image):
    return Counter(pixel[:3] for pixel in image.get_flattened_data() if pixel[3])


def learn_glow(comparison):
    learned = []
    for team in TEAMS:
        (normal, _, morgard), _ = comparison[team]
        normal_colors = palette(normal)
        introduced = [(color, count) for color, count in palette(morgard).items()
                      if color not in normal_colors]
        outline, rose, plum = (color for color, _ in sorted(
            introduced, key=lambda entry: entry[1], reverse=True))

        # Pad the crop because the vanilla outline reaches its bottom edge.
        padded = Image.new("RGBA", (morgard.width + 2, morgard.height + 2))
        padded.paste(morgard, (1, 1))
        colors = padded.get_flattened_data()
        core_mask = Image.new("L", padded.size)
        core_mask.putdata([alpha if (r, g, b) != outline else 0
                           for r, g, b, alpha in colors])
        outline_mask = Image.new("L", padded.size)
        outline_mask.putdata([alpha if (r, g, b) == outline else 0
                              for r, g, b, alpha in colors])
        if ImageChops.difference(glow_ring(core_mask), outline_mask).getbbox():
            raise ValueError(f"The {team} melee glow differs from a one-pixel ring")
        learned.append((outline, rose, plum))
    if learned[0] != learned[1]:
        raise ValueError("The teams use different Morgard glow palettes")
    return learned[0]


def with_glow(body, color):
    result = Image.new("RGBA", body.size)
    result.paste((*color, 255), (0, 0, *body.size), glow_ring(body.getchannel("A")))
    result.alpha_composite(body)
    return result


def cannon_frame(source, team, anim, index, glow):
    outline, rose, plum = glow
    dark, shade, paint, highlight = BLUE if team == "blue" else RED
    art = source.copy()
    top = source.getbbox()[1]
    cap = source.crop((0, top, source.width, top + 1))
    cap_left = cap.getbbox()[0]
    art.paste(cap, (0, top - 1))
    art.paste(source.crop((0, top + 1, source.width, top + 2)), (0, top))

    pixels = art.load()
    firing = anim == "attack" and index == 1
    for y in range(top, art.height):
        for x in range(art.width):
            color = pixels[x, y][:3]
            if firing and color == FLASH[0]:
                pixels[x, y] = (*outline, 255)
            elif y == top and x >= cap_left + 2 and color in (shade, paint):
                pixels[x, y] = (*rose, 255)
            elif y >= 18 and color == highlight:
                pixels[x, y] = (*rose, 255)
            elif y >= 19 and x >= 20 and color in (dark, shade):
                pixels[x, y] = (*plum, 255)
            elif top + 6 <= y <= min(top + 9, 17) and cap_left - 4 <= x <= cap_left - 2:
                if color in (dark, shade):
                    pixels[x, y] = (*plum, 255)
                elif color == paint and y >= top + 8:
                    pixels[x, y] = (*rose, 255)

    collar_x, collar_y = COLLARS[anim][index]
    for row, colors in enumerate(((plum, plum), (rose, rose), (rose, plum), (plum, plum))):
        for column, color in enumerate(colors):
            x, y = collar_x + column, collar_y + row
            if pixels[x, y][:3] in STEEL[:3]:
                pixels[x, y] = (*color, 255)

    body = Image.new("RGBA", CANVAS)
    body.paste(art, PADDING)
    return with_glow(body, outline)


def projectile_frame(source, team, glow):
    outline, rose, _ = glow
    glint = (BLUE if team == "blue" else RED)[-1]
    body = source.copy()
    body.putdata([(*outline, 255) if pixel == (*glint, 255) else pixel
                  for pixel in source.get_flattened_data()])
    return with_glow(body, rose)


def save_sprite(filename, sprite, size, anchor):
    alpha = set(sprite.getchannel("A").get_flattened_data())
    if sprite.size != size or alpha != {0, 255} or len(palette(sprite)) > 24:
        raise ValueError(f"Unexpected sprite size, alpha, or palette in {filename}")
    sprite.save(OUT / filename)
    return {"size": list(size), "anchor": list(anchor)}


def load_frame(team, suffix):
    with Image.open(OUT / f"cannon_{team}_{suffix}.png") as source:
        return source.convert("RGBA")


def update_manifest(entries):
    path = OUT / "sprite_manifest.json"
    original = path.read_bytes()
    manifest = json.loads(original)
    if all(manifest.get(filename) == entry for filename, entry in entries.items()):
        return
    manifest.update(entries)
    newline = "\r\n" if b"\r\n" in original else "\n"
    path.write_bytes((json.dumps(manifest, indent=2) + "\n").replace("\n", newline).encode("utf-8"))


def main():
    comparison = vanilla()
    glow = learn_glow(comparison)
    entries = {}
    idle_rows = []
    animation_rows = []
    frame_labels = [f"{anim.upper()} {i + 1}" for anim, count in ANIMS.items()
                    for i in range(count)]
    frame_labels.extend(f"BALL {i + 1}" for i in range(BALL_COUNT))

    for team in TEAMS:
        normal_frames, morgard_frames = [], []
        for anim, count in ANIMS.items():
            for index in range(count):
                suffix = f"{anim}_{index}"
                normal = load_frame(team, suffix)
                morgard = cannon_frame(normal, team, anim, index, glow)
                filename = f"cannon_{team}_morgard_{suffix}.png"
                entries[filename] = save_sprite(filename, morgard, CANVAS, ANCHOR)
                normal_frames.append(normal)
                morgard_frames.append(morgard)

        for index in range(BALL_COUNT):
            suffix = f"projectile_{index}"
            normal = load_frame(team, suffix)
            morgard = projectile_frame(normal, team, glow)
            filename = f"cannon_{team}_morgard_{suffix}.png"
            entries[filename] = save_sprite(filename, morgard, BALL_CANVAS, BALL_ANCHOR)
            normal_frames.append(normal)
            morgard_frames.append(morgard)

        (_, ranged, melee_morgard), _ = comparison[team]
        idle_rows.append((team.upper(), [ranged, melee_morgard, normal_frames[0], morgard_frames[0]]))
        animation_rows.extend(((f"{team.upper()} CANNON", normal_frames),
                               (f"{team.upper()} MORGARD", morgard_frames)))

    montage(idle_rows, ("VANILLA RANGE IDLE", "VANILLA MELEE MORGARD (REFERENCE)",
                        "CANNON IDLE", "MORGARD CANNON IDLE"), "morgard_preview.png")
    montage(animation_rows, frame_labels, "morgard_anim_preview.png", append_projectiles=True)
    update_manifest(entries)


if __name__ == "__main__":
    main()
