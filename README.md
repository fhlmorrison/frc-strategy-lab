# FRC Strategy Lab

**Simulate the season before you build the robot.**

Run thousands of physics-based FRC matches, compare robot capabilities under a team budget, and test alliance strategies. Includes 2025 and 2026 examples with retrospective competition checks.

For the interactive dashboard, run `python3 ui.py` with stable Rust and Cargo installed, then open [the local dashboard](http://127.0.0.1:8765). Choose **New batch** to generate your first replay.

This independent project is unaffiliated with FIRST. Engineering estimates and simulation results are experimental.

**Preparing for 2027** · [Codex instructions](AGENTS.md) · [Game implementation guide](kickoff/IMPLEMENTATION.md) · [Kickoff guide and practice workflow](kickoff/README.md) · [2026 stress test](kickoff/pace26/REPORT.md)

Run from this directory with stable Rust and Cargo. No external crates required.

```sh
cargo test
cargo run --release -- games/2025.game 200 42 > physics-results.csv
cargo run --release -- games/2025.game 1 42 High,Flex,Net,Low,Algae,Net > trace.csv
```

Arguments are season file, trials per lineup and integer seed. Defaults are games/2025.game, 1000 and 42. The simulator evaluates every unordered three-robot lineup including repeats. Each faces the same seeded schedule of independently sampled, uniformly distributed opponents. Opponent and focal alliance use separate random streams. Robot rows average alliance results with that robot fixed and two independent uniform partner draws. Score and against include opponent transfers. Win percentage excludes ties from wins but includes them in the denominator. Bonus columns report percent earned. Sort mean_rp for qualification strategy. For 5,000 trials, individual lineup win estimates have up to roughly ±1.4 percentage points of sampling error at 95% confidence before selection. Model uncertainty can be much larger.

## Robot architecture

[Build a SolidCraft concept](concepts/README.md) from a simulation profile. Run `python3 -m concepts brief games/2025.game Flex` to see the design targets. The [workflow guide](concepts/README.md) explains how to create a local recipe and generate CAD, a STEP file, a render and an annotated sheet.

## Physics and driver tuning

A fourth argument selects one match by six profile names in station order (first three vs last three). The trial count is ignored in this mode. The trace contains six rows per 50 ms tick, after contact resolution and scoring. Phase 0 is auto and phase 1 is teleop. Positions are metres from the field corner. The intaking and scoring events mark time at the source and target. A pickup event acquires the piece for the named scoring action. Hit and miss mark completed attempts. Contact indicates robot contact during the tick. Use the same seed and order for repeatable comparisons.

Edit the drive lines at the bottom of games/2025.game. For example, `drive High .80 .50 4.5 5` sets skill, risk, max speed in m/s and acceleration in m/s². Duplicate both robot and drive lines under a new name to compare two drivers on the same design.

- Robot quality is independent of the driver. Set `quality High .90` after the robot definition for a 90% chance of scoring each piece after completing the timer in auto or teleop. Quality defaults to 1. An optional step probability multiplies quality (for example, 0.90 × 0.80 gives 72%). Leave and finish use their own probabilities. Misses require another pickup. The 2025 profile values are illustrative.
- Skill (0–1) increases teleop speed and finish accuracy, reduces handling time and narrows seeded timing variation.
- Risk (0–1) increases pace, shortens handling, reduces finish accuracy and delays endgame commitment. The driver switches to finish when time remaining reaches mechanism duration plus straight-line travel at maximum speed plus 0.4–4.4 seconds of margin. At high risk even braking can exhaust that margin.
- Autonomous ignores driver traits. Every tick each robot checks its auto script or available teleop actions, cargo, target and finish deadline. It accelerates toward its target, brakes and steers around circular obstacles. All six drivers predict closest approach over the next 0.75 seconds from a common snapshot. They slow and steer around traffic. Intake takes a nominal 0.75 seconds for coral and 1 second for algae. Preloads and pickups reserve pieces immediately. Each robot carries one piece. Swapping pieces returns the previous one to supply. Scoring requires settling within 0.27 m at ≤0.55 m/s for the configured dwell. Leaving tolerance resets dwell. Missed pieces return to supply.
- Six equal-mass rotating squares share a field. Inelastic bumper contacts exchange normal momentum. The solver uses up to four passes for overlap resolution. Crowding can cause stalls or residual overlap. The model omits collision-induced torque, active defense, individual wheel dynamics, piece flight and climb physics. A successful finish is latched. Placement and climb success are probabilistic.

For future calibration, use one profile per team, reproduce station assignments and compare phase scores, piece counts and finish events over many seeds. Fit drive limits and dwell times from independent observations when available. Alliance scores alone cannot uniquely identify driver skill and risk. There is no live data import yet.

## Kickoff workflow

Copy games/2025.game to games/new.game. Translate the manual into these whitespace-separated directives in order. Use simple identifiers without commas, colons or plus signs. Lines after # are comments.

- `match auto_seconds tele_seconds win_RP tie_RP`
- `pool name quantity` defines a shared alliance supply.
- `action name auto_points tele_points capacity pool opponent_points probability` defines an alliance-wide count cap across both periods. Use - for unlimited supply and 0 0 for no opponent transfer.
- Optional one-point bonuses, each usable once. Delete unused lines.
  - `auto_bonus leave goal1,goal2` requires exactly three leave successes and any listed goal in auto.
  - `coverage_bonus count coop_action coop_count goal1,goal2` requires count on every listed goal. Both sides hitting coop_count waives one goal. Use an unreachable coop_count to disable the waiver.
  - `finish_bonus points` counts only final actions.
- `robot name auto_list tele_list finish_step` defines a profile. Each step is action:seconds with an optional :success_probability suffix. Separate steps with commas. Use - for empty auto or tele. For no finish, define a zero-point action and reserve one second.

For physics, append the following after the profiles. Each site list contains three x y pairs, one per station. The other alliance rotates these sites 180 degrees.

- `field length width bumper_half_width` in metres
- `obstacle x y radius` for each mirrored obstacle pair
- `start preload_pool sites...` with - for no preload
- `source pool pickup_seconds sites...` per finite pool and `target action1,action2 sites...` covering all actions
- `face source pool angle1 angle2 angle3` or `face target action1,action2 angle1 angle2 angle3` optionally specifies front headings in degrees, clockwise from screen right. The opposite alliance rotates these by 180°. Without a heading, there is no alignment requirement.
- `drive name skill risk speed acceleration` per profile. Maximum travel per tick must fit within the bumper half-width.

Physics step seconds are stationary dwell times. In the legacy timing model (omit field directives, see games/2025-timing.game), seconds include travel. The earlier results.csv and slow-net.csv use that legacy model.

Legacy timing only — Auto executes once in order. Tele repeats the first available action that fits, with uniform ±15% time variation rounded to seconds. Finish time is reserved. Concurrent attempts resolve in completion order with randomized starting slots. A filled target wastes any remaining in-flight attempts. Misses cost time but consume no supply.

Run `cargo run --release -- games/new.game 5000 42 > new.csv`. Start with deterministic profiles at 0 and 1 accuracy and check hand-scored examples. Vary one assumption at a time before choosing mechanisms. For new mechanics beyond these directives, extend parse, play, Score::bonuses or Stats::record in src/main.rs and add boundary tests.

## 2025 interpretation

[FIRST manual, sections 6.3–6.5](https://firstfrc.blob.core.windows.net/frc2025/Manual/HTML/2025GameManual.htm) supplies standard qualification scoring. Under fixed priorities, High prioritizes upper coral, Flex switches to processor after L4, Algae prioritizes processor, Low cycles L2 then trough, and Net prioritizes net shots. All speeds, strategies, success rates and the 30% opponent human-player conversion are hypothetical. Each side gets half the initial pieces. The model omits branch blocking by algae, deliberate defense, penalties and championship threshold changes. Validate against event scouting before forecasting real performance.

## Batch replays

Run `python3 ui.py` from the project root and open http://127.0.0.1:8765. The local server builds the release binary and uses only Python's standard library. New batch runs games/2025.game with the selected seed and 1–1000 trials per lineup. Select previous batches in the history menu. Play, scrub, change speed, inspect each robot's action, switch between robot and lineup results or download the CSV.

Every CLI or UI batch saves a timestamped folder under replays/. The picker prefers the smallest nonzero margin, then the highest total score, keeping the first exact tie in rank. If all matches tie it chooses the highest-scoring tie. This favors exciting finishes and can overrepresent high-scoring profiles. Use the full results table for comparisons.

Each folder contains season.game, results.csv and match.txt (batch seed, trials per lineup, match seed, shuffle seed, red score, blue score and comma-separated station order). Physics batches also include trace.csv, regenerated once from the selected seed and checked against the final scores. The viewer reads these snapshots directly. Timing-only batches have no positions and are excluded from the replay menu. Reproduce those by running the saved season file with the original batch seed and trial count. Replays remain on disk until removed.

## Capability planning

Open the latest batch in the viewer. Enter remaining team-hours and parts dollars after the base robot, then choose ranking points, winning percentage or point margin. Edit effort & costs to price each upgrade for your shop. Edits are temporary. For future batches change the estimates in the season file.

A physics season may declare a candidate after the reference robots and their quality settings.

- `base profile auto_sequence tele_priority finish` copies the named profile's driver and quality, replacing its actions.
- `capability name hours dollars requires group tele preload finish` adds an optional upgrade. Use a unique name without spaces, commas or plus signs. Use - for an absent field. A prerequisite names a previously declared capability. Only one upgrade from each named group may be selected. The current limit is 12 capabilities.
- Tele steps go ahead of existing priorities. Later upgrades take priority under the fixed policy. Preload replaces the last auto step, or use repeat to attempt it twice. Finish replaces the base finish. Each replacement takes one step.
- The CSV includes one build row per valid subset. Each build uses the requested trial count with identical partners, opponents, station assignments and seeds. Partners and opponents are drawn uniformly from the original profiles. The selected replay comes from the original lineup tournament. Build comparisons are an additional experiment.
- The report averages differences across all pairs of valid builds differing by only that upgrade. This measures incremental value when prerequisites are present. The effort column scales this by 10 / team-hours. The recommendation maximizes the selected outcome among all feasible builds, breaking ties by fewer hours and then lower parts cost. This avoids adding up effects that interact. Hours and parts are additive estimates. Win rate differences use percentage points.

## TBA calibration

Read the [validation report](calibration/REPORT.md) before using the planner for build decisions. New batch offers the Michigan population alongside the original profiles. The UI uses the saved population for replay and the median-delay candidate for the fitted season. In population mode, the reference row is a sampled field instead of exhaustive lineups. The earlier priorities.md describes the original assumptions.

Run from the repository root with Python, NumPy and SciPy. The checked-in matches.csv is sufficient for offline fitting. To refresh the public data, run `python3 calibration/fetch.py` with curl, BeautifulSoup and lxml installed. Raw pages are cached locally.

```sh
cargo build --release
python3 calibration/fit.py
target/release/frcsim games/2025-calibrated.game 150 42 > calibration/builds.csv
python3 calibration/check.py
```

The original study is capability-results.csv. To reproduce fast.csv change only the calibrated base from R24 to R36 in a copy of the fitted game, then run the same 150 trials and seed. The fourth argument `--sample` produces per-alliance distributions instead of batch results. In the fitted file, `rates profile extra_seconds weights` sets a teleop delay and comma-separated action weights in teleop order. A selected action stays active through pickup and scoring unless its supply or target is exhausted.

## Movement diagnostics

A holonomic drive can translate and turn independently. The controller limits angular acceleration, caps rotation at 4.5 rad/s and reduces commanded translation as the corners turn. At a configured site the front must settle within 0.14 radians and 0.5 rad/s before dwell starts. White stripes in the replay show the front. The final two trace columns give heading and angular velocity in radians and radians per second. Older traces play without rotation. The calibrated productivity penalty is divided between pickup and placement and appears as waiting.

Run `python3 calibration/movement.py target/release/frcsim games/2025.game games/2025-calibrated.game` to sample 30 lineups per population. Contact counts robot-ticks touching another robot. Slow drive counts robot-ticks under 0.15 m/s while trying to translate. Both percentages use all robot-ticks as denominator. Seed 42 selects lineups, and match seeds run from 0 to 29. These are simulation diagnostics. TBA box scores cannot validate heading or paths.

## Runtime benchmark

Run `python3 benchmark.py` for three warmed sample and batch runs and five single-match trace exports per season. Add `--full` for one additional 100-trial batch per season. The timer includes process startup, simulation and file output. It excludes compilation, warmup, browser rendering and cleanup. Temporary output stays outside the viewer history.

On a Ryzen 5 5600X with Rust 1.100.0 in release mode, seed 42, the original 100-trial batch took 30.031 s for 10,700 matches. The calibrated batch took 19.744 s for 7,300. Original profiles run 35 lineup comparisons plus 72 builds per trial. Calibrated profiles run one sampled population comparison plus 72 builds. Both regenerate one selected replay in addition to the counted matches.

## Parallel batches

The CLI and UI automatically use Rust's available logical CPU count. Lineup trials, population trials, capability builds and calibration samples run on scoped workers. Each match still runs its 20 Hz decisions sequentially. Schedules are seeded before dispatch and results are reduced in fixed order, including replay tie breaking.

Set `FRCSIM_THREADS=4` before the command to limit CPU use, or use `FRCSIM_THREADS=1` for serial execution. For example, `FRCSIM_THREADS=4 python3 ui.py` applies to batches launched by that server.

With 12 logical CPUs on the same Ryzen 5 5600X, the 100-trial benchmark took 3.862 seconds for the original profiles and 2.522 seconds for the calibrated population, about 7.8× faster than the serial measurements above.

## Adaptive teleop and observed strategies

The 2025 files enable `policy utility`. Remove the directive or change it to `policy fixed` for original priorities. Autonomous scripts stay fixed. Robots with a calibrated action mix keep that policy to preserve the measured comparison population. Candidate builds clear the inherited mix and evaluate actions at 20 Hz. Decisions use a common snapshot and prior-tick target intentions. The coefficients in src/physics/utility.rs are heuristics. Changing the planner's ranking objective filters the results after simulation and does not retrain drivers.

The viewer's Observed strategies section compares the recommended design or a selected build against the same candidate using fixed priorities. Utility batches simulate every build twice per trial. The reference replay still comes from the reference matches. The strategy section aggregates candidate events across the whole schedule. Older batches lack these columns and still play normally.

In results.csv, fixed_rp is the mean for the paired control. paired_rp_se is the standard error of paired RP differences. varied_matches counts matches with at least two different completed teleop scoring targets. finish_hits counts successful candidate finish actions including park. Finish times measure seconds remaining at commitment. Each attempt_mix entry is target:adaptiveEarly:adaptiveLate:fixedEarly:fixedLate, separated by pipes. Early and late divide teleop at its midpoint. Misses count as attempts. Automated benchmark counts include both arms. Pre-utility benchmark times above describe the earlier engine.

[Strategy findings and matched comparisons](strategy/REPORT.md) use seed 931 with 100 trials for games/2025.game and 300 for games/2025-calibrated.game.

## Engineering, sensitivity and event studies

[Latest example report](ENGINEERING.md). Run `python3 ui.py`, open http://127.0.0.1:8765 and select a new calibrated batch. Set limits under Team capacity. The planner enumerates every valid combination, filters by total, mechanical, software, test, cost and mass limits, then maximizes the selected outcome. Efficient alternatives removes designs dominated on performance and resource use. Changing capacity filters existing results. Physical parameter changes require a new batch.

Add `burden name kg quality_loss failure_probability mechanical_fraction software_fraction` after each capability. The remaining share of that capability's hours goes to integration and testing. Quality losses add in probability units. Acceleration scales by 45 / (45 + added kg), assuming constant force. Independent subsystem failure probabilities combine as one minus the product of their survival probabilities. A failure disables an active robot at a uniformly sampled teleop tick for the rest of that match. The body remains on the field. Robots reset between matches. Zero burdens reproduce the earlier design assumptions. These penalties apply to candidate designs. Reference profiles retain their own parameters. Match failures, engineering hours, weights and costs are hypothetical. Historical studies in calibration/ and strategy/ precede these changes.

Reproduce the example from the project root.

```sh
cargo build --release
target/release/frcsim games/2025-calibrated.game 200 984 > engineering.csv
target/release/frcsim games/2025-calibrated.game 200 984 --sensitivity L2+Deep+SecondAuto Processor+Deep > sensitivity.csv
target/release/frcsim games/2025-calibrated.game 100 984 --events L2+Deep+SecondAuto Processor+Deep > events.csv
python3 -m unittest discover -s tests
```

The sensitivity study holds the second build constant. Each row changes one parameter of the first build on a shared schedule. Nominal uses its configured quality. A crossover is a sign change in estimated mean RP difference between sampled quality levels. The interval in the UI uses paired standard errors. Very small samples can yield misleading comparisons.

The event command accepts one or more build names in season order. Each event has the candidate plus 35 independently drawn team profiles. Randomly shuffled rounds guarantee ten qualifiers each. Teams rank by RP then margin. Top eight remain captains and draft by qualification margin in snake order. The [2025 manual, table 10-2](https://firstfrc.blob.core.windows.net/frc2025/Manual/HTML/2025GameManual.htm) supplies the eight-alliance double-elimination pairings and best-of-three final. Playoff pilots ignore bonus RP. Playoff score ties use a random draw. The model omits official tiebreaks, refusals, backups, awards and season advancement.

## Importing manuals

Use Import manual in the dashboard or run `python3 manual.py manual.pdf draft.game`. Poppler's pdftotext must be installed for PDFs. Plain text with aligned AUTO and TELEOP columns is also supported. The importer prints rule values and scoring page references, never overwrites an existing file, and processes uploads locally. It was checked against the [2025 game manual, page 50](https://firstfrc.blob.core.windows.net/frc2025/Manual/2025GameManual.pdf).

Review the generated text before running `cargo run --release -- draft.game 100 42`. The REEFSCAPE mapping uses the existing template for geometry, behavior, supplies and bonus logic. Other recognized scoring tables get a runnable generic scaffold with placeholder geometry, inventory and one sample profile. Add real targets, profile capabilities, resource costs and bonus rules to enable meaningful build analysis. Image-only scans need OCR and unusual layouts may need an aligned text export. The parser cannot infer new mechanics or guarantee that every rule was captured.

## 2026 REBUILT

Select REBUILT in New batch or run `target/release/frcsim games/2026.game 400 42`. The [manual import and TBA comparison](validation26/README.md) found substantial disagreement with competition results. Review the evidence before using the planner.

### Strategy lab

Run `python3 ui.py` and select **2026 · Strategy lab** for variable hoppers, shared fuel, passing and evolved alliance policies. See the [experiment and reproduction guide](strategy/REBUILT.md).

## License

FRC Strategy Lab is licensed under the [MIT License](LICENSE).
