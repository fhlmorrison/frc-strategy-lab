"""Wall-clock benchmark of the release CLI, isolated from saved UI replays."""
import argparse
import statistics
import subprocess
import tempfile
import time
from pathlib import Path

ROOT = Path(__file__).resolve().parent
BIN = ROOT / "target/release/frcsim"


def measure(game, work, trials, mode, repeats):
    times = []
    for _ in range(repeats):
        with tempfile.TemporaryDirectory(dir=work) as tmp:
            output = Path(tmp) / "output.csv"
            with output.open("wb") as out:
                start = time.perf_counter()
                subprocess.run([BIN, game, str(trials), "42", *mode], cwd=tmp,
                               stdout=out, stderr=subprocess.PIPE, check=True)
                times.append(time.perf_counter() - start)
            with output.open() as f:
                next(f)
                if mode:
                    matches = trials if mode == ["--sample"] else 1
                    assert sum(1 for _ in f) == (2 * trials if mode == ["--sample"] else 18000)
                else:
                    matches = trials * sum(
                        2 if line.startswith("build,") and len(line.split(",")) > 10 else 1
                        for line in f if line.startswith(("lineup,", "build,"))
                    )
                    assert len(list(Path(tmp).glob("replays/*/trace.csv"))) == 1
    median = statistics.median(times)
    print(f"{game.stem:16} {(mode or ['batch'])[0]:28} {matches:6} matches "
          f"{median:8.3f} s  {1000 * median / matches:7.3f} ms/match "
          f"{matches / median:6.1f} matches/s  runs {', '.join(f'{v:.3f}' for v in times)}",
          flush=True)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--trials", type=int, default=10)
    parser.add_argument("--repeats", type=int, default=3)
    parser.add_argument("--full", action="store_true", help="also time one 100-trial UI batch per game")
    args = parser.parse_args()
    if min(args.trials, args.repeats) < 1:
        parser.error("trials and repeats must be positive")
    subprocess.run(["cargo", "build", "--release"], cwd=ROOT, check=True)
    with tempfile.TemporaryDirectory() as work:
        for name, order in [("2025", "High,Flex,Net,Algae,Low,High"),
                            ("2025-calibrated", "R75,R1,R38,R78,R20,R45")]:
            game = ROOT / "games" / (name + ".game")
            subprocess.run([BIN, game, "20", "42", "--sample"], cwd=work,
                           stdout=subprocess.DEVNULL, check=True)
            measure(game, work, 250, ["--sample"], args.repeats)
            measure(game, work, 1, [order], max(5, args.repeats))
            measure(game, work, args.trials, [], args.repeats)
            if args.full:
                measure(game, work, 100, [], 1)


if __name__ == "__main__":
    main()
