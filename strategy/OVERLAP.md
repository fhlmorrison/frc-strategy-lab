# Concurrent fuel collection and shooting

The [paired study season](../games/2026-overlap.game) uses the P10 chassis and P10/P30 opponents from the local REBUILT strategy model. This is a hypothetical performance experiment. No manual revision, external results or build budget was used. Existing hardware burdens remain. Concurrent operation has no extra burden in this test. The one-hour catalog value is a placeholder.

## Configuration

In a REBUILT season with `strategy`, add either a robot setting after the named robot and before copying it into a base, or a capability setting after the capability. Both require the strategy line first.

```text
overlap robot P10 3.6 1.5 0.20
```

```text
capability Concurrent 1 0 - - - - -
overlap capability Concurrent 3.6 1.5 0.20
```

The three values are the modeled radius around the assigned firing site in metres, maximum concurrent shooting speed in m/s, and fractional accuracy loss at that speed. These are assumptions to vary after measuring the robot. At half the configured speed, a 0.20 loss multiplies shot probability by 0.90. This simplified shooting zone uses the station's configured heading. It does not model trajectories, obstructions or turret tracking.

- Both the selected pile and the robot center must be inside the shooting zone. In this fixture home supplies and received passes can qualify. Neutral piles cannot.
- The intake keeps its original 0.4 m and 0.8 m/s pickup gates. During collection a separate shooter clock can advance when aligned within 0.14 rad, the hub is live and a ball was already loaded. A supplier assigned to feed a teammate does not take these shots.
- The default fill policy, passing, regular firing-site shots and climbing remain in place. Briefly running dry while collecting from a stocked pile no longer consumes an autonomous step. Model results depend on the finite supply at eligible piles.
- In a trace, `pickup+hit` and `pickup+miss` each mean one intake and one shot completed on the same 50 ms tick. Load stays constant. Staggered completions retain the single event labels. The [engine tests](../src/physics/fuel.rs) check stock, capacity, timing, movement, aim and scoring.

## Reproduction

Run from the repository root.

```sh
cargo build --release
mkdir -p runs
target/release/frcsim games/2026-overlap.game 400 2026 > runs/overlap-screen.csv
target/release/frcsim games/2026-overlap.game 300 26042 --events \
  AutoFuel+Hopper+Intake+Concurrent FastFuel+AutoFuel+Hopper+Intake+Concurrent \
  AutoFuel+Hopper+Intake FastFuel+AutoFuel+Hopper+Intake
```

## Results

The screen used 400 common match contexts per build across 192 builds (seed 2026). The event comparison used 300 shared seeds per finalist (seed 26042), 36 teams per event, 10 qualification rounds, a simulated draft and an eight-alliance bracket. Event win rates describe this field only.

| Shooter | Concurrent | Alliance score | Match wins | Event titles |
|---|---|---:|---:|---:|
| 7/s | No | 511.75 | 86.50% | 103/300 |
| 7/s | Yes | 515.34 | 89.00% | 99/300 |
| 10/s | No | 516.17 | 88.50% | 94/300 |
| 10/s | Yes | 519.10 | 89.75% | 100/300 |

All four use a 75-ball hopper, 8/s intake, two autonomous fuel steps and no climber. The 10/s concurrent build led the match screen. The 7/s sequential build won the most events of the four. Approximate individual 95% event-rate margins are ±5.3 percentage points, larger than the observed differences. These are not paired difference intervals. There is no clear event winner.

The time saved depends on supply within shooting range. Measure sustained pickup and shot accuracy together at several speeds, then retest with measured range and any added mechanism burden. The experiment cannot distinguish dual from full-width launchers.
