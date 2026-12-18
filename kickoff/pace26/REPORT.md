# Kickoff study

**FastFuel+AutoFuel+Hopper** minimizes the largest RP gap to each scenario winner across 54 feasible designs.
Worst estimated gap 0.153 RP. Seed 42, 150 matched trials per build per scenario.

hours 95/120 · parts 515/800 · mechanical 42.25/75 · software 26.5/35 · test 26.25/35 · kg 5/12 · liters 27/36 · amps 40/75

| Scenario | Winner | Chosen RP | Gap | Gain vs base ± 1.96 SE |
|---|---|---:|---:|---:|
| Nominal | AutoFuel+Hopper+Intake | 3.360 | 0.060 | +0.847 ± 0.202 |
| Lower accuracy | AutoFuel+Hopper+Intake | 3.120 | 0.113 | +0.580 ± 0.204 |
| Slower pickup | AutoFuel+Tower1+Hopper+Intake | 3.100 | 0.133 | +0.593 ± 0.198 |
| Slower scoring | FastFuel+AutoFuel+Hopper | 3.433 | 0.000 | +0.820 ± 0.211 |
| Harder finish | AutoFuel+Hopper+Intake | 3.347 | 0.073 | +0.813 ± 0.198 |
| Slower drive | FastFuel+AutoFuel+Hopper | 3.340 | 0.000 | +0.780 ± 0.200 |
| Michigan pace | AutoFuel+Hopper+Intake | 2.693 | 0.153 | +0.987 ± 0.219 |

## RP lost if omitted after redesign

| Capability | Minimum | Mean | Maximum |
|---|---:|---:|---:|
| Hopper | 0.200 | 0.334 | 0.473 |
| AutoFuel | 0.153 | 0.330 | 0.473 |
| Intake | 0.000 | 0.056 | 0.133 |
| FastFuel | 0.000 | 0.049 | 0.280 |
| Tower1 | 0.000 | 0.010 | 0.073 |
| AutoClimb | 0.000 | 0.000 | 0.000 |
| Tower2 | 0.000 | 0.000 | 0.000 |
| Tower3 | 0.000 | 0.000 | 0.000 |

Prototype priority — test the assumption behind **Michigan pace** against **AutoFuel+Hopper+Intake**.

Scenarios are stress tests with no assigned probabilities. Paired intervals describe match sampling only. Selection and model errors can be larger.
