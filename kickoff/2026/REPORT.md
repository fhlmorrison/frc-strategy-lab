# Kickoff study

**FastFuel+AutoFuel+Hopper** minimizes the largest RP gap to each scenario winner across 54 feasible designs.
Worst estimated gap 0.170 RP. Seed 42, 100 matched trials per build per scenario.

hours 95/120 · parts 515/800 · mechanical 42.25/75 · software 26.5/35 · test 26.25/35 · kg 5/12 · liters 27/36 · amps 40/75

| Scenario | Winner | Chosen RP | Gap | Gain vs base ± 1.96 SE |
|---|---|---:|---:|---:|
| Nominal | AutoFuel+Hopper+Intake | 3.520 | 0.030 | +0.760 ± 0.238 |
| Lower accuracy | AutoFuel+Hopper+Intake | 3.200 | 0.170 | +0.400 ± 0.233 |
| Slower pickup | AutoFuel+Tower1+Hopper+Intake | 3.240 | 0.110 | +0.550 ± 0.242 |
| Slower scoring | FastFuel+AutoFuel+Hopper | 3.530 | 0.000 | +0.720 ± 0.249 |
| Harder finish | AutoFuel+Hopper+Intake | 3.500 | 0.050 | +0.740 ± 0.234 |
| Slower drive | FastFuel+AutoFuel+Hopper | 3.520 | 0.000 | +0.690 ± 0.236 |

## RP lost if omitted after redesign

| Capability | Minimum | Mean | Maximum |
|---|---:|---:|---:|
| Hopper | 0.180 | 0.273 | 0.340 |
| AutoFuel | 0.120 | 0.257 | 0.350 |
| FastFuel | 0.000 | 0.050 | 0.270 |
| Intake | 0.000 | 0.048 | 0.110 |
| Tower1 | 0.000 | 0.018 | 0.110 |
| AutoClimb | 0.000 | 0.000 | 0.000 |
| Tower2 | 0.000 | 0.000 | 0.000 |
| Tower3 | 0.000 | 0.000 | 0.000 |

Prototype priority — test the assumption behind **Lower accuracy** against **AutoFuel+Hopper+Intake**.

Scenarios are stress tests with no assigned probabilities. Paired intervals describe match sampling only. Selection and model errors can be larger.
