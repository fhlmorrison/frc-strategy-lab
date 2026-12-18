# Kickoff field guide

Implementing an unfamiliar season? Start with the [game implementation guide](IMPLEMENTATION.md) and [Codex instructions](../AGENTS.md).

Use this workflow when the 2027 manual is released. [Practice table](example.txt) and [reviewed example](example.game) are fictional. The supported format assumes two periods, two three-robot alliances and up to three single-point bonuses.

## Run from the project root

```sh
cargo build --release
python3 manual.py /path/to/manual.pdf draft.game > extraction.json
```

PDF import requires Poppler's pdftotext. The extraction file records timing, values, row labels and page numbers. For unfamiliar games the importer proposes one-time achievements and repeatable actions from wording. It can miss or misclassify rows. Check the following before removing the `# UNREVIEWED` line and saving a reviewed season.

1. Compare every scoring row, cap, zero or blank cell, period length, win and tie award, and ranking threshold with the current revision. One-time end actions must stay out of the teleop cycle list. Check whether auto and teleop awards may stack.
2. Replace placeholder field dimensions, drive limits, targets, pickups, starting loads, pools, delays and dwell times. Check whether stock is shared, depleted or returned. Generic pools belong to one alliance. A shared contested pool or a score-dependent shift schedule may require game-specific Rust logic.
3. Define plausible partner and opponent profiles. Check the candidate base can perform its auto sequence with its own mechanisms. Put prerequisites and exclusive groups in the capability rows. Include burden rows with mass, accuracy, failure and staff estimates for each upgrade. The planner accepts up to 12 capabilities. Larger inventories should be grouped into independently testable subsystems.
4. Run short replays and inspect impossible awards, inactive periods, resource depletion and endgame timing. A draft can run smoke tests while the kickoff report is disabled.

```sh
target/release/frcsim reviewed.game 100 42 > batch.csv
python3 ui.py
```

Open the saved batch, edit the team's time and cost estimates and choose **Compare scenarios**. This study always uses qualification RP and up to 100 matched trials per build per scenario. It has a Markdown download. For a reproducible CLI run use a new output directory. These commands also work before kickoff.

```sh
python3 kickoff.py kickoff/example.game runs/practice --trials 30
python3 kickoff.py games/2025-calibrated.game runs/reef --trials 100
python3 kickoff.py games/2026-strategy.game runs/rebuilt --resources kickoff/space26.game --config kickoff/config26.json --trials 150
```

## Optional season rules

- `window A1 10 35` allows scoring dwell from teleop second 10 up to but excluding 35. Repeat for multiple windows. Pickup and approach remain possible while closed. Dwell pauses during closure. A driver can wait for reopening even when another target might be better. Generic windows do not change auto.
- `recycle A1` returns a successful piece to its alliance's source. Misses already return pieces. Use for generic physics seasons.
- `bonus_count 2 15 A0,A1` awards RP slot 2 for at least 15 combined hits across both periods. A slot cannot also have a season-specific rule. These generic counts affect scoring. Driver utility does not yet optimize custom bonuses.
- `resource liters 20` and `uses Score1 liters 12` add an arbitrary shared build allowance and charge. Declare resources and capabilities before their uses. Missing charges mean zero. Over-limit builds are excluded by Rust before simulation. Use separate keys for individual mounting bays or a conservative simultaneous current limit. The model does not simulate circuitry, three-dimensional packing or center of gravity.

## Interpret the report

The simulator shares the focal station, partners, opponents and seed across builds. For each scenario the gap is its best affordable mean RP minus the candidate mean RP. The recommendation minimizes the largest gap, breaking ties by average RP then resource use. The omission table removes each capability and reoptimizes the remaining choices. This includes dependent mechanisms. An omitted capability with zero loss can have a good substitute.

The six default scenarios vary one assumption at a time. They include nominal, accuracy down 12 percentage points, intake or scoring rate at 60%, finish success down 25 percentage points and drive speed at 75%. They apply to the entire modeled field. Generic teleop dwell rounds to whole seconds. REBUILT multiplies profile rates before additive upgrades. Scenarios have no probability weights. Test close decisions again with fresh seeds and real prototype measurements.

A JSON config accepts `limits` in order of team-hours, dollars, mechanical hours, software hours, testing hours and added kg. `estimates` maps capability names to [hours, dollars]. `scenarios` replaces the default named scenarios. See [an example](config26.json). Quality and finish are absolute probability offsets. Intake, scoring, speed and delay are positive factors. Only configured parameters change.

Keep the saved season, predictions, executable hash, trial count, seed and assumptions with the original manual revision before examining results. Use a new folder for every revision. New championship thresholds, robot availability or reliability should create a separate study.

## Historical rehearsal

[2025 report](2025/REPORT.md) · [2026 report](2026/REPORT.md) · [2026 with calibrated pace](pace26/REPORT.md)

Run `python3 kickoff/backtest.py runs/history` to fit a common delay factor against Michigan qualification results and evaluate separate California events from the bundled TBA extracts. The criterion averages absolute errors in the mean and 10th, 50th and 90th percentiles of clean alliance scores. Reference and fitted samples share a new seed. The script writes predictions before evaluating the holdout.

| Season | Selected delay factor | Original error | Fitted error |
|---|---:|---:|---:|
| [2025](history/2025/evaluation.csv) | 1 | 21.59 | 21.59 |
| [2026](history/2026/evaluation.csv) | 4 | 61.06 | 40.65 |

2026 reached the top of the tested delay range. Its median matched 141, while its 90th percentile was 262 versus 380.5 observed. More work is needed on team heterogeneity. The historical seasons informed earlier engine development, so this retrospective replay cannot establish blind predictive accuracy or validate the capability ranking. A prospective test needs a frozen pre-event prediction and a previously unseen competition.
