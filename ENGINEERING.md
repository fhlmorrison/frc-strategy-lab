# 2025 build decision

**Prototype the deep climb first.** Both leading designs use it. Keep the processor option open if software and testing time are tight. The L2 design needs 20 more team-hours and its ranking-point advantage is uncertain.

The example assumes 120 team-hours, $800 and 12 kg available beyond the base robot, with at most 75 mechanical, 35 software and 35 integration/test hours. Of 72 designs, 27 fit. These are planning estimates. Replace the example constraints in the [local planner](http://127.0.0.1:8765).

| | L2 + deep + second auto | Processor + deep |
|---|---:|---:|
| Mechanical / software / test hours | 60.25 / 27.5 / 32.25 | 63.25 / 11.75 / 25 |
| Parts / added mass | $640 / 7 kg | $660 / 8 kg |
| Modeled piece reliability | 94% | 93% |
| Modeled breakdown probability | 2.49% | 2.98% |
| Qualification RP per match | 2.90 | 2.81 |
| Mean qualification rank out of 36 | 10.48 | 10.43 |
| Made playoffs | 89/100 | 89/100 |
| Reached finals | 7/100 | 16/100 |
| Won the event | 2/100 | 5/100 |

The [build batch](engineering.csv) used seed 984 and 200 matched trials per design and policy against the Michigan-calibrated field. The 0.09 RP lead has an approximate paired 95% interval of −0.05 to +0.23 before accounting for design selection. It does not establish a winner.

## What to measure

1. **Scoring reliability.** The [sensitivity sweep](sensitivity.csv) varied only the L2 candidate. It averaged 2.805 RP at 80% quality and 2.825 at 85%, crossing the alternative's 2.81. This broad test grid is a guide for practice, not an exact minimum.
2. **Time lost per attempt.** Adding five seconds to the L2 design's fitted delay dropped it to 2.79 RP. Test complete pickup and placement cycles with traffic.
3. **Climb timing.** The adaptive L2 design committed to its finish with 34.8 seconds left and finished successfully in 150/200 matches. Fixed priorities committed with 17.7 seconds left and succeeded in 97/200. These times depend on the fitted delay and assumed climb duration.

The [event study](events.csv) used 100 simulated events per design with the same seeds. The draft and tie rules are simplified. Two versus five titles is too little evidence to select a design. The model does not estimate advancement to a district or world championship. See the [TBA validation limits](calibration/REPORT.md).
