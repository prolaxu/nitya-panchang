"""Draws ui/assets/moon.png (the Moon at each of the 30 tithis, side by side)
and the app's icon. Run it from the project's folder; it needs only Python."""

import math
import struct
import zlib


def png(path, width, height, pixel):
    rows = bytearray()
    for y in range(height):
        rows.append(0)
        for x in range(width):
            rows += bytes(max(0, min(255, round(c))) for c in pixel(x, y))

    def chunk(kind, data):
        body = kind + data
        return struct.pack(">I", len(data)) + body + struct.pack(">I", zlib.crc32(body))

    head = struct.pack(">IIBBBBB", width, height, 8, 6, 0, 0, 0)
    with open(path, "wb") as f:
        f.write(b"\x89PNG\r\n\x1a\n" + chunk(b"IHDR", head))
        f.write(chunk(b"IDAT", zlib.compress(bytes(rows), 9)) + chunk(b"IEND", b""))


def mix(a, b, t):
    t = max(0.0, min(1.0, t))
    return [p + (q - p) * t for p, q in zip(a, b)]


SEAS = [(-0.35, -0.35, 0.30), (0.25, -0.40, 0.22), (0.42, -0.05, 0.20), (-0.45, 0.15, 0.28), (0.05, 0.05, 0.16), (-0.1, 0.5, 0.18)]
LIT, SEA, SHADE = (250, 240, 214), (222, 208, 178), (58, 63, 122)


def moon(u, v, angle, soft):
    """The color at (u, v) of a moon of radius 1, `angle` past new."""
    r = math.hypot(u, v)
    color = list(LIT)
    for x, y, size in SEAS:
        color = mix(color, SEA, (size - math.hypot(u - x, v - y)) / 0.12)
    # The edge of the light is half an ellipse; the waxing Moon is lit on the right.
    edge = math.sqrt(max(0.0, 1 - v * v)) * math.cos(angle)
    side = u - edge if angle <= math.pi else -edge - u
    color = mix(SHADE, color, side / soft + 0.5)
    return color + [255 * max(0.0, min(1.0, (1 - r) / soft + 0.5))]


F = 144
png(
    "ui/assets/moon.png",
    F * 30,
    F,
    lambda x, y: moon(
        (x % F + 0.5 - F / 2) / (F / 2 - 2),
        (y + 0.5 - F / 2) / (F / 2 - 2),
        2 * math.pi * (x // F + 0.5) / 30,
        2 / (F / 2),
    ),
)


def icon(x, y, n=256):
    u, v = (x + 0.5 - n / 2) / (n / 2), (y + 0.5 - n / 2) / (n / 2)
    q = [max(0.0, abs(c) - 0.58) for c in (u, v)]
    inside = max(0.0, min(1.0, (0.36 - math.hypot(*q)) * n / 2 + 0.5))
    color = mix((43, 49, 122), (22, 25, 66), (v + 1) / 2)
    sun = (0.30 - math.hypot(u - 0.18, v + 0.06)) * n / 2 + 0.5
    disc = (0.60 - math.hypot(u, v)) * n / 2 + 0.5
    bite = (0.50 - math.hypot(u - 0.18, v + 0.06)) * n / 2 + 0.5
    color = mix(color, LIT, min(1, max(0, disc)) * (1 - min(1, max(0, bite))))
    color = mix(color, (240, 164, 32), sun)
    return color + [255 * inside]


png("ui/assets/icon.png", 256, 256, icon)
