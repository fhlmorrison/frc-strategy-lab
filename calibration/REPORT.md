# 2025 field calibration and capability check

**Prioritize a reliable deep climb for prototyping. Test upper coral throughput before committing to a processor-first design.** Deep climb is the clearest overlap between simulated gains and actual competition associations. L4 production was a strong signal of later success even though the calibrated simulation ranked it sixth by average incremental RP. The previous claim that L3 was the best investment per engineering hour is unverified.

## What changed

We used public qualification breakdowns from The Blue Alliance. Each key in [matches.csv](matches.csv) links to a breakdown by appending it to `https://www.thebluealliance.com/match/`, for example [Kettering 1 Q1](https://www.thebluealliance.com/match/2025miket_qm1).

| Event | Matches used | Role |
|---|---:|---|
| [Kettering 1](https://www.thebluealliance.com/event/2025miket) | 78 | Fit |
| [Kettering 2](https://www.thebluealliance.com/event/2025mike2) | 77 | Fit |
| [Silicon Valley](https://www.thebluealliance.com/event/2025casj) | 74 | Unseen event |

We checked station order against event pages and reconstructed points from leave, coral, algae, barge and fouls. Displayed branch counts include autonomous placements. Trough teleop counts are separate. Three matches failed coral reconciliation and were dropped in full (2025miket Q39 and Q64, 2025mike2 Q51).

### How well did the model transfer?

Alliance scores exclude foul points because the simulator omits penalties. Each simulation distribution uses 500 independent random match draws with seed 876. The held-out results describe a different event, not predicted pairings.

| Population | Mean | SD | 10th percentile | Median | 90th percentile |
|---|---:|---:|---:|---:|---:|
| Original simulation | 236.6 | 21.2 | 209 | 239 | 263 |
| Michigan training | 70.3 | 30.0 | 32 | 71 | 109 |
| Calibrated simulation | 71.3 | 27.3 | 41 | 66 | 109 |
| Silicon Valley actual | 87.3 | 50.5 | 31 | 75.5 | 160 |

The absolute gap in means fell from 149.4 to 15.9 points. The calibrated model still compresses the range. It averaged 11.9 coral and 6.9 barge points versus 14.6 and 8.4 observed. The upper tail is especially weak. [Validation data](validation.csv)

## Parameter distributions

The field samples 79 Michigan team-event profiles uniformly with replacement, preserving their joint mix of scoring and endgame results. Repeated teams count once per event. The percentiles below describe differences between team-events. Short schedules make individual rates noisy.

| Parameter | P10 | P50 | P90 | Evidence |
|---|---:|---:|---:|---|
| Leave frequency | 67% | 100% | 100% | Station outcome |
| Park frequency | 33% | 67% | 93% | Station outcome |
| Deep cage frequency | 0% | 0% | 50% | Station outcome |
| Auto coral / match | 0.02 | 0.24 | 0.92 | Estimated contribution |
| Teleop coral + recorded algae / match | 1.80 | 3.66 | 6.82 | Estimated contribution |
| Effective extra seconds / teleop attempt | 9.3 | 26.2 | 64.1 | Fitted model term |

Leave and finish frequencies include all appearances, even when a climb was never attempted. Only 20 shallow climbs occurred across 930 Michigan robot appearances. Average shallow frequency was about 2%. Team estimates are in [parameters.csv](parameters.csv), ordered by simulated ID starting with R0.

For each event and scoring category, fit nonnegative team contributions to alliance totals with squared-error loss and a ridge penalty of 2 toward one third of the event alliance mean. The model samples teleop goals in proportion to estimated contributions. Autonomous targets use the highest estimated auto category and up to two attempts. Endgame policies approximate expected points with one finish option. Net totals include human scoring and may overlap the simulator's processor transfer model.

The model holds skill at 0.80, risk at 0.50, quality at 0.96, speed at 4.5 m/s and acceleration at 5 m/s². **These are assumptions.** Match breakdowns cannot separate accuracy, travel speed, driver decisions, defense, downtime and missed attempts. Extra delay represents all lost productivity combined. It is split between pickup and scoring, so a replay can show long stationary waiting periods. The delay starts from 103 divided by estimated teleop production (floor 0.6), minus 8 seconds, floored at zero. Six bisection steps scale this across the population to match training mean score. No individual mechanism timing is inferred.

## Did the rankings hold up?

Each simulation column averages incremental ranking points across valid build pairs differing by one capability. Each build used 150 matched trials. The last column is a **different quantity** measuring association with later real results. Compare direction and order only.

| Capability | Original ΔRP | Calibrated ΔRP | Silicon Valley association, approximate 95% interval |
|---|---:|---:|---:|
| Deep climb | +0.33 | +0.33 | +1.94 [1.10, 2.76] |
| L4 | +0.45 | +0.08 | +1.06 [0.09, 1.82] |
| L3 | +0.53 | +0.13 | +0.76 [−0.13, 1.63] |
| Shallow climb | +0.20 | +0.06 | +0.71 [0.08, 1.15] |
| L2 | +0.16 | +0.10 | +0.15 [−0.86, 1.22] |
| Net | +0.05 | +0.04 | +0.08 [−0.88, 0.94] |
| Processor | +0.37 | +0.13 | −0.12 [−0.91, 0.83] |
| Second auto piece | +0.20 | +0.14 | Cannot attribute to individual robots |

We estimated production and climb rates from the first 37 Silicon Valley qualifications, then used the next 37 to regress actual red-minus-blue RP on standardized differences in alliance production profiles. Ridge penalty 5, zero intercept by alliance symmetry. Observed coefficients are RP differences per one standard deviation. Intervals resample later matches 2,000 times conditional on fixed early estimates. Shared teams, uncertain estimation and multiple comparisons make intervals exploratory. Only eight shallow climbs occurred in the entire holdout. A secondary [pooled check](pooled.csv) using the same chronological split within all three events also puts deep and L4 first.

Across seven comparable proxies, Spearman rank agreement was **+0.43 original and +0.43 calibrated**. Matching score scale did not validate the upgrade order. Better teams can both climb and score more, and TBA cannot identify what would happen if one mechanism changed. The association measure also rewards production volume while simulated upgrades compete for cycle time. Neither the causal effect nor the engineering costs are established by this check. [Detailed comparison](holdout.csv)

## Resource decision

For the illustrative 120 hours and $800 beyond the base robot, the median-delay scenario picks processor and deep climb (100 hours, $660, 2.30 RP). Switching only the candidate delay from 26.17 to 9.37 seconds also favors processor and deep climb (2.98 RP). The processor signal has weak external support. Measure cycles, misses and climb attempts in practice before choosing the final mechanism package.

## Movement update

With the rotating chassis and predictive steering, 30 matched calibrated lineups spent 1.96% of robot time in bumper contact, down from 5.82% before the update. Time classified as driving below 0.15 m/s fell from 3.61% to 0.10%. The original profile pool went from 7.05% to 1.86% in contact. These comparisons include the change to pickup spacing and the calibrated timing refit. They measure simulation behavior, not agreement with real tracking data. See [previous results](previous/validation.csv) for the earlier fit.
