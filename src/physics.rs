mod fuel;
mod utility;
use super::*;
use std::ops::{Add, Mul, Sub};
const HZ: u32 = 20;
fn active(tick: u32, side: usize, first: usize) -> bool {
    let t = tick / HZ;
    !(10..110).contains(&t) || side == first ^ (((t - 10) / 25) % 2) as usize
}
const DT: f64 = 1. / HZ as f64;
#[derive(Clone, Copy, Default, Debug)]
struct V(f64, f64);
impl Add for V {
    type Output = Self;
    fn add(self, b: Self) -> Self {
        V(self.0 + b.0, self.1 + b.1)
    }
}
impl Sub for V {
    type Output = Self;
    fn sub(self, b: Self) -> Self {
        V(self.0 - b.0, self.1 - b.1)
    }
}
impl Mul<f64> for V {
    type Output = Self;
    fn mul(self, k: f64) -> Self {
        V(self.0 * k, self.1 * k)
    }
}
impl V {
    fn dot(self, b: Self) -> f64 {
        self.0 * b.0 + self.1 * b.1
    }
    fn len(self) -> f64 {
        self.dot(self).sqrt()
    }
    fn limit(self, max: f64) -> Self {
        if self.dot(self) > max * max {
            self * (max / self.len())
        } else {
            self
        }
    }
}
#[derive(Clone, Copy)]
struct Driver {
    skill: f64,
    risk: f64,
    speed: f64,
    accel: f64,
}
type Sites = [V; 3];
pub(super) struct Field {
    size: V,
    half_width: f64,
    start: Option<Sites>,
    facing: HashMap<(bool, usize), [f64; 3]>,
    targets: HashMap<usize, Sites>,
    sources: HashMap<usize, Sites>,
    pickup_times: HashMap<usize, f64>,
    preload: usize,
    drivers: HashMap<usize, Driver>,
    rocks: Vec<(V, f64)>,
}
fn positive(s: &str) -> f64 {
    let x: f64 = s.parse().expect("expected metres or drive limit");
    assert!(x.is_finite() && x > 0.);
    x
}
fn sites(s: &[&str]) -> Sites {
    assert_eq!(s.len(), 6);
    std::array::from_fn(|i| V(positive(s[2 * i]), positive(s[2 * i + 1])))
}
impl Field {
    pub(super) fn driver_traits(&self, index: usize) -> (f64, f64) {
        let d = self.drivers[&index];
        (d.skill, d.risk)
    }
    pub(super) fn set_traits(&mut self, index: usize, skill: f64, risk: f64) {
        let d = self.drivers.get_mut(&index).unwrap();
        d.skill = skill;
        d.risk = risk;
    }
    pub(super) fn retain_drivers(&mut self, n: usize) {
        self.drivers.retain(|&i, _| i < n)
    }
    pub(super) fn copy_driver(&mut self, from: usize, to: usize) {
        self.drivers.insert(to, self.drivers[&from]);
    }
    pub(super) fn new(w: &str, h: &str, r: &str) -> Self {
        Self {
            size: V(positive(w), positive(h)),
            half_width: positive(r),
            start: None,
            facing: HashMap::new(),
            targets: HashMap::new(),
            sources: HashMap::new(),
            pickup_times: HashMap::new(),
            preload: 0,
            drivers: HashMap::new(),
            rocks: vec![],
        }
    }
    pub(super) fn add(
        &mut self,
        f: &[&str],
        ids: &HashMap<&str, usize>,
        pools: &HashMap<&str, usize>,
        bots: &[Robot],
    ) {
        match f {
            ["face", kind, keys, a, b, c] => {
                let angles = [a, b, c].map(|v| v.parse::<f64>().unwrap().to_radians());
                assert!(angles.iter().all(|a| a.is_finite()));
                for k in keys.split(',') {
                    let key = match *kind {
                        "source" => (true, pools[k]),
                        "target" => (false, ids[k]),
                        _ => panic!("expected target or source"),
                    };
                    self.facing.insert(key, angles);
                }
            }
            ["start", pool, xy @ ..] => {
                self.preload = pools[*pool];
                self.start = Some(sites(xy))
            }
            ["target", keys, xy @ ..] => {
                for k in keys.split(',') {
                    self.targets.insert(ids[k], sites(xy));
                }
            }
            ["source", pool, xy @ ..] => {
                let (duration, coords) = if xy.len() == 7 {
                    (positive(xy[0]), &xy[1..])
                } else {
                    (0.75, xy)
                };
                self.pickup_times.insert(pools[*pool], duration);
                self.sources.insert(pools[*pool], sites(coords));
            }
            ["drive", name, s, r, v, a] => {
                let id = bots
                    .iter()
                    .position(|b| b.name == *name)
                    .expect("declare robot first");
                self.drivers.insert(
                    id,
                    Driver {
                        skill: prob(s),
                        risk: prob(r),
                        speed: positive(v),
                        accel: positive(a),
                    },
                );
            }
            ["obstacle", x, y, r] => {
                let p = V(positive(x), positive(y));
                for center in [p, self.size - p] {
                    self.rocks.push((center, positive(r)))
                }
            }
            _ => panic!("invalid field directive {f:?}"),
        }
    }
    pub(super) fn validate(&self, g: &Game) {
        for (i, a) in g.actions.iter().enumerate() {
            assert!(
                self.targets.contains_key(&i),
                "missing target {}",
                g.names[i]
            );
            assert!(
                a.pool == 0 || self.sources.contains_key(&a.pool),
                "missing source for {}",
                g.names[i]
            )
        }
        for i in 0..g.robots.len() {
            assert!(
                self.drivers[&i].speed * DT <= self.half_width,
                "drive too fast for tick size"
            )
        }
        for &p in self
            .start
            .as_ref()
            .expect("missing start")
            .iter()
            .chain(self.targets.values().flatten())
            .chain(self.sources.values().flatten())
        {
            assert!(
                p.0.min(p.1) >= self.half_width
                    && (self.size.0 - p.0).min(self.size.1 - p.1) >= self.half_width
                    && self
                        .rocks
                        .iter()
                        .all(|&(c, r)| square_gap(p - c, self.half_width).len() >= r),
                "unreachable site {p:?}"
            )
        }
    }
    fn site(&self, s: &Sites, i: usize) -> V {
        if i < 3 {
            s[i]
        } else {
            self.size - s[i - 3]
        }
    }
}
#[derive(Default, Clone, Copy)]
struct Body {
    yaw: f64,
    omega: f64,
    p: V,
    v: V,
}
// Vector from the obstacle center to the closest point on the bumper.
fn square_gap(delta: V, half: f64) -> V {
    delta - V(delta.0.clamp(-half, half), delta.1.clamp(-half, half))
}
fn wrap(a: f64) -> f64 {
    (a + std::f64::consts::PI).rem_euclid(std::f64::consts::TAU) - std::f64::consts::PI
}
impl Body {
    fn axes(self) -> [V; 2] {
        let (s, c) = self.yaw.sin_cos();
        [V(c, s), V(-s, c)]
    }
    // Swerve translation and rotation share the maximum wheel speed.
    fn turn(&mut self, goal: f64, half: f64, driver: Driver) -> f64 {
        let radius = half * std::f64::consts::SQRT_2;
        let error = wrap(goal - self.yaw);
        let alpha = driver.accel / radius * 1.5;
        let desired = error.signum()
            * (1.6 * alpha * error.abs())
                .sqrt()
                .min(error.abs() * 6.)
                .min(4.5)
                .min(driver.speed / radius);
        self.omega += (desired - self.omega).clamp(-alpha * DT, alpha * DT);
        self.yaw = wrap(self.yaw + self.omega * DT);
        (driver.speed - self.omega.abs() * radius).max(0.)
    }
    fn advance(&mut self, want: V, d: Driver) {
        self.v = self.v + (want.limit(d.speed) - self.v).limit(d.accel * DT);
        self.p = self.p + self.v * DT;
    }
    fn constrain(&mut self, f: &Field) {
        let [u, v] = self.axes();
        for &(c, r) in &f.rocks {
            let d = self.p - c;
            let bound = r + f.half_width * std::f64::consts::SQRT_2;
            if d.dot(d) > bound * bound {
                continue;
            }
            let gap = square_gap(V(d.dot(u), d.dot(v)), f.half_width);
            let delta = u * gap.0 + v * gap.1;
            if delta.dot(delta) < r * r {
                let n = normal(delta);
                self.p = self.p + n * (r - delta.len());
                self.v = self.v - n * self.v.dot(n).min(0.);
            }
        }
        let extent = f.half_width * (u.0.abs() + u.1.abs());
        for (x, v, max) in [
            (&mut self.p.0, &mut self.v.0, f.size.0),
            (&mut self.p.1, &mut self.v.1, f.size.1),
        ] {
            if *x < extent {
                *x = extent;
                *v = v.max(0.)
            }
            if *x > max - extent {
                *x = max - extent;
                *v = v.min(0.)
            }
        }
    }
}
fn normal(v: V) -> V {
    let l = v.len();
    if l > 1e-9 {
        v * (1. / l)
    } else {
        V(1., 0.)
    }
}
fn contact(a: &mut Body, b: &mut Body, width: f64) -> bool {
    let delta = b.p - a.p;
    if delta.dot(delta) >= 2. * width * width {
        return false;
    }
    let [ax, ay] = a.axes();
    let [bx, by] = b.axes();
    // Separating axes of both oriented squares. Each projection combines
    // one face half-width with the projected extent of the other body.
    let extent = 0.5 * width * (1. + ax.dot(bx).abs() + ax.dot(by).abs());
    let mut depth = f64::INFINITY;
    let mut n = V::default();
    for axis in [ax, ay, bx, by] {
        let distance = delta.dot(axis);
        let overlap = extent - distance.abs();
        if overlap <= 1e-9 {
            return false;
        }
        if overlap < depth {
            depth = overlap;
            n = axis * distance.signum()
        }
    }
    let correction = n * (depth * 0.5);
    a.p = a.p - correction;
    b.p = b.p + correction;
    let impulse = n * ((b.v - a.v).dot(n).min(0.) * 0.5);
    a.v = a.v + impulse;
    b.v = b.v - impulse;
    true
}
struct Agent<'a> {
    profile: &'a Robot,
    driver: Driver,
    auto: usize,
    cargo: usize,
    finishing: bool,
    done: bool,
    current: Option<usize>,
    progress: u32,
    rng: Random,
    jitter: f64,
}
#[derive(Clone, Copy)]
struct Plan {
    lost_ticks: u32,
    yaw: Option<f64>,
    step: Step,
    pickup: bool,
    target: V,
    ticks: u32,
}
impl Action {
    fn available(&self, elapsed: u32) -> bool {
        self.windows.is_empty()
            || self
                .windows
                .iter()
                .any(|&(a, b)| a * HZ <= elapsed && elapsed < b * HZ)
    }
    fn remaining_window(&self, elapsed: u32) -> bool {
        self.windows.is_empty() || self.windows.iter().any(|&(_, b)| elapsed < b * HZ)
    }
}
impl Agent<'_> {
    fn decide(
        &mut self,
        g: &Game,
        view: &utility::View,
        i: usize,
        phase: usize,
        adaptive: bool,
    ) -> Option<Plan> {
        let f = g.field.as_ref().unwrap();
        let b = self.profile;
        let d = self.driver;
        let s = &view.scores[i / 3];
        let body = view.bodies[i];
        let remaining = view.remaining;
        if self.done {
            return None;
        }
        let step = if phase == 0 {
            *b.auto.get(self.auto)?
        } else if adaptive && b.mix.is_empty() {
            if self.finishing {
                b.finish
            } else if let Some(step) = self.choose(g, view, i) {
                step
            } else {
                self.finishing = true;
                b.finish
            }
        } else {
            let distance = (f.site(&f.targets[&b.finish.id], i) - body.p).len();
            let reserve = b.finish.time as f64 + distance / d.speed + 0.4 + 4. * (1. - d.risk);
            let open = |x: &Step| {
                let action = &g.actions[x.id];
                action.remaining_window(g.clock[1] * HZ - remaining)
                    && s.hits[x.id] < action.cap
                    && (self.cargo == action.pool || s.left[action.pool] > 0)
            };
            let next = if b.mix.is_empty() {
                b.tele.iter().find(|x| open(x))
            } else if let Some(step) = b
                .tele
                .iter()
                .find(|x| Some(x.id) == self.current && open(x))
            {
                Some(step)
            } else {
                let weight = b
                    .tele
                    .iter()
                    .zip(&b.mix)
                    .filter(|(x, _)| open(x))
                    .map(|(_, w)| w)
                    .sum::<f64>();
                let mut roll = self.rng.unit() * weight;
                b.tele.iter().zip(&b.mix).find_map(|(x, w)| {
                    if !open(x) {
                        return None;
                    }
                    roll -= w;
                    (roll < 0.).then_some(x)
                })
            };
            self.finishing |= remaining as f64 * DT <= reserve || next.is_none();
            if self.finishing {
                b.finish
            } else {
                *next.unwrap()
            }
        };
        if self.current != Some(step.id) {
            self.progress = 0;
            self.current = Some(step.id);
            self.jitter = if phase == 0 {
                1.
            } else {
                1. + (self.rng.unit() - 0.5) * (0.4 - 0.3 * d.skill)
            }
        }
        let pool = g.actions[step.id].pool;
        let pickup = pool != 0 && self.cargo != pool;
        let sites = if pickup {
            &f.sources[&pool]
        } else {
            &f.targets[&step.id]
        };
        let seconds = if pickup {
            f.pickup_times[&pool]
        } else {
            step.time as f64
        };
        // Aggregate lost time is not mechanism dwell. Split it across both
        // approaches and charge none to a timed climb or auto routine.
        let delay = if phase == 1 && !self.finishing {
            b.delay * 0.5
        } else {
            0.
        };
        let factor = if phase == 0 || self.finishing {
            1.
        } else {
            (1.25 - 0.25 * d.skill - 0.18 * d.risk) * self.jitter
        };
        let facing = f.facing.get(&(pickup, if pickup { pool } else { step.id }));
        Some(Plan {
            yaw: facing
                .map(|angles| wrap(angles[i % 3] + if i >= 3 { std::f64::consts::PI } else { 0. })),
            step,
            pickup,
            target: f.site(sites, i),
            lost_ticks: (delay * factor * HZ as f64).round() as u32
                + g.actions[step.id].alignment * HZ,
            ticks: (seconds * factor * HZ as f64).ceil() as u32,
        })
    }
    fn execute(
        &mut self,
        g: &Game,
        s: &mut Score,
        body: Body,
        mut plan: Plan,
        hub: bool,
        phase: usize,
    ) -> &'static str {
        if (body.p - plan.target).len() > 0.27 || body.v.len() > 0.55 {
            self.progress = 0;
            return "drive";
        }
        if plan
            .yaw
            .is_some_and(|angle| wrap(angle - body.yaw).abs() > 0.14 || body.omega.abs() > 0.5)
        {
            self.progress = 0;
            return "align";
        }
        if !hub
            && !plan.pickup
            && g.rebuilt.is_some_and(|r| r.fuel == plan.step.id)
            && self.progress >= plan.lost_ticks
        {
            return "waiting";
        }
        self.progress += 1;
        if self.progress <= plan.lost_ticks {
            if g.actions[plan.step.id].alignment > 0 {
                return "lineup";
            }
            return "waiting";
        }
        if self.progress < plan.ticks + plan.lost_ticks {
            return if plan.pickup {
                "intaking"
            } else if g.actions[plan.step.id].pool != 0 {
                "scoring"
            } else {
                "settle"
            };
        }
        self.progress = 0;
        self.current = None;
        let pool = g.actions[plan.step.id].pool;
        if plan.pickup {
            // Another station may have taken the final piece on this tick.
            if s.left[pool] == 0 {
                if phase == 0 {
                    self.auto += 1
                }
                return "empty";
            }
            if self.cargo != 0 {
                s.left[self.cargo] += 1
            }
            s.left[pool] -= 1;
            self.cargo = pool;
            if !self.profile.mix.is_empty() {
                self.current = Some(plan.step.id)
            }
            return "pickup";
        }
        if phase == 0 {
            self.auto += 1
        }
        let id = plan.step.id;
        let before = s.hits[id];
        let pts = if pool != 0 {
            if self.cargo != pool || before >= g.actions[id].cap {
                return "blocked";
            }
            self.cargo = 0;
            if g.rebuilt.is_some_and(|r| r.fuel == id) {
                // Recycled loads. One independent accuracy roll per ball.
                s.left[pool] += 1;
                let mut points = 0;
                for _ in 0..8 {
                    if self.rng.unit() < self.profile.quality * plan.step.p {
                        points += s.credit(g, id, phase, &mut self.rng);
                    }
                }
                points
            } else if self.rng.unit() < self.profile.quality * plan.step.p {
                if g.actions[id].recycle {
                    s.left[pool] += 1;
                }
                s.credit(g, id, phase, &mut self.rng)
            } else {
                // A missed piece can be collected again, but is no longer onboard.
                s.left[pool] += 1;
                0
            }
        } else {
            if phase == 1 {
                let d = self.driver;
                plan.step.p *= 1. - 0.24 * (1. - d.skill) - 0.16 * d.risk * d.risk;
            }
            s.attempt(g, plan.step, phase, &mut self.rng)
        };
        if self.finishing {
            s.end += pts;
            self.done = true
        }
        if s.hits[plan.step.id] > before {
            "hit"
        } else {
            "miss"
        }
    }
}
// Estimate closest approach from the same pre-tick snapshot for all drivers.
// A head-on pair each passes to its own right. Braking leaves room to turn.
fn avoid(all: &[Body; 6], i: usize, want: V, half: f64) -> V {
    let speed = want.len();
    if speed < 0.6 {
        return want;
    }
    let forward = want * (1. / speed);
    let right = V(-forward.1, forward.0);
    let mut best = 0.;
    let mut side = 0.;
    for (j, other) in all.iter().enumerate() {
        if i == j {
            continue;
        }
        let d = other.p - all[i].p;
        if d.dot(d) > 16. || d.dot(forward) <= 0. {
            continue;
        }
        let relative = (want + all[i].v) * 0.5 - other.v;
        let t = (d.dot(relative) / relative.dot(relative).max(0.01)).clamp(0., 0.75);
        let gap = d - relative * t;
        let clearance = half * 2.5;
        if gap.dot(gap) >= clearance * clearance {
            continue;
        }
        let danger = (1. - gap.len() / clearance) * (1. - 0.45 * t);
        if danger > best {
            best = danger;
            side = if gap.dot(right) > 0.12 { -1. } else { 1. };
        }
    }
    want * (1. - 0.85 * best) + right * (speed.min(2.4) * side * best)
}
// Redirect a blocked approach along the obstacle tangent.
fn steer(f: &Field, body: Body, target: V, speed: f64, accel: f64) -> V {
    let delta = target - body.p;
    let mut dir = normal(delta);
    for &(c, r) in &f.rocks {
        let r = r + f.half_width * std::f64::consts::SQRT_2;
        let offset = c - body.p;
        let along = offset.dot(dir);
        if along <= 0. || along >= delta.len() {
            continue;
        }
        let perp = V(-dir.1, dir.0);
        let side = offset.dot(perp);
        if side.abs() < r + 0.06 {
            let sin = ((r + 0.08) / offset.len()).min(1.);
            let radial = normal(offset);
            dir = radial * (1. - sin * sin).sqrt() - V(-radial.1, radial.0) * (sin * side.signum());
            break;
        }
    }
    dir * speed
        .min((1.5 * accel * delta.len()).sqrt())
        .min(delta.len() * 5.)
}
// Teleop observations for the candidate slot only. The first and second
// halves count completed attempts, including misses, not tick-level intent.
pub(super) struct Observations {
    pub attempts: Vec<[u32; 2]>,
    pub varied: u32,
    pub finishes: u32,
    pub finish_seconds: f64,
    pub commitments: u32,
}
impl Observations {
    pub fn new(n: usize) -> Self {
        Self {
            attempts: vec![[0; 2]; n],
            varied: 0,
            finishes: 0,
            finish_seconds: 0.,
            commitments: 0,
        }
    }
}
pub(super) fn simulate(
    g: &Game,
    team: [usize; 6],
    seed: u64,
    trace: Option<&mut dyn std::io::Write>,
) -> [Score; 2] {
    run(g, team, seed, trace, None)
}
pub(super) fn observe(
    g: &Game,
    team: [usize; 6],
    seed: u64,
    slot: usize,
    adaptive: bool,
    obs: &mut Observations,
) -> [Score; 2] {
    run(g, team, seed, None, Some((slot, adaptive, obs)))
}
fn run(
    g: &Game,
    team: [usize; 6],
    seed: u64,
    mut trace: Option<&mut dyn std::io::Write>,
    mut observer: Option<(usize, bool, &mut Observations)>,
) -> [Score; 2] {
    let f = g.field.as_ref().expect("trace requires field");
    let mut rng = Random(seed);
    let mut bodies: [Body; 6] = std::array::from_fn(|i| Body {
        yaw: if i < 3 { std::f64::consts::PI } else { 0. },
        omega: 0.,
        p: f.site(f.start.as_ref().unwrap(), i),
        v: V::default(),
    });
    let mut agents = team.map(|id| Agent {
        profile: &g.robots[id],
        driver: {
            let mut d = f.drivers[&id];
            d.accel *= 45. / (45. + g.robots[id].kg);
            d
        },
        auto: 0,
        cargo: f.preload,
        finishing: false,
        done: false,
        current: None,
        progress: 0,
        rng: Random(rng.next()),
        jitter: 1.,
    });
    // Isolate failures from scoring RNG and preserve paired trial streams.
    let mut faults = Random(seed ^ 0xa8813c57);
    let failures = team.map(|id| {
        let roll = faults.unit();
        let tick = (faults.unit() * g.clock[1] as f64 * HZ as f64) as u32;
        if roll < g.robots[id].failure {
            tick
        } else {
            u32::MAX
        }
    });
    let mut scores = [empty_score(g), empty_score(g)];
    let mut first_attempt = None;
    let mut varied = false;
    let mut committed = false;
    let mut adaptive = [g.utility; 6];
    if let Some((slot, enabled, _)) = &observer {
        adaptive[*slot] = *enabled
    }
    if f.preload != 0 {
        for s in &mut scores {
            s.left[f.preload] = s.left[f.preload]
                .checked_sub(3)
                .expect("need three pieces to preload");
        }
    }
    let mut world = g.strategy.map(|_| fuel::World::new(g));
    if let Some(out) = trace.as_mut() {
        writeln!(
            out,
            "tick,phase,slot,robot,x_m,y_m,vx_mps,vy_mps,action,event,contact,alliance_score,yaw_rad,omega_rad_s{}",if world.is_some(){",load,hub_active,stock"}else{""}
        )
        .unwrap()
    }
    let mut first = 0;
    for phase in 0..2 {
        for a in &mut agents {
            a.progress = 0;
            a.current = None
        }
        let ticks = g.clock[phase] * HZ;
        for t in 0..ticks {
            let mut plans = [None; 6];
            let snapshot = bodies;
            let view = utility::View {
                bodies: &snapshot,
                team: &team,
                scores: &scores,
                remaining: ticks - t,
                intentions: std::array::from_fn(|i| agents[i].current),
            };
            for i in 0..6 {
                let a = &mut agents[i];
                if phase == 1 && t == failures[i] && !a.done {
                    a.done = true;
                    a.finishing = false;
                    a.current = None;
                }
                if world.is_none() {
                    plans[i] = a.decide(g, &view, i, phase, adaptive[i]);
                }
            }
            if let Some(w) = &mut world {
                plans = w.plan(g, &view, &mut agents, phase, first);
            }
            for i in 0..6 {
                let d = agents[i].driver;
                let pace = if phase == 0 {
                    1.
                } else {
                    0.55 + 0.3 * d.skill + 0.15 * d.risk
                };
                let want = plans[i].map_or(V::default(), |p| {
                    steer(f, bodies[i], p.target, d.speed * pace, d.accel)
                });
                let yaw = plans[i].and_then(|p| p.yaw).unwrap_or(snapshot[i].yaw);
                let available = bodies[i].turn(yaw, f.half_width, d);
                let command = avoid(&snapshot, i, want, f.half_width).limit(available);
                bodies[i].advance(command, d);
            }
            let mut contacts = [false; 6];
            for _ in 0..4 {
                let mut overlap = false;
                for j in 0..6 {
                    let (prev, rest) = bodies.split_at_mut(j);
                    for (i, b) in prev.iter_mut().enumerate() {
                        if contact(b, &mut rest[0], 2. * f.half_width) {
                            contacts[i] = true;
                            contacts[j] = true;
                            overlap = true
                        }
                    }
                }
                for b in &mut bodies {
                    b.constrain(f)
                }
                if !overlap {
                    break;
                }
            }
            let mut events = ["idle"; 6];
            for j in 0..6 {
                let i = if world.is_some() {
                    (j + t as usize) % 6
                } else {
                    j
                };
                if phase == 1 && t >= failures[i] && agents[i].done && !agents[i].finishing {
                    events[i] = "disabled";
                }
                if let Some(p) = plans[i] {
                    if let Some(w) = &mut world {
                        if p.step.id == g.rebuilt.unwrap().fuel {
                            events[i] =
                                w.act(i, &mut agents[i], bodies[i], p, &mut scores[i / 3], phase);
                            continue;
                        }
                    }
                    if phase == 1 && !p.pickup && !g.actions[p.step.id].available(t) {
                        events[i] = "closed";
                        continue;
                    }
                    events[i] = agents[i].execute(
                        g,
                        &mut scores[i / 3],
                        bodies[i],
                        p,
                        phase == 0 || active(t, i / 3, first),
                        phase,
                    )
                }
            }
            if let Some(w) = &world {
                debug_assert_eq!(w.total(), 504);
            }
            if let (1, Some((slot, _, obs))) = (phase, observer.as_mut()) {
                let k = *slot;
                if agents[k].finishing && !committed {
                    committed = true;
                    obs.commitments += 1;
                    obs.finish_seconds += (ticks - t) as f64 * DT;
                }
                if let Some(p) = plans[k] {
                    if agents[k].finishing {
                        obs.finishes += u32::from(events[k] == "hit");
                    } else if matches!(events[k], "hit" | "miss" | "pickup+hit" | "pickup+miss") {
                        obs.attempts[p.step.id][usize::from(t >= ticks / 2)] += 1;
                        if *first_attempt.get_or_insert(p.step.id) != p.step.id && !varied {
                            varied = true;
                            obs.varied += 1;
                        }
                    }
                }
            }
            if let Some(out) = trace.as_mut() {
                for i in 0..6 {
                    let b = bodies[i];
                    let side = i / 3;
                    writeln!(
                        out,
                        "{},{phase},{i},{},{:.4},{:.4},{:.4},{:.4},{},{},{},{},{:.5},{:.5}{}",
                        phase as u32 * g.clock[0] * HZ + t + 1,
                        agents[i].profile.name,
                        b.p.0,
                        b.p.1,
                        b.v.0,
                        b.v.1,
                        plans[i].map_or("-", |p| g.names[p.step.id].as_str()),
                        events[i],
                        contacts[i],
                        scores[side].points + scores[1 - side].gift,
                        b.yaw,
                        b.omega,
                        world.as_ref().map_or_else(String::new, |w| w.trace(i))
                    )
                    .unwrap();
                }
            }
        }
        if phase == 0 {
            if let Some(r) = g.rebuilt {
                first = match scores[0].hits[r.fuel].cmp(&scores[1].hits[r.fuel]) {
                    std::cmp::Ordering::Greater => 1,
                    std::cmp::Ordering::Less => 0,
                    _ => (rng.next() % 2) as usize,
                }
            }
            for s in &mut scores {
                s.auto = g
                    .auto
                    .as_ref()
                    .is_some_and(|(k, l)| s.hits[*k] == 3 && l.iter().any(|&id| s.hits[id] > 0))
            }
        }
    }
    scores
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn reusable_windows_and_count_thresholds() {
        let g = parse(
            "match 0 14 3 1
pool balls 3
action port 0 1 100 balls 0 0
action idle 0 0 3 - 0 0
recycle port
window port 2 6
window port 8 12
bonus_count 2 6 port
robot Bot - port:1 idle:1
field 16 8 .4
start balls 2 2 2 4 2 6
source balls .1 2 2 2 4 2 6
target port,idle 2 2 2 4 2 6
drive Bot 1 .5 4 5",
        );
        let mut trace = vec![];
        let [a, b] = simulate(&g, [0; 6], 42, Some(&mut trace));
        assert!(a.hits[0] > 3 && a.bonuses(&g, &b)[1]);
        let ticks = String::from_utf8(trace).unwrap();
        for line in ticks.lines().filter(|line| line.contains(",port,hit,")) {
            let tick = number(line.split(',').next().unwrap()) - 1;
            assert!((40..120).contains(&tick) || (160..240).contains(&tick));
        }
    }
    #[test]
    fn rebuilt_shifts_and_scoring() {
        for first in 0..2 {
            for t in 0..140 * HZ {
                let both = !(10 * HZ..110 * HZ).contains(&t);
                assert_eq!(active(t, 0, first) && active(t, 1, first), both);
                assert!(active(t, 0, first) || active(t, 1, first));
            }
            for (t, expected) in [(10, true), (35, false), (60, true), (85, false)] {
                assert_eq!(active(t * HZ, first, first), expected);
            }
        }
        let g = parse(include_str!("../games/2026.game"));
        let r = g.rebuilt.unwrap();
        let mut score = empty_score(&g);
        score.hits[r.fuel] = 100;
        score.hits[r.tower] = 2;
        score.end = 20;
        assert_eq!(score.bonuses(&g, &score), [true, false, true]);
        score.hits[r.fuel] = 360;
        score.end = 10;
        assert_eq!(score.bonuses(&g, &score), [true, true, false]);
        for s in simulate(&g, [1; 6], 42, None) {
            assert!(s.hits[r.tower] <= 2);
            assert!(s.end <= 60);
            assert_eq!(s.points, s.hits[r.fuel] + 15 * s.hits[r.tower] + s.end);
        }
    }
    #[test]
    fn guaranteed_breakdown_disables_teleop() {
        let mut g = parse(
            "match 0 1 3 1
action end 0 2 3 - 0 0
robot A - - end:1:1
field 10 5 .4
start - 1 1 1 2 1 3
target end 1 1 1 2 1 3
drive A 1 0 3 4",
        );
        assert_eq!(simulate(&g, [0; 6], 42, None)[0].end, 6);
        g.robots[0].failure = 1.;
        let mut trace = Vec::new();
        assert_eq!(simulate(&g, [0; 6], 42, Some(&mut trace))[0].end, 0);
        assert!(String::from_utf8(trace).unwrap().contains(",disabled,"));
    }
    #[test]
    fn acceleration_braking_and_walls() {
        let mut b = Body {
            p: V(1., 1.),
            v: V::default(),
            ..Body::default()
        };
        let d = Driver {
            speed: 3.,
            accel: 2.,
            skill: 1.,
            risk: 0.,
        };
        b.advance(V(10., 0.), d);
        assert_eq!(b.v.0, 0.1);
        for _ in 1..HZ {
            b.advance(V(10., 0.), d)
        }
        assert!((b.v.0 - 2.).abs() < 1e-8);
        for _ in 0..HZ {
            b.advance(V(10., 0.), d)
        }
        assert_eq!(b.v.0, 3.);
        b.advance(V::default(), d);
        assert_eq!(b.v.0, 2.9);
        b.constrain(&Field::new("4", "4", ".5"));
        assert_eq!(b.p.0, 3.5);
        assert_eq!(b.v.0, 0.);
    }
    #[test]
    fn heading_uses_short_arc_and_limits_turn_rate() {
        let driver = Driver {
            speed: 4.5,
            accel: 5.,
            risk: 0.,
            skill: 1.,
        };
        let mut b = Body {
            yaw: 179_f64.to_radians(),
            ..Default::default()
        };
        let target = (-179_f64).to_radians();
        assert!(b.turn(target, 0.46, driver) < driver.speed);
        assert!(b.omega > 0.);
        for _ in 0..40 {
            b.turn(target, 0.46, driver);
        }
        assert!(wrap(target - b.yaw).abs() < 0.001);
        let mut previous = b.omega;
        for _ in 0..40 {
            b.turn(0., 0.46, driver);
            assert!(b.omega.abs() <= 4.5);
            assert!((b.omega - previous).abs() <= 0.58);
            previous = b.omega;
        }
    }
    #[test]
    fn diagonal_bumper_clears_walls_and_other_robot() {
        let mut a = Body {
            yaw: std::f64::consts::FRAC_PI_4,
            ..Default::default()
        };
        let mut b = Body {
            p: V(1.1, 0.),
            ..Default::default()
        };
        assert!(contact(&mut a, &mut b, 1.));
        assert!(!contact(&mut a, &mut b, 1.));
        a.constrain(&Field::new("5", "5", ".5"));
        assert!((a.p.0 - 0.5_f64.sqrt()).abs() < 1e-8);
    }
    #[test]
    fn head_on_drivers_steer_apart_before_contact() {
        let mut bodies = [Body {
            p: V(10., 10.),
            ..Default::default()
        }; 6];
        bodies[0].p = V(1., 1.);
        bodies[1].p = V(3., 1.);
        bodies[0].v = V(2., 0.);
        bodies[1].v = V(-2., 0.);
        let left = avoid(&bodies, 0, bodies[0].v, 0.46);
        let right = avoid(&bodies, 1, bodies[1].v, 0.46);
        assert!(left.0 < 2. && left.1 > 0. && right.1 < 0.);
    }
    #[test]
    fn bumper_contact_conserves_momentum() {
        let mut a = Body {
            p: V(1., 1.),
            v: V(3., 1.),
            ..Body::default()
        };
        let mut b = Body {
            p: V(1.8, 1.),
            v: V(-1., 0.),
            ..Body::default()
        };
        assert!(contact(&mut a, &mut b, 1.));
        assert!(((b.p - a.p).len() - 1.).abs() < 1e-8);
        assert_eq!((a.v.0, b.v.0, a.v.1), (1., 1., 1.));
    }
    #[test]
    fn square_corners_contact_outside_inscribed_circle() {
        let mut a = Body::default();
        let mut b = Body {
            p: V(0.8, 0.9),
            v: V::default(),
            ..Body::default()
        };
        assert!(contact(&mut a, &mut b, 1.));
        assert_eq!(b.p.0, 0.8);
        assert!((b.p.1 - a.p.1 - 1.).abs() < 1e-9);
        let mut field = Field::new("10", "10", ".5");
        field.rocks.push((V(2., 2.), 1.));
        b.p = V(3.1, 3.1);
        b.constrain(&field);
        assert!((square_gap(b.p - V(2., 2.), 0.5).len() - 1.).abs() < 1e-9);
    }
    #[test]
    fn twenty_ticks_required_at_target() {
        let mut g = parse(
            "match 1 1 3 1
action x 1 0 3 - 0 0
action end 0 1 3 - 0 0
robot A x:1:1 - end:1:1
field 10 5 .4
start - 1 1 1 2 1 3
target x,end 1 1 1 2 1 3
drive A 1 0 3 4",
        );
        assert_eq!(HZ, 20);
        for s in simulate(&g, [0; 6], 42, None) {
            assert_eq!(s.hits, [3, 3])
        }
        g.field.as_mut().unwrap().targets.insert(0, [V(3., 2.); 3]);
        for s in simulate(&g, [0; 6], 42, None) {
            assert_eq!(s.points, 0)
        }
    }
    #[test]
    fn replay_and_driver_effects() {
        let mut g = parse(include_str!("../games/2025.game"));
        let run = |g: &Game| simulate(g, [0; 6], 123, None).map(|s| (s.hits, s.points, s.auto));
        let base = run(&g);
        assert_eq!(base, run(&g));
        g.field.as_mut().unwrap().drivers.get_mut(&0).unwrap().skill = 0.;
        let novice = run(&g);
        assert_ne!(base, novice);
        assert_eq!(base[0].2, novice[0].2);
        let d = g.field.as_mut().unwrap().drivers.get_mut(&0).unwrap();
        d.skill = 0.8;
        d.risk = 1.;
        assert_ne!(base, run(&g));
    }

    #[test]
    fn pickup_reserves_last_piece_and_quality_roll_follows_dwell() {
        let mut g = parse(
            "match 2 1 3 1
pool ball 1
action goal 5 5 3 ball 0 0
action end 0 0 3 - 0 0
robot A goal:1 - end:1:1
quality A 1
field 10 5 .4
start - 1 1 1 2 1 3
source ball 1 1 1 1 2 1 3
target goal,end 1 1 1 2 1 3
drive A 0 1 3 4",
        );
        let run = |g: &Game| simulate(g, [0; 6], 123, None).map(|s| (s.points, s.left[1]));
        assert_eq!(run(&g), [(5, 0); 2]);
        g.robots[0].quality = 0.;
        assert_eq!(run(&g), [(0, 1); 2]);
        g.robots[0].quality = 1.;
        g.clock[0] = 1;
        assert_eq!(run(&g), [(0, 0); 2]); // held, no time to score
        g.clock[0] = 2;
        g.field.as_mut().unwrap().sources.insert(1, [V(4., 2.); 3]);
        assert_eq!(run(&g), [(0, 1); 2]); // no time to acquire
    }
}
