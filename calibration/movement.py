"""Reproduce the traffic diagnostics for a given simulator and season file."""
import math
from pathlib import Path
import random
import subprocess
import sys


def measure(binary, game, matches=30):
    profiles = [line.split()[1] for line in Path(game).read_text().splitlines()
                if line.startswith('robot ')]
    rng = random.Random(42)
    contact = slow = total = 0
    for seed in range(matches):
        team = ','.join(rng.choices(profiles, k=6))
        trace = subprocess.check_output([binary, game, '1', str(seed), team], text=True)
        for line in trace.splitlines()[1:]:
            row = line.split(',')
            total += 1
            contact += row[10] == 'true'
            slow += row[9] == 'drive' and math.hypot(float(row[6]), float(row[7])) < .15
    print(f'{game}: contact {100*contact/total:.2f}%, slow drive {100*slow/total:.2f}%')


if __name__ == '__main__':
    for path in sys.argv[2:]:
        measure(sys.argv[1], path)
