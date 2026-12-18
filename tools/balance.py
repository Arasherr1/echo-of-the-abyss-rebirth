"""Seeded combat-only trials, matched by scenario and seed across policies."""
import argparse
import csv
import json
import random
import sys
from contextlib import nullcontext
from pathlib import Path
from statistics import mean

from echo_py import FIXED_DT, REGION_COUNT, Trial, region

POLICIES = ("mash-light", "parry-timer", "dash-dodge")
CASES = [(i, False, region(i)["name"]) for i in range(REGION_COUNT)]
CASES.append((REGION_COUNT - 1, True, "Hollow King alone"))
HZ = round(1 / FIXED_DT)
LIMIT = 45 * HZ


def fight(case, policy, seed):
    if policy not in POLICIES:
        raise ValueError("unknown policy")
    index, boss, scenario = case
    trial = Trial(index, boss)
    initial_hp = trial.journey.health
    rng = random.Random(seed)
    # Match start delay, input cadence and timing error across the three bots.
    ready = rng.randrange(0, 61)
    cadence = rng.randrange(4, 25)
    defensive_window = rng.uniform(.07, .23)
    approach = rng.uniform(.55, 1.)
    for tick in range(LIMIT):
        dx, dz, distance, tell, shift, recovery, _ = trial.observe()
        move = (0., 0.)
        action = None
        press = tick >= ready and (tick - ready) % cadence == 0
        if tick >= ready and shift:
            # Keep moving toward the start if the destination is obstructed.
            x, z = trial.fighter.position
            move = (-x, 4 - z)
        elif tick >= ready:
            if distance > .01:
                speed = approach if distance > .65 else .01
                move = (speed * dx / distance, speed * dz / distance)
            if press:
                if policy == "mash-light":
                    if distance <= 2.15:
                        action = "light"
                elif 0 <= tell <= defensive_window and recovery <= .12:
                    if policy == "dash-dodge":
                        action = "dash"
                        move = (-move[1], move[0])
                    else:
                        action = "parry"
                elif (tell < 0 or tell > .34) and distance <= 1.7 and recovery <= .1:
                    action = "light"
        result = trial.step(move, action, shift and press)
        if result:
            break
    return dict(scenario=scenario, policy=policy, seed=seed, ticks=tick + 1,
                outcome={0: "timeout", 1: "win", -1: "loss"}[result],
                damage=initial_hp - trial.journey.health, starved=trial.starved)


def summarize(rows):
    wins = [r["ticks"] / HZ for r in rows if r["outcome"] == "win"]
    return dict(scenario=rows[0]["scenario"], policy=rows[0]["policy"],
                fights=len(rows), wins=len(wins),
                timeouts=sum(r["outcome"] == "timeout" for r in rows),
                win_pct=round(100 * len(wins) / len(rows), 3),
                ttk_s=round(mean(wins), 3) if wins else None,
                damage=round(mean(r["damage"] for r in rows), 3),
                starved=round(mean(r["starved"] for r in rows), 3))


def study(count, seed, log=None):
    if count < 1:
        raise ValueError("count must be positive")
    for case in CASES:
        for policy in POLICIES:
            rows = [fight(case, policy, seed + n) for n in range(count)]
            if log:
                log.writelines(json.dumps(row, allow_nan=False) + "\n" for row in rows)
            yield dict(first_seed=seed, **summarize(rows))


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--count", type=int, default=2000, help="fights per scenario and policy")
    parser.add_argument("--seed", type=int, default=271828)
    parser.add_argument("--log", type=Path, help="optional per-fight JSONL output")
    options = parser.parse_args()
    with options.log.open("w", encoding="utf-8") if options.log else nullcontext() as log:
        for i, row in enumerate(study(options.count, options.seed, log)):
            if i == 0:
                writer = csv.DictWriter(sys.stdout, fieldnames=row, lineterminator="\n")
                writer.writeheader()
            writer.writerow(row)
            sys.stdout.flush()


if __name__ == "__main__":
    main()
