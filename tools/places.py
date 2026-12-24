"""Makes data/places.z and data/villages/ from GeoNames (geonames.org, CC BY 4.0).

    python3 tools/places.py FOLDER

FOLDER holds, from https://download.geonames.org/export/dump/: cities500.txt,
admin1CodesASCII.txt, admin2Codes.txt, countryInfo.txt, and IN.txt, NP.txt and
the others of VILLAGES. src/places.rs reads what this writes.
"""

import struct
import sys
import zlib
from pathlib import Path

# Countries where many keep a panchang get every village, in a file of their own.
VILLAGES = "IN NP BD LK PK BT MU FJ GY TT SR".split()
# Not parts of a city, nor places that are gone.
SKIP = {"PPLX", "PPLH", "PPLQ", "PPLW", "PPLCH"}

folder = Path(sys.argv[1])


def table(name):
    for line in (folder / name).read_text("utf8").splitlines():
        if line and line[0] != "#":
            yield line.split("\t")


countries = {f[0]: f[4].replace(",", "") for f in table("countryInfo.txt")}
regions = {f[0]: f[1] for f in table("admin1CodesASCII.txt")}
districts = {f[0]: f[2].removesuffix(" District").removeprefix("District ") for f in table("admin2Codes.txt")}


def indic(name):
    return all(0x900 <= ord(c) < 0xD80 or c in " -\u200c\u200d" for c in name)


def area(f, name, district):
    parts = [regions.get(f"{f[8]}.{f[10]}", "")]
    if district:
        parts.insert(0, districts.get(f"{f[8]}.{f[10]}.{f[11]}", ""))
    return ", ".join([p for p in dict.fromkeys(parts) if p and p not in (name, countries[f[8]])] + [countries[f[8]]])


def write(path, rows, names_of):
    """Each row is a line of GeoNames; the first one of a name and area stays."""
    seen, names, areas, zones, points = set(), [], {}, {}, []
    for f in rows:
        name, where, also = names_of(f)
        if (name, where) in seen:
            continue
        seen.add((name, where))
        known = {name.lower()}
        also = [a for a in map(str.lower, also) if a and not (a in known or known.add(a))]
        names.append("\t".join([name] + also))
        lat, lon = round(float(f[4]) * 1e4), round(float(f[5]) * 1e4)
        points.append((lat, lon, areas.setdefault(where, len(areas)), zones.setdefault(f[17], len(zones))))
    text = "\n".join(["\t".join(zones), "\t".join(areas)] + names).encode()
    columns = b"".join(struct.pack(f"<{len(points)}{kind}", *c) for kind, c in zip("iiHH", zip(*points)))
    packed = zlib.compress(struct.pack("<II", len(text), len(points)) + text + columns, 9)
    Path(path).write_bytes(packed)
    print(f"{path}: {len(points)} places, {len(areas)} areas, {len(packed) / 1e6:.2f} MB")


# The towns of the world, big ones first.
towns = [f for f in table("cities500.txt") if f[7] not in SKIP and f[8] in countries and f[17]]
towns.sort(key=lambda f: -int(f[14] or 0))
# Delhi is also called New Delhi, but that is a city of its own.
cities = {(f[2].lower(), f[8]) for f in towns if int(f[14] or 0) >= 100_000}
same, twice = set(), set()
for f in towns:
    key = (f[1], f[8], f[10])
    (twice if key in same else same).add(key)


def town(f):
    ours = f[8] in VILLAGES
    # Plain letters there: Birganj, not Birgañj.
    name = f[2] if ours else f[1]
    # To search for: plain letters, the scripts of India, and for big cities
    # old names and short ones, like Benares and KTM.
    big = ours or int(f[14] or 0) >= 100_000

    def useful(a):
        return indic(a) or big and a.isascii() and a[:1].isupper() and (len(a) > 3 or a.isupper() and len(a) == 3)

    also = [f[1], f[2]] + [a for a in f[3].split(",") if a and useful(a) and (a.lower(), f[8]) not in cities]
    return name, area(f, name, ours or (f[1], f[8], f[10]) in twice), also


write("data/places.z", towns, town)

known = {f[0] for f in towns}
for code in VILLAGES:
    # Nepal's municipalities are what people there call their town.
    def wanted(f):
        return f[6] == "P" and f[7] not in SKIP or code == "NP" and f[7] == "ADM3"

    rows = [f for f in table(f"{code}.txt") if wanted(f) and f[0] not in known and f[2] and f[17]]
    rows.sort(key=lambda f: (f[6] == "P", -int(f[14] or 0), f[2]))
    write(f"data/villages/{code}.z", rows, lambda f: (f[2], area(f, f[2], True), [a for a in f[3].split(",") if a and indic(a)]))
