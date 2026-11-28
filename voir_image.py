"""Reconstruit les images envoyées par la carte et les enregistre en BMP.

La carte écrit les images dans la sortie de `cargo run` (et donc dans output.log) :
    IMAGE DEBUT 320 240              photo complète, RGB565
    L [1f, a2, ...]                  une ligne par rangée (2 octets par pixel,
    ...                              octet de poids fort en premier)
    IMAGE FIN
    PETITE IMAGE DEBUT 32 24         petite image, niveaux de gris
    G [80, 7f, ...]                  une ligne par rangée (1 octet par pixel)
    ...
    PETITE IMAGE FIN

Utilisation, dans le dossier du projet (après avoir arrêté `cargo run` avec Ctrl+C) :
    python voir_image.py              (lit output.log)
    python voir_image.py autre.log

Écrit image.bmp (photo complète) et petite_image.bmp (petite image agrandie 10 fois),
pour la dernière image de chaque sorte trouvée dans le fichier, et les ouvre.
"""

import os
import re
import struct
import sys

# Agrandissement de la petite image (sinon 32 x 24 pixels sont invisibles à l'écran)
ZOOM = 10


def read_block(lines, start_re, row_prefix, end_marker):
    """Dernier bloc du fichier : (largeur, hauteur, rangées) ou None s'il n'y en a pas."""
    starts = [i for i, l in enumerate(lines) if re.search(start_re, l)]
    if not starts:
        return None
    start = starts[-1]
    width, height = map(int, re.search(start_re, lines[start]).groups())
    rows = []
    for line in lines[start + 1:]:
        if end_marker in line:
            break
        m = re.search(row_prefix + r" \[(.*)\]", line)
        if m:
            rows.append(bytes(int(v, 16) for v in m.group(1).split(",")))
    if len(rows) != height:
        print(f"Attention : {len(rows)} rangees recues au lieu de {height} (image incomplete ?)")
    return width, height, rows


def rgb565_to_rgb888(high, low):
    p = high << 8 | low
    r = (p >> 11) & 0x1F
    g = (p >> 5) & 0x3F
    b = p & 0x1F
    return r * 255 // 31, g * 255 // 63, b * 255 // 31


def write_bmp(path, width, height, pixel):
    """BMP 24 bits ; pixel(x, y) renvoie (r, g, b). Les rangées d'un BMP sont stockées
    de bas en haut."""
    row_size = (3 * width + 3) // 4 * 4
    data = bytearray()
    for y in range(height - 1, -1, -1):
        line = bytearray()
        for x in range(width):
            r, g, b = pixel(x, y)
            line += bytes((b, g, r))
        line += b"\0" * (row_size - len(line))
        data += line
    header = struct.pack("<2sIHHI", b"BM", 54 + len(data), 0, 0, 54)
    dib = struct.pack("<IiiHHIIiiII", 40, width, height, 1, 24, 0, len(data), 3780, 3780, 0, 0)
    with open(path, "wb") as f:
        f.write(header + dib + data)


def main():
    path = sys.argv[1] if len(sys.argv) > 1 else "output.log"
    with open(path, encoding="utf-8", errors="replace") as f:
        lines = f.read().splitlines()
    written = []

    # (?<!PETITE ) : « IMAGE DEBUT » mais pas « PETITE IMAGE DEBUT »
    full = read_block(lines, r"(?<!PETITE )IMAGE DEBUT (\d+) (\d+)", "L", "IMAGE FIN")
    if full:
        width, height, rows = full

        def pixel(x, y):
            row = rows[y] if y < len(rows) else b""
            if 2 * x + 1 >= len(row):
                return 0, 0, 0
            return rgb565_to_rgb888(row[2 * x], row[2 * x + 1])

        write_bmp("image.bmp", width, height, pixel)
        print(f"Ecrit image.bmp ({width} x {height})")
        written.append("image.bmp")

    small = read_block(lines, r"PETITE IMAGE DEBUT (\d+) (\d+)", "G", "PETITE IMAGE FIN")
    if small:
        width, height, rows = small

        def gray(x, y):
            row = rows[y // ZOOM] if y // ZOOM < len(rows) else b""
            v = row[x // ZOOM] if x // ZOOM < len(row) else 0
            return v, v, v

        write_bmp("petite_image.bmp", width * ZOOM, height * ZOOM, gray)
        print(f"Ecrit petite_image.bmp ({width} x {height}, agrandie {ZOOM} fois)")
        written.append("petite_image.bmp")

    if not written:
        sys.exit(f"Aucune image dans {path}.")
    if hasattr(os, "startfile"):
        for name in written:
            os.startfile(name)


if __name__ == "__main__":
    main()
