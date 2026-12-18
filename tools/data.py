"""Validate human-editable design JSON and emit the typed JSON arrays used by Rust."""
import argparse
import json
import math
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
SOURCE = ROOT / "data/design.json"
OUTPUT = ROOT / "crates/echo-core/data"
KINDS = ("Sentinel", "Wraith", "HollowKing")
REALMS = ("Living", "Hollow")
STATS = ("hp", "speed", "reach", "damage", "tell", "recover")
BALANCE = ("buffer regen light_cost heavy_cost dash_cost parry_cost light_damage "
           "finisher_damage heavy_damage light_reach heavy_reach light_windup "
           "light_active light_recovery heavy_windup heavy_active heavy_recovery").split()


def require(ok, path, reason):
    if not ok:
        raise ValueError(f"{path}: {reason}")


def unique(pairs):
    result = {}
    for key, value in pairs:
        require(key not in result, key, "duplicate key")
        result[key] = value
    return result


def keys(obj, fields, path):
    require(type(obj) is dict, path, "expected object")
    require(set(obj) == set(fields), path, f"expected exactly {list(fields)}")


def array(value, n, path):
    require(type(value) is list and len(value) == n, path, f"expected {n} entries")
    return value


def number(value, path, low=0.0001, high=10000):
    require(type(value) in (int, float) and math.isfinite(value)
            and low <= value <= high, path, f"expected finite number in [{low}, {high}]")
    return float(value)


def point(value, path):
    x, z = array(value, 2, path)
    return [number(x, path, -7.6, 7.6), number(z, path, -5.4, 6.4)]


def table(obj, fields, path, low=0.0001):
    keys(obj, fields, path)
    return [number(obj[key], f"{path}.{key}", low) for key in fields]


def compile_tables(design):
    keys(design, ("regions", "enemies", "balance", "king_stage_delta"), "design")
    enemies = design["enemies"]
    keys(enemies, KINDS, "enemies")
    stats = [table(enemies[k], STATS, k) for k in KINDS]
    delta = table(design["king_stage_delta"], STATS[1:], "king_stage_delta", -10000)
    for stage in (1, 2, 3):
        for base, change in zip(stats[2][1:], delta):
            number(base + stage * change, f"king stage {stage}")
    out = dict(enemies=stats, king_delta=delta,
               balance=table(design["balance"], BALANCE, "balance"),
               text=[], walls=[], roster=[], sites=[], spawns=[])
    names = set()
    for i, region in enumerate(array(design["regions"], 3, "regions")):
        path = f"regions[{i}]"
        keys(region, "name lore walls seals secret shrine first foes".split(), path)
        text = [region["name"], region["lore"]]
        for item in text:
            require(type(item) is str and item.strip() and item.isprintable(), path, "invalid text")
        require(text[0] not in names, path, "duplicate region")
        names.add(text[0])
        out["text"].append(text)
        walls = []
        for w in array(region["walls"], 2, path + ".walls"):
            keys(w, ("x", "z", "width", "depth"), path + ".wall")
            x, z = point([w["x"], w["z"]], path + ".wall")
            width, depth = (number(w[k], path + "." + k) for k in ("width", "depth"))
            require(abs(x) + width/2 + .33 <= 7.6 and z-depth/2-.33 >= -5.4
                    and z+depth/2+.33 <= 6.4, path, "wall cuts off detour")
            walls.append([x, z, width, depth])
        out["walls"].append(walls)

        def clear(pos, realm):
            x, z, width, depth = walls[realm]
            require(abs(pos[0]-x) >= width/2 + .32 or abs(pos[1]-z) >= depth/2 + .32,
                    path, f"blocked point {pos} in {REALMS[realm]}")

        sites = [point(p, path + ".seal") for p in array(region["seals"], 2, path)]
        sites += [point(region[k], path + "." + k) for k in ("secret", "shrine")]
        for realm in range(2):
            clear(sites[realm], realm)
            clear(sites[3], realm)
            clear([0, 4], realm)
        clear(sites[2], 1)
        out["sites"].append(sites)
        order = (None, *REALMS)
        require(region["first"] in order, path, "unknown first realm")
        codes, positions, kings = [order.index(region["first"])], [], 0
        for foe in array(region["foes"], 3, path + ".foes"):
            keys(foe, ("kind", "realm", "position"), path + ".foe")
            require(foe["kind"] in KINDS and foe["realm"] in REALMS, path, "unknown kind or realm")
            realm = REALMS.index(foe["realm"])
            codes.append(realm * len(KINDS) + KINDS.index(foe["kind"]))
            positions.append(point(foe["position"], path + ".foe.position"))
            clear(positions[-1], realm)
            if foe["kind"] == "HollowKing":
                kings += 1
                require(realm == 0, path, "boss starts in Living")
        require(kings == int(i == 2), path, "exactly one king in the final region only")
        out["roster"].append(codes)
        out["spawns"].append(positions)
    return out


def generate(check=False, source=SOURCE, output=OUTPUT):
    design = json.loads(source.read_text(encoding="utf-8"), object_pairs_hook=unique)
    tables = compile_tables(design)
    if not check:
        output.mkdir(exist_ok=True, parents=True)
    for key, values in tables.items():
        dest = output / (key + ".json")
        body = json.dumps(values, ensure_ascii=False, allow_nan=False) + "\n"
        if check:
            require(dest.exists() and dest.read_bytes() == body.encode(), dest, "stale or missing")
        else:
            dest.write_bytes(body.encode())


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--check", action="store_true")
    generate(parser.parse_args().check)
