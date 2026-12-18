# 2025 robot priorities
> See the [TBA validation report](calibration/REPORT.md) for the later evidence check. The ranking below uses the original assumptions.

**Prioritize L2 and L3 coral together if you have 70 team-hours and $430 left.** L3 had the highest average gain per team-hour. L2 unlocks it. At 95 hours and $600, add a shallow climb. The second autonomous piece uses another 25 hours and $40.

These are example estimates after a working drivetrain, L1 scoring, preload auto and parking. Change them in the [planner](http://127.0.0.1:8765). The goal here is average qualification ranking points (RP).

| Team-hours used | Parts | Best tested upgrades at these limits | RP/match | Wins |
|---:|---:|---|---:|---:|
| 0 | $0 | Base only | 2.69 | 36.7% |
| 35 | $240 | Processor | 3.17 | 46.7% |
| 70 | $430 | L2 and L3 | 3.61 | 51.3% |
| 95 | $600 | L2, L3, shallow climb | 3.75 | 52.7% |
| 120 | $640 | L2, L3, shallow climb, second auto piece | 3.94 | 58.0% |
| 175 | $990 | L2 through L4, shallow climb, second auto piece | 4.23 | 65.3% |
| 215 | $1,240 | L2 through L4, deep climb, second auto piece | 4.41 | 68.7% |

**If resources are tight**, processor-only is a viable alternative. Its benefit falls when the robot can already score higher coral. The processor and net strategies prioritize algae ahead of coral. A negative result for net scoring reflects that strategy and its opportunity cost.

**Leave room for testing.** The 120-hour build uses the full example time budget. Dropping the second auto piece frees 25 hours at a simulated cost of 0.19 RP per match.

Seed 42, 150 matched trials per build, 72 builds and 35 reference lineups. All candidates use the same 96% scoring reliability. Added complexity could reduce that in practice. Costs and performance are hypothetical. Small differences may be noise. [Batch data](calibration/previous/capability-results.csv)
