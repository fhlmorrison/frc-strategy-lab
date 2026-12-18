# Kickoff study

**L2+Deep+SecondAuto** minimizes the largest RP gap to each scenario winner across 27 feasible designs.
Worst estimated gap 0.080 RP. Seed 42, 100 matched trials per build per scenario.

hours 120/120 · parts 640/800 · mechanical 60.25/75 · software 27.5/35 · test 32.25/35 · kg 7/12

| Scenario | Winner | Chosen RP | Gap | Gain vs base ± 1.96 SE |
|---|---|---:|---:|---:|
| Nominal | L2+Deep+SecondAuto | 2.670 | 0.000 | +0.830 ± 0.248 |
| Lower accuracy | L2+Deep+SecondAuto | 2.670 | 0.000 | +0.980 ± 0.271 |
| Slower pickup | L2+Deep+SecondAuto | 2.680 | 0.000 | +0.780 ± 0.274 |
| Slower scoring | L2+Deep+SecondAuto | 2.670 | 0.000 | +0.650 ± 0.263 |
| Harder finish | L2+Processor+Shallow+SecondAuto | 2.310 | 0.080 | +0.390 ± 0.187 |
| Slower drive | L2+Deep+SecondAuto | 2.560 | 0.000 | +0.620 ± 0.239 |

## RP lost if omitted after redesign

| Capability | Minimum | Mean | Maximum |
|---|---:|---:|---:|
| Deep | 0.000 | 0.130 | 0.200 |
| L2 | 0.060 | 0.108 | 0.170 |
| SecondAuto | 0.060 | 0.105 | 0.170 |
| Processor | 0.000 | 0.012 | 0.070 |
| Shallow | 0.000 | 0.007 | 0.040 |
| L3 | 0.000 | 0.000 | 0.000 |
| Net | 0.000 | 0.000 | 0.000 |

Prototype priority — test the assumption behind **Harder finish** against **L2+Processor+Shallow+SecondAuto**.

Scenarios are stress tests with no assigned probabilities. Paired intervals describe match sampling only. Selection and model errors can be larger.
