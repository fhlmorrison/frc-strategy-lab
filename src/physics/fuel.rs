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
                let yaw = if job == Job::Fire {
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
        if (body.p - plan.target).len() > 0.4 || body.v.len() > 0.8 {
            return "drive";
        }
        if plan.yaw.is_some_and(|y| wrap(y - body.yaw).abs() > 0.14) {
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
        let pace = 0.7 + 0.25 * a.driver.skill + 0.1 * a.driver.risk;
        self.progress[i] += DT * rate * pace
            / (1.
                + if phase == 0 {
                    0.
                } else {
                    0.5 * b.delay * rate / b.hopper as f64
                });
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
                self.load[i] -= 1;
                if phase == 0 && self.load[i] == 0 {
                    a.auto += 1;
                }
                let hit = a.rng.unit() < b.quality;
                // Hub returns and misses go back into the contested neutral zone.
                self.stock[(a.rng.next() % 6) as usize] += 1;
                if hit {
                    s.flow[3] += u32::from(self.reopened[i / 3]);
                    s.credit(self.game, plan.step.id, phase, &mut a.rng);
                    "hit"
                } else {
                    "miss"
                }
            }
            Job::Idle => unreachable!(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    const SEASON: &str = include_str!("../../games/2026-strategy.game");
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
