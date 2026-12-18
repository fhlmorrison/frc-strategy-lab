# REBUILT transfer test

**Prioritize repeatable fuel cycles, then autonomous fuel.** Test balls scored per active second over multiple shifts, including reload and positioning time. Measure the fuel sacrificed to climb before committing to a high tower. The observed results cannot price the engineering work or establish a return for level three.

## What transferred

The [FIRST manual](https://firstfrc.blob.core.windows.net/frc2026/Manual/2026GameManual.pdf) used here is TU22, section 6, SHA-256 `5c67300fc412a1eed8ca9dc37fb6644aee05795a2befed1f69736643cbf95139`. The [original generic import](import-original.txt) read the scoring table but allowed 70 level-three climbs in the first [baseline](baseline.csv) alliance. The new importer recognizes the 2026 table, reads point values, match periods and regular-event RP thresholds, and applies a [handwritten season template](../games/2026.game). Unknown games still require review.

The 20 Hz simulation alternates hub access based on auto fuel, permits intake while inactive, pauses shot dwell during inactive shifts, caps auto climbs at two and permits one final climb per robot. It rolls accuracy per ball and credits each eight-ball load together. It assumes recycled fuel at fixed pickup sites and simplified lanes, with no projectile flight, sensor grace, defense or shared neutral-zone depletion. The legal eight-ball preload is also the assumed reload size. Fixed priorities make the comparison about capability changes.

The five equally likely field profiles use the 10th through 90th percentiles in 20-point increments of 2025 effective delay per attempt, applied to each teleop load. The median profile supplies the candidate chassis. Climb frequencies, success, dwell times, costs and burdens are engineering guesses. These assumptions strongly favor climbing and limit the benefit of shortening shot dwell from four seconds to two when delay alone averages 26 seconds for the candidate.

## Frozen predictions vs results

Seed 42, 24 builds × 400 paired contexts, 400 reference matches and 500 population sample matches. Model and [predictions](predictions.csv) were hashed before examining breakdowns. Each effect averages the RP change from adding that option across compatible builds. Auto climb replaces preload scoring. Tower levels are alternatives measured against no climb.

| Upgrade | Simulated ΔRP | ΔRP / 10 h | Later RP association per SD of early production (95% interval) |
|---|---:|---:|---:|
| Tower 3 | +0.524 | +0.075 | Unobserved |
| Tower 2 | +0.442 | +0.098 | −0.27 [−0.93, +0.45] |
| Auto climb | +0.289 | +0.064 | +0.07 [−0.64, +0.76] |
| Second auto load | +0.260 | +0.104 | +0.92 [+0.32, +1.47] |
| Tower 1 | +0.215 | +0.086 | −0.03 [−0.53, +0.36] |
| Faster fuel scoring | +0.067 | +0.015 | +1.63 [+1.06, +2.26] |

The default 120 h, $800 plan with 75 mechanical, 35 software, 35 test hours and 12 kg available selected auto climb plus Tower 3 (2.325 RP). Faster fuel, second auto load and Tower 2 came within 0.035 RP. This small simulated gap gives little confidence in the winner.

| Per alliance | Simulation | TBA |
|---|---:|---:|
| Fuel | 75.28 | 158.20 |
| Tower points | 30.30 | 1.61 |
| Score excluding fouls and adjustments | 105.58 | 159.80 |
| Energized | 15.3% | 66.7% |
| Supercharged | 0% | 5.7% |
| Traversal | 22.2% | 0% |

## Evidence and limits

All 230 public TBA qualifiers from [Chelsea](https://www.thebluealliance.com/event/2026miche) (78), [Kentwood](https://www.thebluealliance.com/event/2026miken) (78) and [Silicon Valley](https://www.thebluealliance.com/event/2026casnv) (74) are in [matches.csv](matches.csv). Each key resolves at https://www.thebluealliance.com/match/ followed by the key. All scores and RP reconcile. Across 1,380 robot appearances there were 14 auto climbs and 41, 6 and 0 finishes at levels 1, 2 and 3. These three events cannot represent the full season.

For each event, use the first half by qualification number to estimate team auto and teleop fuel via nonnegative least squares with unit ridge penalty on alliance totals. Use team-specific observed climb rates. In the remaining 115 matches, subtract blue from red alliance sums and regress official RP difference jointly on standardized differences with ridge penalty 5. The coefficients measure association with a one-standard-deviation change. They have different units from simulated upgrade effects. TBA production captures many factors including driver ability and partner coordination. It cannot isolate shooter dwell or a second auto load.

Spearman rank agreement was **−0.70** across five varying proxies. Teleop and auto fuel ranked first and second in each event. The other ranks are fragile given sparse, correlated climbs. The 2,000 match bootstrap draws condition on early estimates and ignore repeated-team dependence. Intervals are exploratory. No 2026 fit was used to revise the predictions. A subsequent calibration should estimate load throughput and climb prevalence on separate events, reserving new events for validation.

## Reproduce from the repository root

Use Python with NumPy and SciPy for the bundled comparison. Refreshing TBA also requires Beautiful Soup, lxml and curl. The PDF importer uses pdftotext.

```sh
python3 validation26/check.py
sha256sum -c validation26/frozen.sha256
# Optional refresh from cache or TBA
python3 validation26/download.py
# Rebuild predictions from the TU22 PDF
python3 manual.py /tmp/2026manual.pdf /tmp/imported.game
cargo build --release
target/release/frcsim /tmp/imported.game 400 42 > validation26/builds.csv
target/release/frcsim /tmp/imported.game 500 42 --sample > validation26/sample.csv
python3 validation26/predict.py
sha256sum -c validation26/frozen.sha256
```

The shared CSV layout retains legacy bonus column names. For REBUILT the three slots mean Energized, Supercharged and Traversal in order. The sample barge column contains teleop tower points.
