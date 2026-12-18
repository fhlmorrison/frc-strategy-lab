# Implementing a new FRC season with Codex

Use this guide to turn an unfamiliar manual into a tested simulation. The [field guide](README.md) covers scenario settings, file syntax and running the planner. The [repository instructions](../AGENTS.md) summarize the modeling conventions.

## 1. Establish the rules before designing robots

Read the current manual, diagrams, scoring examples and applicable team updates. Record the revision date, event class, source and local file hash. Preserve the original PDF locally. For each later update, identify which rules, tests and predictions it changes.

Run from the project root with the actual PDF path substituted below. Poppler's `pdftotext` is required for PDFs. Keep this shell open for the later commands.

```sh
mkdir -p runs
work=$(mktemp -d runs/kickoff.XXXXXX)
manual=/path/to/manual.pdf
sha256sum "$manual" > "$work/manual.sha256"
python3 manual.py "$manual" "$work/draft.game" > "$work/extraction.json"
```

Check the extraction against the original pages. If the table is unreadable, inspect the page images, transcribe the scoring table or supply aligned text, and continue. A successful parse only shows that the importer recognized a layout.

Create a short rules ledger alongside the season. Start with this table and replace the prompts with concrete findings.

| Topic | Source to record | Decision to implement | Boundary test |
|---|---|---|---|
| Clock | Period table and updates | Start, stop, overlap and grace periods | Tick before, at and after each transition |
| Field | Dimensioned drawing and units | Start poses, robot envelope, obstacles, protected areas | Both alliance orientations |
| Inventory | Setup and possession rules | Preloads, contested supply, returns, exclusions | Two robots reach the last piece together |
| Scoring | Each table row and footnote | Award unit, phase, cap, eligibility, stacking | Miss, duplicate, final legal attempt |
| Ranking | Event type and tie rules | Win, tie, bonus thresholds and cooperation | Threshold minus one, exact and above |
| Legality | Contact, zone and penalty rules | Illegal actions, consequences and omitted interactions | Attempt a forbidden shortcut |

For each row distinguish confirmed rules, inferred behavior, engineering estimates and omissions. If an ambiguity matters, simulate both interpretations and identify the decision that changes. Avoid recommending behavior whose advantage depends on an unmodeled foul.

## 2. Decide which layer owns each rule

Start a reviewed season in `games/2027.game` when the real manual arrives. Use a new path for a later revision. Keep existing historical inputs intact.

| Need | Implementation path |
|---|---|
| Independent pools, timed actions, target sites and robot profiles | [Season example](example.game), [parser and scoring](../src/main.rs) |
| Fixed teleop windows, immediate returns, count-based RP | Use `window`, `recycle` and `bonus_count` where the [documented semantics](README.md#optional-season-rules) match |
| Shared or changing field state | Add a season module under [src/physics](../src/physics). See [REBUILT fuel](../src/physics/fuel.rs) for one implementation |
| Decisions, travel, contacts, dwell and replay | [Match loop](../src/physics.rs) and [utility policy](../src/physics/utility.rs) |
| Capability combinations, prerequisites and shared budgets | [Build catalog](../src/builds.rs) and [kickoff runner](../kickoff.py) |
| Alternative policies or event formats | [Policy search](../src/evolution.rs) and [event studies](../src/study.rs) |
| Manual recognition, batch selection and display | [Importer](../manual.py), [local server](../ui.py) and [dashboard](../viewer.html) |

The current engine assumes six stations, two periods and three single-point RP slots. The catalog accepts up to 12 capabilities. If a rule exceeds these limits, trace the affected assumptions through scoring, statistics, CSV output, Python consumers, UI labels and tests. A new season should not inherit 2025 labels or 2026 policy genes accidentally.

### Worked example — an objective that opens based on earlier play

A fixed interval can use `window`. A target whose availability depends on which alliance scored more in autonomous needs match state. In 2026 the first active side depended on auto fuel, so a generic clock alone was insufficient.

1. Parse the rule parameters once. Allocate mutable state inside each match so parallel simulations cannot share it.
2. At the transition, read the completed auto totals for both sides. Apply the specified tie rule using a seeded draw if required. Store the outcome once.
3. Expose the current availability to each robot's decision engine. Keep target eligibility in the scoring path too. A mistaken policy must never award illegal points.
4. Decide explicitly whether approach, intake, alignment and dwell continue while closed. Resolve simultaneous claims on finite stock after reading the same pre-tick state. Test mirrored alliances for station-order bias.
5. Trace the observable state and reason for waiting. Preserve existing trace columns and handle absent new fields when loading old batches.
6. Test both winners and ties, every transition, a score straddling closure, and conservation across pickups, misses and returns. Check policy behavior separately from scoring correctness.

## 3. Build a credible population and design space

Define the minimum working chassis, its preload routine and baseline end action. Check that the base can perform its actions without buying an optional mechanism. Create varied partners and opponents separately from the candidate. Include weak and inconsistent robots in kickoff scenarios. Record how profiles are sampled.

For each upgrade estimate hours by discipline, dollars, kg, packaging space, failure risk and the measurable performance change. Use prerequisites and exclusive groups for incompatible designs. Charge shared hardware once. Track displaced capacity explicitly if a mechanism consumes space that would otherwise store pieces. A shared resource limit can exclude a build but cannot by itself change its cycle rate.

Compare three cases for an optional mechanism — absent, installed but unused, and installed with an adaptive policy. The [2026 climb study](../strategy/REBUILT.md) shows why the hardware and match decisions can differ. Likewise, a repeated per-piece delay from one season may be implausible for bulk loads in another.

Check that policies can exploit each capability. Count-based RP awards do not automatically teach the utility driver to pursue them. Define season-specific actions and decision variables before using policy evolution. Compare evolved policies with a fixed baseline on fresh draws. Report measured behaviors such as pickup share or time waiting, and test one change at a time before attributing an effect.

## 4. Prove the implementation before scaling up

Write deterministic Rust tests for each high-impact ledger entry and Python tests for extraction and reporting. Manually calculate at least one complete match, including bonuses, and reconcile it with the engine. Test zero accuracy, guaranteed success, exhausted stock, a disabled robot, and a match ending during dwell. Treat implausible scoring as a bug investigation before adjusting performance parameters. The [2026 generic baseline](../validation26/README.md) allowed 70 level-three climbs in one alliance.

Run the checks in [AGENTS.md](../AGENTS.md). Then rehearse the workflow below using the fictional practice game. These shell commands are self-contained after the release build.

```sh
set -e
mkdir -p runs
work=$(mktemp -d runs/rehearsal.XXXXXX)
python3 manual.py kickoff/example.txt "$work/draft.game" > "$work/extraction.json"
game=kickoff/example.game
sim=target/release/frcsim
"$sim" "$game" 1 42 Sample,Sample,Sample,Sample,Sample,Sample > "$work/trace.csv"
FRCSIM_THREADS=1 "$sim" "$game" 30 42 --sample > "$work/serial.csv"
FRCSIM_THREADS=4 "$sim" "$game" 30 42 --sample > "$work/parallel.csv"
cmp "$work/serial.csv" "$work/parallel.csv"
python3 kickoff.py "$game" "$work/study" --trials 30 --seed 42
```

The example has 143 seconds at 20 Hz with six rows per tick. Expect 17,160 data rows, identical samples across worker counts and three feasible designs. The fourth combination requires 24 liters against a 20-liter limit. For the real game substitute its profile names, recalculate expected counts and inspect the trace. Check the first and last ticks of each period and both sides of each scoring window.

## 5. Deliver a kickoff recommendation

After reviewing the season, resolve the draft marker and run a normal batch to save a representative replay. Use fresh output directories. The commands below assume a reviewed 2027 season exists.

```sh
mkdir -p runs
work=$(mktemp -d runs/season.XXXXXX)
game=games/2027.game
target/release/frcsim "$game" 100 42 > "$work/batch.csv"
python3 kickoff.py "$game" "$work/study" --trials 100 --seed 42
python3 kickoff.py "$game" "$work/confirmation" --trials 300 --seed 827
```

Use the same team limits and scenario config in both studies. The defaults are illustrative. Check that each scenario actually changes relevant parameters, especially after introducing new mechanics. Distinguish trials per build from total matches. Select finalists before the confirmation run and check their original ordering on the new seed. Increase trials if a close decision is consequential.

Deliver the reviewed season, rule ledger, implementation and tests, replay location, scenario report and a short team-facing recommendation. State the best affordable package, useful substitutes, cost of omitting capabilities after redesign, largest downside, uncertainty and a prototype with a measurable decision threshold. Describe where the recommendation reverses. If the evidence cannot distinguish two builds, say so.

## 6. Preserve a fair test for competition season

Before examining current-season outcomes, archive the manual revision, code revision and local changes, season, team estimates, scenarios, seeds, trial counts, predictions and intended evaluation events. The kickoff runner saves a season copy, hashes and predictions. Keep the other inputs with them. The ignored `runs/` directory is local scratch space, so preserve selected artifacts separately.

When results arrive, validate score breakdowns and event thresholds first. Fit population parameters on designated training events only. Compare the frozen and fitted models on separate events using the same scoring definitions. Check distribution tails and RP rates as well as mean score. For capability rankings, use early observations to predict later results and mark absent or rare capabilities as untested. Alliance production is an imperfect proxy for individual hardware.

See the [2025 checks](../calibration/check.py), [2026 transfer study](../validation26/README.md) and [historical pace evaluation](backtest.py). The historical scripts contain season-specific columns and event keys. Adapt them and preserve the original snapshots. A better score fit alone does not establish that the design recommendation is correct.
