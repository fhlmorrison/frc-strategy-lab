//! REBUILT uses discrete balls and fractional mechanism progress at 20 Hz.
use super::*;

#[derive(Clone, Copy, PartialEq)]
enum Job {
    Gather(usize),
    Fire,
    Feed(usize),
    Idle,
}
pub(super) struct World<'a> {
    game: &'a Game,
    // Six neutral piles, four home supplies and a receiving pile at each firing site.
    stock: [u32; 16],
    pos: [V; 16],
    load: [u32; 6],
    job: [Job; 6],
    progress: [f64; 6],
    shooting: [f64; 6],
    aiming: [bool; 6],
    live: [bool; 2],
    reopened: [bool; 2],
}
impl Robot {
    pub(crate) fn usable_capacity(&self, g: &Game) -> u32 {
        // Auto and endgame share the same climbing mechanism.
        let lost = self
            .auto
            .iter()
            .chain([&self.finish])
            .map(|step| g.actions[step.id].displacement)
            .max()
            .unwrap_or(0);
        self.hopper.saturating_sub(lost).max(8)
    }
}
impl<'a> World<'a> {
    pub(super) fn new(g: &'a Game) -> Self {
        let f = g.field.as_ref().unwrap();
        let mut pos = [V::default(); 16];
        let mut stock = [0; 16];
        for i in 0..6 {
            pos[i] = V(
                f.size.0 / 2. + if i < 3 { -0.75 } else { 0.75 },
                1.3 + 2.7 * (i % 3) as f64,
            );
            stock[i] = 60;
            pos[10 + i] = f.site(&f.targets[&g.rebuilt.unwrap().fuel], i);
        }
        for i in 0..4 {
            let p = V(1.2, if i % 2 == 0 { 1.1 } else { 6.95 });
            pos[6 + i] = if i < 2 { p } else { f.size - p };
            stock[6 + i] = 24;
        }
        Self {
            game: g,
            stock,
            pos,
            load: [8; 6],
            job: [Job::Idle; 6],
            progress: [0.; 6],
            shooting: [0.; 6],
            aiming: [false; 6],
            live: [true; 2],
            reopened: [false; 2],
        }
    }
    pub(super) fn total(&self) -> u32 {
        self.stock.iter().chain(&self.load).sum()
    }
    pub(super) fn trace(&self, i: usize) -> String {
        let piles = if i == 0 {
            self.stock
                .iter()
                .map(u32::to_string)
                .collect::<Vec<_>>()
                .join("|")
        } else {
            String::new()
        };
        format!(",{},{},{}", self.load[i], self.live[i / 3], piles)
    }
    pub(super) fn plan(
        &mut self,
        g: &Game,
        v: &utility::View,
        a: &mut [Agent; 6],
        phase: usize,
        first: usize,
    ) -> [Option<Plan>; 6] {
        let r = g.rebuilt.unwrap();
        let f = g.field.as_ref().unwrap();
        let t = g.clock[phase] * HZ - v.remaining;
        self.live = std::array::from_fn(|s| phase == 0 || active(t, s, first));
        self.reopened = std::array::from_fn(|s| {
            phase == 1 && t >= 5 * HZ && self.live[s] && !active(t - 5 * HZ, s, first)
        });
        let mut plans = [None; 6];
        for side in 0..2 {
            let [fill, lead, supply, contest, climb] = g.strategy.unwrap()[side];
            let slots = side * 3..side * 3 + 3;
            let ready = slots.clone().filter(|&j| !a[j].done && !a[j].finishing);
            let power = |j: &usize| (a[*j].profile.shooter * a[*j].profile.quality * 100.) as u32;
            let feeder = ready.clone().min_by_key(power);
            let receiver = ready.max_by_key(power);
            let s = &v.scores[side];
            let fuel = s.hits[r.fuel];
            let margin = s.points.abs_diff(v.scores[1 - side].points);
            let urgent = r.thresholds[..2]
                .iter()
                .any(|&k| fuel < k && k - fuel <= 24);
            let live = self.live[side];
            let opening = !live && active(t + lead * HZ, side, first);
            for i in slots {
                let bot = &mut a[i];
                let b = bot.profile;
                let capacity = b.usable_capacity(g);
                let p = v.bodies[i].p;
                let qty = self.load[i];
                let old = self.job[i];
                if bot.done {
                    continue;
                }
                if phase == 0 {
                    let Some(step) = b.auto.get(bot.auto) else {
                        self.job[i] = Job::Idle;
                        continue;
                    };
                    if step.id != r.fuel {
                        plans[i] = bot.decide(g, v, i, phase, false);
                        continue;
                    }
                } else {
                    let end = b.finish;
                    let pts = g.actions[end.id].pts[1];
                    let tower = s.end + s.hits[r.tower] * g.actions[r.tower].pts[0];
                    let traversal = tower < r.thresholds[2] && tower + pts >= r.thresholds[2];
                    let climb = b.climb_mode.unwrap_or(climb);
                    let d = bot.driver;
                    let travel = |x: V, y: V| {
                        utility::travel(
                            (x - y).len(),
                            d.speed * (0.55 + 0.3 * d.skill + 0.15 * d.risk),
                            d.accel,
                        )
                    };
                    let cost = end.time as f64
                        + g.actions[end.id].alignment as f64
                        + travel(p, f.site(&f.targets[&end.id], i))
                        + 1.5;
                    let remaining = v.remaining as f64 * DT;
                    let mut commit = bot.finishing;
                    if !commit
                        && pts > 0
                        && climb != 0
                        && remaining <= cost
                        && remaining + 0.5 >= cost
                    {
                        // Compare firing the load and one feasible reload with climbing.
                        let site = self.pos[10 + i];
                        let pace = 0.7 + 0.25 * d.skill + 0.1 * d.risk;
                        let seconds =
                            |rate: f64| (1. / rate + 0.5 * b.delay / b.hopper as f64) / pace;
                        let shot = seconds(b.shooter);
                        let available = (remaining - travel(p, site)).max(0.);
                        let loaded = (qty as f64).min(available / shot);
                        let mut balls = loaded;
                        for k in 0..16 {
                            if self.stock[k] == 0
                                || (6..10).contains(&k) && (k - 6) / 2 != side
                                || k >= 10 && k != 10 + i
                            {
                                continue;
                            }
                            let start = if qty == 0 { p } else { site };
                            let spare = if qty == 0 {
                                remaining
                            } else {
                                available - loaded * shot
                            };
                            let time =
                                spare - travel(start, self.pos[k]) - travel(self.pos[k], site);
                            let extra = (time / (seconds(b.intake) + shot))
                                .min(capacity.min(self.stock[k]) as f64);
                            balls = balls.max(loaded + extra);
                        }
                        let expected = balls.floor() * b.quality;
                        let finish = pts as f64
                            * end.p
                            * (1. - 0.24 * (1. - d.skill) - 0.16 * d.risk * d.risk);
                        let fuel_bonus = r.thresholds[..2]
                            .iter()
                            .any(|&k| fuel < k && (k - fuel) as f64 <= expected);
                        commit = climb == 2 || traversal || (!fuel_bonus && finish > expected);
                    }
                    if commit {
                        bot.finishing = true;
                        self.job[i] = Job::Idle;
                        plans[i] = bot.decide(g, v, i, phase, true);
                        continue;
                    }
                }
                let late = v.remaining < 6 * HZ;
                let need = if phase == 1 && (urgent || (margin < 15 && v.remaining < 20 * HZ)) {
                    fill.min(40)
                } else {
                    fill
                };
                let full = qty >= capacity;
                let fire = qty > 0
                    && (full
                        || opening
                        || late
                        || (live
                            && (old == Job::Fire
                                || qty * 100 >= need * capacity
                                || phase == 0 && bot.auto == 0)));
                let feed =
                    phase == 1 && supply == 1 && Some(i) == feeder && receiver != feeder && !late;
                let job = if feed
                    && qty > 0
                    && (full || old == Job::Feed(receiver.unwrap()) || qty * 2 >= capacity)
                {
                    Job::Feed(receiver.unwrap())
                } else if fire {
                    Job::Fire
                } else {
                    let mut best = f64::INFINITY;
                    let mut choice = if qty > 0 { Job::Fire } else { Job::Idle };
                    for k in 0..16 {
                        if self.stock[k] == 0
                            || (6..10).contains(&k) && (k - 6) / 2 != side
                            || k >= 10 && k != 10 + i
                        {
                            continue;
                        }
                        let mut distance = (p - self.pos[k]).len();
                        if k < 6 && (contest == 1 || feed) {
                            distance -= 3.
                        }
                        if old == Job::Gather(k) {
                            distance -= 1.5
                        }
                        if distance < best {
                            best = distance;
                            choice = Job::Gather(k)
                        }
                    }
                    choice
                };
                if old != job {
                    self.progress[i] = 0.;
                }
                self.job[i] = job;
                let target = match job {
                    Job::Fire => self.pos[10 + i],
                    Job::Gather(k) => self.pos[k],
                    Job::Feed(_) => p,
                    Job::Idle => continue,
                };
                // Aim while collecting only at piles inside the modeled firing zone.
                let aim = matches!(job, Job::Gather(_))
                    && live
                    && !feed
                    && b.overlap
                        .is_some_and(|spec| (target - self.pos[10 + i]).len() <= spec.radius);
                self.aiming[i] = aim;
                let yaw = if job == Job::Fire || aim {
                    f.facing
                        .get(&(false, r.fuel))
                        .map(|x| wrap(x[i % 3] + if side == 1 { std::f64::consts::PI } else { 0. }))
                } else {
                    None
                };
                plans[i] = Some(Plan {
                    target,
                    yaw,
                    step: Step {
                        id: r.fuel,
                        time: 0,
                        p: 1.,
                    },
                    pickup: matches!(job, Job::Gather(_)),
                    ticks: 0,
                    lost_ticks: 0,
                });
            }
        }
        plans
    }
    pub(super) fn act(
        &mut self,
        i: usize,
        a: &mut Agent,
        body: Body,
        plan: Plan,
        s: &mut Score,
        phase: usize,
    ) -> &'static str {
        let loaded = self.load[i] > 0;
        let event = self.primary(i, a, body, plan, s, phase);
        let Some(spec) = a.profile.overlap else {
            return event;
        };
        let speed = body.v.len();
        // Use pre-tick inventory. A newly acquired ball cannot be fired instantly.
        if !self.aiming[i]
            || !loaded
            || !self.live[i / 3]
            || (body.p - self.pos[10 + i]).len() > spec.radius
            || speed > spec.speed
            || plan.yaw.is_some_and(|y| wrap(y - body.yaw).abs() > 0.14)
        {
            self.shooting[i] = 0.;
            return event;
        }
        self.shooting[i] += increment(a, phase, a.profile.shooter);
        if self.shooting[i] < 1. {
            return event;
        }
        self.shooting[i] -= 1.;
        let quality = a.profile.quality * (1. - spec.loss * speed / spec.speed);
        let hit = self.fire(i, a, s, phase, quality);
        match (event == "pickup", hit) {
            (true, true) => "pickup+hit",
            (true, false) => "pickup+miss",
            (false, true) => "hit",
            (false, false) => "miss",
        }
    }

    fn fire(&mut self, i: usize, a: &mut Agent, s: &mut Score, phase: usize, quality: f64) -> bool {
        self.load[i] -= 1;
        // A faster shooter may briefly starve between pickups in the same auto cycle.
        let collecting = matches!(self.job[i], Job::Gather(k) if self.stock[k] > 0);
        if phase == 0 && self.load[i] == 0 && !collecting {
            a.auto += 1;
        }
        let hit = a.rng.unit() < quality;
        // Hub returns and misses go back into the contested neutral zone.
        self.stock[(a.rng.next() % 6) as usize] += 1;
        if hit {
            s.flow[3] += u32::from(self.reopened[i / 3]);
            s.credit(
                self.game,
                self.game.rebuilt.unwrap().fuel,
                phase,
                &mut a.rng,
            );
        }
        hit
    }

    fn primary(
        &mut self,
        i: usize,
        a: &mut Agent,
        body: Body,
        plan: Plan,
        s: &mut Score,
        phase: usize,
    ) -> &'static str {
        if (body.p - plan.target).len() > 0.4 || body.v.len() > 0.8 {
            return "drive";
        }
        if !plan.pickup && plan.yaw.is_some_and(|y| wrap(y - body.yaw).abs() > 0.14) {
            return "align";
        }
        let b = a.profile;
        let job = self.job[i];
        let (rate, event) = match job {
            Job::Gather(_) => (b.intake, "intaking"),
            Job::Fire if !self.live[i / 3] => return "banked",
            Job::Fire => (b.shooter, "scoring"),
            Job::Feed(_) => (b.shooter, "passing"),
            Job::Idle => return "idle",
        };
        self.progress[i] += increment(a, phase, rate);
        if self.progress[i] < 1. {
            return event;
        }
        self.progress[i] -= 1.;
        match job {
            Job::Gather(k) => {
                if self.stock[k] == 0 {
                    return "empty";
                }
                self.stock[k] -= 1;
                s.flow[0] += u32::from(k < 6);
                s.flow[2] += u32::from(k >= 10);
                self.load[i] += 1;
                "pickup"
            }
            Job::Feed(j) => {
                self.load[i] -= 1;
                if a.rng.unit() < b.quality {
                    self.stock[10 + j] += 1;
                    s.flow[1] += 1;
                    "pass"
                } else {
                    self.stock[i] += 1;
                    "miss"
                }
            }
            Job::Fire => {
                if self.fire(i, a, s, phase, b.quality) {
                    "hit"
                } else {
                    "miss"
                }
            }
            Job::Idle => unreachable!(),
        }
    }
}

fn increment(a: &Agent, phase: usize, rate: f64) -> f64 {
    let b = a.profile;
    let pace = 0.7 + 0.25 * a.driver.skill + 0.1 * a.driver.risk;
    DT * rate * pace
        / (1.
            + if phase == 0 {
                0.
            } else {
                0.5 * b.delay * rate / b.hopper as f64
            })
}

#[cfg(test)]
mod tests {
    use super::*;
    const SEASON: &str = include_str!("../../games/2026-strategy.game");

    #[test]
    fn concurrent_replay_preserves_inventory_and_live_windows() {
        let source = format!("{SEASON}\noverlap robot P10 3.6 1.5 0.2");
        check_overlap_trace(&source, "0");
        // Leave home stock for teleop by stopping auto after the preload.
        check_overlap_trace(&source.replace("P10 fuel:2,fuel:2", "P10 fuel:2"), "1");
    }

    fn check_overlap_trace(source: &str, expected_phase: &str) {
        let g = parse(source);
        let mut trace = Vec::new();
        let scores = simulate(&g, [0; 6], 42, Some(&mut trace));
        let mut loads = [8; 6];
        let mut stock = 0;
        let mut hits = [0; 2];
        let mut combined = 0;
        let mut off = false;
        for row in std::str::from_utf8(&trace).unwrap().lines().skip(1) {
            let x = row.split(',').collect::<Vec<_>>();
            let i = number(x[2]) as usize;
            if i == 0 {
                stock = x[16].split('|').map(number).sum::<u32>();
            }
            let qty = number(x[14]);
            assert!(qty <= g.robots[0].usable_capacity(&g));
            if x[8] == "fuel" {
                off |= x[15] == "false";
                if matches!(x[9], "pickup+hit" | "pickup+miss") {
                    combined += usize::from(x[1] == expected_phase);
                    assert!(loads[i] > 0);
                    assert_eq!(qty, loads[i]);
                }
                if x[9].ends_with("hit") || x[9].ends_with("miss") {
                    assert_eq!(x[15], "true");
                    hits[i / 3] += u32::from(x[9].ends_with("hit"));
                }
            }
            loads[i] = qty;
            if i == 5 {
                assert_eq!(stock + loads.iter().sum::<u32>(), 504);
            }
        }
        assert!(combined > 0 && off);
        assert_eq!(hits, scores.map(|s| s.hits[g.rebuilt.unwrap().fuel]));
    }

    #[test]
    fn overlap_requires_loaded_aligned_live_shot_in_range() {
        let mut g = parse(include_str!("../../games/2026-overlap.game"));
        assert!(g.catalog.named("AutoFuel+Hopper+Intake").overlap.is_none());
        let mut bot = g.catalog.named("AutoFuel+Hopper+Intake+Concurrent");
        bot.quality = 1.;
        bot.overlap.as_mut().unwrap().loss = 1.;
        g.robots[0] = bot;
        let mut w = World::new(&g);
        let mut a = Agent {
            profile: &g.robots[0],
            driver: g.field.as_ref().unwrap().drivers[&0],
            auto: 0,
            cargo: 0,
            finishing: false,
            done: false,
            current: None,
            progress: 0,
            rng: Random(1),
            jitter: 1.,
        };
        let mut score = empty_score(&g);
        let pos = w.pos[6];
        let plan = Plan {
            target: pos,
            yaw: Some(0.),
            step: g.robots[0].tele[0],
            pickup: true,
            ticks: 0,
            lost_ticks: 0,
        };
        w.job[0] = Job::Gather(6);
        w.aiming[0] = true;
        let mut tick = |p, speed, yaw, live, load| {
            w.live[0] = live;
            w.load[0] = load;
            w.shooting[0] = 0.99;
            w.progress[0] = 0.99;
            let body = Body {
                p,
                v: V(speed, 0.),
                yaw,
                omega: 0.,
            };
            w.act(0, &mut a, body, plan, &mut score, 1)
        };
        assert_eq!(tick(pos, 0., 0., true, 0), "pickup");
        assert_eq!(tick(pos, 0., 0., false, 1), "pickup");
        assert_eq!(tick(pos, 0., 1., true, 1), "pickup");
        assert_eq!(tick(V(8., 4.), 0., 0., true, 1), "drive");
        assert_eq!(tick(pos, 1.6, 0., true, 1), "drive");
        assert_eq!(tick(pos, 1.5, 0., true, 1), "miss");
        assert_eq!(tick(pos, 0., 0., true, 1), "pickup+hit");
        assert_eq!(score.points, 1);
        w.load[0] = 1;
        w.fire(0, &mut a, &mut score, 0, 1.);
        assert_eq!(a.auto, 0);
        w.stock[6] = 0;
        w.load[0] = 1;
        w.fire(0, &mut a, &mut score, 0, 1.);
        assert_eq!(a.auto, 1);
    }

    #[test]
    fn supplier_conserves_stock_and_never_scores_when_off() {
        let mut g = parse(SEASON);
        g.strategy = Some([[50, 3, 1, 1, 0]; 2]);
        let team = [0, 2, 4, 3, 1, 0];
        let mut out = Vec::new();
        let scores = simulate(&g, team, 42, Some(&mut out));
        assert!(scores.iter().any(|s| s.flow[2] > 0 && s.flow[3] > 0));
        for s in scores {
            assert!(s.flow[2] <= s.flow[1]);
            assert_eq!(s.end, 0);
        }
        let trace = String::from_utf8(out).unwrap();
        let mut total = 0;
        for line in trace.lines().skip(1) {
            let x = line.split(',').collect::<Vec<_>>();
            let i = x[2].parse::<usize>().unwrap();
            if i == 0 {
                total = x[16].split('|').map(number).sum::<u32>();
            }
            let qty = number(x[14]);
            assert!(qty <= g.robots[team[i]].hopper);
            total += qty;
            if i == 5 {
                assert_eq!(total, 504);
            }
            if x[8] == "fuel" && x[9] == "hit" {
                assert_eq!(x[15], "true");
            }
        }
    }
    #[test]
    fn climber_space_is_shared_and_alignment_consumes_ticks() {
        let g = parse(SEASON);
        for (name, count) in [
            ("Base", 32),
            ("AutoClimb", 24),
            ("Tower3", 12),
            ("AutoClimb+Tower3+Hopper", 32),
        ] {
            assert_eq!(g.catalog.named(name).usable_capacity(&g), count);
        }
        let mut trace = Vec::new();
        simulate(&g, [1; 6], 12, Some(&mut trace));
        let text = String::from_utf8(trace).unwrap();
        let ticks = text
            .lines()
            .filter(|line| line.contains(",autoTower,lineup,") && line.contains(",0,0,P30,"))
            .count();
        assert_eq!(ticks, 3 * HZ as usize);
    }
    #[test]
    fn flow_upgrades_stack() {
        let g = parse(SEASON);
        let b = g.catalog.named("FastFuel+Hopper+Intake");
        assert_eq!((b.hopper, b.intake, b.shooter), (52, 6., 7.));
    }
}
