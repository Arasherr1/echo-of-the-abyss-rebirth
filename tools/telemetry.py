"""Summarize local JSONL from scripted or manually recorded playtests."""
import argparse
import csv
import json
import math
import sys
from collections import defaultdict
from pathlib import Path

from balance import summarize


def analyze(lines):
    groups = defaultdict(list)
    for line_no, line in enumerate(lines, 1):
        row = json.loads(line)
        if not (isinstance(row, dict)
                and all(isinstance(row.get(k), str) and row[k].strip()
                        for k in ("scenario", "policy"))
                and row.get("outcome") in ("win", "loss", "timeout")
                and type(row.get("ticks")) is int and row["ticks"] > 0
                and type(row.get("damage")) in (int, float)
                and math.isfinite(row["damage"]) and row["damage"] >= 0
                and type(row.get("starved")) is int and row["starved"] >= 0):
            raise ValueError(f"invalid combat record on line {line_no}")
        groups[row["scenario"], row["policy"]].append(row)
    if not groups:
        raise ValueError("no combat events")
    return [summarize(rows) for rows in groups.values()]


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("log", type=Path)
    with parser.parse_args().log.open(encoding="utf-8") as source:
        rows = analyze(source)
    writer = csv.DictWriter(sys.stdout, fieldnames=rows[0], lineterminator="\n")
    writer.writeheader()
    writer.writerows(rows)
