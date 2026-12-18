# How robots adapted during 2025 matches

**The most useful change for the budget build was leaving for the cage earlier.** With the example limits of 120 team-hours and $800 beyond the base robot, processor plus deep climb ranked first in both populations. It uses 100 hours and $660 in estimated parts. Test the climb window with a stopwatch before treating this as a design recommendation.

## Observed strategies

### Protect the climb when another cycle is expensive

Against the Michigan-calibrated field, processor plus deep climb started its finish with **38.6 seconds left**, compared with 17.6 seconds on fixed priorities. Successful finishes rose from 183 to 227 out of 300 matches. It made 894 completed processor attempts compared with 895 under the old policy. Almost no scoring volume was lost.

The adaptive build gained 0.16 alliance RP per match (approximate 95% paired interval +0.04 to +0.29). In the faster reference field, the same design committed with 19.9 seconds left and gained no clear advantage (−0.01 RP). The 38.6-second figure depends on the modeled 26.2-second productivity delay. It is an average decision time, not a programmed deadline.

### A flexible build can behave like a specialist

Give the calibrated candidate L2 through L4, processor and deep climb. With fixed priorities, all 895 teleop attempts went to the processor. Adaptive play used L4 on **808 of 891 attempts (91%)**, the processor on 34, and lower coral on 49. Only 76 of 300 matches involved multiple targets. The policy produced a strong preference for L4 without a rule telling it to favor that level. The measured gain was +0.11 RP, with an interval spanning zero.

For that same build in the faster field, processor share dropped from 293 of 892 attempts (33%) in the first half to 58 of 775 (7%) in the second. L1 and L2 together grew from under 1% to 44%. Finite supplies and occupied branches constrain late choices. The results do not isolate how much of the shift came from traffic, availability or bonus incentives.

### Switching targets can cost points

In the faster field the L2 + L3 + processor build averaged **3.70 RP adaptive versus 4.07 fixed**. This was the largest decline among 72 designs, so treat it as a case for further testing. Both policies completed 91 finishes in 100 matches. Adaptive robots made fewer processor and L3 attempts and more L1 attempts. The utility rule optimizes one action at a time and can sacrifice a better sequence of actions.

## Study design

| Population | Trials per build and policy | Mean adaptive minus fixed RP across 72 builds |
|---|---:|---:|
| [Michigan-calibrated](calibrated.csv) | 300 | +0.091 |
| [Reference profiles](reference.csv) | 100 | +0.038 |

Seed 931. The two batches ran 57,600 candidate simulations plus 3,800 reference matches. They used matched partners, opponents, starting slots and initial seeds. Only the candidate switched between utility and the prior policy within each pair. Different actions can consume random draws differently. The five reference profiles use utility in both arms. The Michigan field retains its fitted action frequencies. The averages weight each design equally. Builds share schedules, so their results are correlated.

The programmed rule weighs expected net points per second, pickup and travel, score margin, traffic, available pieces, partner capabilities and target claims, coverage and cooperation bonuses, and the expected cost of missing the finish. It favors continuing a productive action and prices the next pickup when time permits. The observed target shares and finish times were not specified in advance.

These are simulator findings. TBA score breakdowns do not establish the actual drive paths, decision times or individual scoring choices. The paired intervals use 1.96 standard errors and omit calibration uncertainty and selection across builds. See the [prior real-data check](../calibration/REPORT.md).
