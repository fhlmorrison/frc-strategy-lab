# REBUILT strategy lab

**Protect hopper capacity first.** The design decision and the in-match decision differ. For a robot already carrying a climber, the space is gone even if it spends the entire endgame shooting.

The [concurrent intake and shooting study](OVERLAP.md) compares the same hardware with independent intake and shooter clocks enabled.

## Climber tradeoffs

The [paired study](climbs26.csv) used 500 identical match contexts per row, changing one robot at a time. The default partner and opponent policies were situational. The Hopper build alone averaged 2.632 RP. With the same hopper upgrade, each climbing option earned less even when left unused.

| Equipment | Usable balls | Shoot throughout | Situational climb | Commit to climb |
|---|---:|---:|---:|---:|
| Hopper alone | 52 | 2.632 | — | — |
| Hopper + L1 | 44 | 2.552 | 2.552 | 2.522 |
| Hopper + L2 | 38 | 2.528 | 2.532 | 2.482 |
| Hopper + L3 | 32 | 2.462 | 2.462 | 2.394 |
| Base | 32 | 2.346 | — | — |
| Base + L1 | 24 | 2.312 | 2.310 | 2.308 |
| Base + L2 | 18 | 2.224 | 2.300 | 2.288 |
| Base + L3 | 12 | 2.172 | 2.256 | 2.268 |

For Hopper + L3, committing cost 23.5 alliance fuel and gained 19.3 teleop tower points compared with shooting on the same hardware. The paired RP change was −0.068 ± 0.054 (approximate 95% interval). With just 12 balls of space on Base + L3 the same choice gained 0.096 ± 0.058 RP. Adding the climber also changes weight, accuracy and reliability. Only within-row comparisons hold those constant. Dollar and labor limits are applied separately in the planner.

Each `climber` line specifies the action, displaced fuel count and extra seconds of fine alignment after travel and rotation. L1, L2 and L3 use **illustrative** costs of 8, 14 and 20 balls and 3, 4 and 5 seconds. Auto and endgame share hardware, so only the largest displacement applies. The model reserves eight preload slots. Legacy delay uses gross capacity so lost space does not also reduce instantaneous throughput.

The situational driver budgets approach, alignment, lift and a settling allowance. It estimates how many shots can score from current inventory and up to one reload, factoring in travel, intake, driver pace, accuracy and time remaining. It protects a reachable fuel RP and favors a climb that can complete Traversal. This is a local forecast without knowledge of future partner actions.

## Six generations and fresh opponents

We tested 12 policies per generation on 100 common draws of six robot profiles, seeds and rival policies. The best four by mean qualification RP (then points) survived. Eight distinct mutations from those parents changed one parameter each. Original policies, generation winners and single-setting variants of the default then faced the default opponent on 400 fresh shared draws each. This produced 7,200 training and 4,400 evaluation matches. The separate [build batch](builds26.csv) ran 96 builds and one population reference, each on 100 trials.

| Setting changed from default | RP change | Approximate 95% paired interval |
|---|---:|---:|
| Prefer neutral fuel | +0.278 | +0.200 to +0.355 |
| Commit to climb when equipped | +0.035 | −0.030 to +0.100 |
| Wait until reopening to return | −0.078 | −0.139 to −0.016 |
| Start firing at 50% full | −0.050 | −0.119 to +0.019 |
| Assign a supplier | −0.125 | −0.190 to −0.060 |

The highest [evaluation mean](evolution26.csv) was 2.760 RP with neutral preference, 75% fill, a three-second lead, independent robots and committed climbs. Policy evolution holds installed hardware fixed. The broad benefit of committing to climb is uncertain. The intervals use 1.96 standard errors of paired RP differences against the default and omit selection effects, multiple comparisons and model uncertainty.

**These are experiments.** The default red alliance averaged 234.6 points versus 159.8 clean points in the [earlier TBA sample](../validation26/README.md). Traversal occurred 6.25% of the time versus zero in that sample. Climb availability, reliability, capacity costs, alignment times and throughput still need calibration. TBA results alone cannot tell us why teams omitted a mechanism.

## Run it

From the repository root run `python3 ui.py`, open http://127.0.0.1:8765 and choose **New batch → 2026 · Strategy lab**. Select **Evolve strategies** for six generations using up to 100 trials per candidate. Results are stored next to that batch's replay. The replay shows the batch policy. To replay a different strategy, copy the season, change its strategy line and run a new batch.

```sh
cargo build --release
target/release/frcsim games/2026-strategy.game 500 42 --climb-study Hopper Tower1+Hopper Tower2+Hopper Tower3+Hopper Base Tower1 Tower2 Tower3 > strategy/climbs26.csv
target/release/frcsim games/2026-strategy.game 100 42 > strategy/builds26.csv
target/release/frcsim games/2026-strategy.game 100 42 --evolve 6 > strategy/evolution26.csv
```

In [the season](../games/2026-strategy.game), `strategy 75 4 0 0 1` specifies active-window fill percentage, seconds to head back before reopening, supplier flag, neutral preference flag and climb mode (0 skip, 1 situational, 2 commit). Neutral preference reduces perceived travel distance by three meters. Thresholds can change in close finishes or near a fuel RP. Situational climbing checks remaining time, loaded fuel, expected points and Traversal. The supplier is the available robot with the weakest expected shooter and aims for the strongest teammate's firing site.

`flow P50 32 4 4` specifies hopper capacity, intake and shooting rates in balls per second. The 20 Hz mechanism accumulator applies driver pace and splits legacy teleop delay between intake and discharge per full hopper. Autonomous follows the configured sequence. The first fuel action fires the preload and repeat allows a reload. `upgrade` adds capacity, intake and shooting rate to an equipped build.

The model conserves 504 balls across six spatial neutral piles, two supply sites per side, six hoppers and six receiving sites. Robots stop to handle fuel. Both alliances can deplete the same neutral piles. Simultaneous pickup order rotates each tick. Passes arrive at a receiver-specific staging site and require collection. Shots and misses recirculate immediately to neutral piles. There is no flight, interception, active defense or individual rolling-ball physics. The simulator evolves decision parameters within these behaviors.
