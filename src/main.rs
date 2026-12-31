mod builds;
mod evolution;
mod parallel;
mod physics;
mod study;
use std::{collections::HashMap, env, fs};
type Lineup = [usize; 3];
struct Action {
    recycle: bool,
    windows: Vec<(u32, u32)>,
    displacement: u32,
    alignment: u32,
    pts: [u32; 2],
    cap: u32,
    pool: usize,
    gift: u32,
    chance: f64,
}
#[derive(Clone, Copy)]
struct Step {
    id: usize,
    time: u32,
    p: f64,
}
#[derive(Clone, Copy)]
struct Overlap {
    radius: f64,
    speed: f64,
    loss: f64,
}
#[derive(Clone)]
struct Robot {
    climb_mode: Option<u32>,
    overlap: Option<Overlap>,
    hopper: u32,
    intake: f64,
    shooter: f64,
    kg: f64,
    failure: f64,
    delay: f64,
    mix: Vec<f64>,
    quality: f64,
    name: String,
    auto: Vec<Step>,
    tele: Vec<Step>,
    finish: Step,
}
struct Game {
    counts: [Option<(u32, Vec<usize>)>; 3],
    strategy: Option<[[u32; 5]; 2]>,
    rebuilt: Option<Rebuilt>,
    utility: bool,
    population: bool,
    catalog: builds::Catalog,
    field: Option<physics::Field>,
    names: Vec<String>,
    clock: [u32; 4],
    pools: Vec<u32>,
    actions: Vec<Action>,
    robots: Vec<Robot>,
    auto: Option<(usize, Vec<usize>)>,
    coverage: Option<(u32, usize, u32, Vec<usize>)>,
    finish: Option<u32>,
}
#[derive(Clone, Copy, Debug)]
struct Rebuilt {
    fuel: usize,
    tower: usize,
    thresholds: [u32; 3],
}
fn number(s: &str) -> u32 {
    s.parse().expect("expected nonnegative integer")
}
fn prob(s: &str) -> f64 {
    let p = s.parse().expect("expected probability");
    assert!((0.0..=1.0).contains(&p), "invalid probability {s}");
    p
}
fn parse(src: &str) -> Game {
    let mut g = Game {
        counts: Default::default(),
        strategy: None,
        rebuilt: None,
        utility: false,
        population: false,
        catalog: Default::default(),
        clock: [0; 4],
        field: None,
        names: vec![],
        pools: vec![u32::MAX],
        actions: vec![],
        robots: vec![],
        auto: None,
        coverage: None,
        finish: None,
    };
    let mut pools = HashMap::from([("-", 0)]);
    let mut ids = HashMap::new();
    for (i, line) in src.lines().enumerate() {
        let fields = line
            .split('#')
            .next()
            .unwrap()
            .split_whitespace()
            .collect::<Vec<_>>();
        let list = |s: &str| s.split(',').map(|k| ids[k]).collect::<Vec<_>>();
        let steps = |s: &str| {
            s.split(',')
                .filter(|x| *x != "-")
                .map(|x| {
                    let parts = x.split(':').collect::<Vec<_>>();
                    assert!(matches!(parts.len(), 2 | 3), "bad step {x}");
                    let time = number(parts[1]);
                    assert!(time > 0);
                    Step {
                        id: ids[parts[0]],
                        time,
                        p: parts.get(2).map_or(1., |p| prob(p)),
                    }
                })
                .collect::<Vec<_>>()
        };
        match fields.as_slice() {
            [] => (),
            ["policy", "utility"] => g.utility = true,
            ["policy", "fixed"] => g.utility = false,
            ["match", a, t, w, d] => g.clock = [a, t, w, d].map(|x| number(x)),
            ["pool", k, n] => {
                assert!(pools.insert(*k, g.pools.len()).is_none());
                g.pools.push(number(n))
            }
            ["action", k, a, t, c, r, v, p] => {
                assert!(ids.insert(*k, g.actions.len()).is_none());
                g.names.push(k.to_string());
                g.actions.push(Action {
                    recycle: false,
                    windows: vec![],
                    displacement: 0,
                    alignment: 0,
                    pts: [number(a), number(t)],
                    cap: number(c),
                    pool: pools[*r],
                    gift: number(v),
                    chance: prob(p),
                })
            }
            ["recycle", key] => g.actions[ids[*key]].recycle = true,
            ["window", key, begin, end] => {
                let (a, b) = (number(begin), number(end));
                assert!(a < b && b <= g.clock[1]);
                g.actions[ids[*key]].windows.push((a, b));
            }
            ["bonus_count", slot, minimum, keys] => {
                let i = number(slot);
                let actions = list(keys);
                assert!(
                    (1..=3).contains(&i)
                        && number(minimum) > 0
                        && actions
                            .iter()
                            .enumerate()
                            .all(|(i, k)| !actions[..i].contains(k))
                );
                assert!(g.counts[(i - 1) as usize]
                    .replace((number(minimum), actions))
                    .is_none());
            }
            ["auto_bonus", k, l] => g.auto = Some((ids[*k], list(l))),
            ["coverage_bonus", n, k, m, l] => {
                g.coverage = Some((number(n), ids[*k], number(m), list(l)))
            }
            ["finish_bonus", n] => g.finish = Some(number(n)),
            ["base", name, a, t, f] => {
                let index = g
                    .robots
                    .iter()
                    .position(|b| b.name == *name)
                    .expect("unknown chassis");
                let mut base = g.robots[index].clone();
                base.mix.clear();
                base.auto = steps(a);
                base.tele = steps(t);
                base.finish = steps(f)[0];
                g.catalog.base = Some((index, base));
            }
            ["burden", name, kg, loss, risk, mech, code] => {
                assert!(prob(mech) + prob(code) <= 1.);
                g.catalog
                    .burden(name, kg.parse().unwrap(), prob(loss), prob(risk))
            }
            ["capability", name, hours, cost, requires, group, tele, auto, end] => {
                assert!(number(hours) > 0);
                number(cost);
                g.catalog.add(
                    name,
                    requires,
                    group,
                    steps(tele),
                    if *auto == "repeat" {
                        None
                    } else {
                        Some(steps(auto))
                    },
                    steps(end),
                );
            }
            ["robot", name, a, t, f] => {
                let end = steps(f);
                assert!(end.len() == 1 && end[0].time <= g.clock[1]);
                assert!(!g.robots.iter().any(|r| r.name == *name));
                g.robots.push(Robot {
                    climb_mode: None,
                    overlap: None,
                    hopper: 8,
                    intake: 2.,
                    shooter: 2.,
                    quality: 1.,
                    kg: 0.,
                    failure: 0.,
                    delay: 0.,
                    mix: vec![],
                    name: name.to_string(),
                    auto: steps(a),
                    tele: steps(t),
                    finish: end[0],
                })
            }
            ["rebuilt", a, b, c] => {
                g.rebuilt = Some(Rebuilt {
                    fuel: ids["fuel"],
                    tower: ids["autoTower"],
                    thresholds: [number(a), number(b), number(c)],
                })
            }
            ["climber", name, space, seconds] => {
                let action = &mut g.actions[ids[*name]];
                action.displacement = number(space);
                action.alignment = number(seconds);
                assert!(action.displacement <= 504 && action.alignment <= 140);
            }
            ["strategy", fill, lead, pass, contest, climb] => {
                let p = [fill, lead, pass, contest, climb].map(|x| number(x));
                assert!(
                    (1..=100).contains(&p[0]) && p[1] <= 25 && p[2] <= 1 && p[3] <= 1 && p[4] <= 2
                );
                g.strategy = Some([p; 2])
            }
            ["overlap", kind, name, radius, speed, loss] => {
                assert!(g.strategy.is_some(), "declare strategy before overlap");
                let spec = Overlap {
                    radius: radius.parse().unwrap(),
                    speed: speed.parse().unwrap(),
                    loss: prob(loss),
                };
                assert!(spec.radius.is_finite() && spec.radius >= 0.4);
                assert!(spec.speed.is_finite() && spec.speed > 0.);
                match *kind {
                    "robot" => {
                        let bot = g
                            .robots
                            .iter_mut()
                            .find(|b| b.name == *name)
                            .expect("unknown robot");
                        assert!(bot.overlap.replace(spec).is_none(), "duplicate overlap");
                    }
                    "capability" => g.catalog.overlap(name, spec),
                    _ => panic!("overlap requires robot or capability"),
                }
            }
            ["flow", name, capacity, intake, shoot] => {
                let b = g.robots.iter_mut().find(|b| b.name == *name).unwrap();
                b.hopper = number(capacity);
                b.intake = intake.parse().unwrap();
                b.shooter = shoot.parse().unwrap();
                assert!(
                    (8..=504).contains(&b.hopper)
                        && b.intake > 0.
                        && b.intake <= 20.
                        && b.shooter > 0.
                        && b.shooter <= 20.
                );
            }
            ["resource", key, limit] => g.catalog.resource(key, limit.parse().unwrap()),
            ["uses", name, key, value] => g.catalog.uses(name, key, value.parse().unwrap()),
            ["upgrade", name, h, i, s] => g.catalog.upgrade(name, number(h), number(i), number(s)),
            ["population"] => g.population = true,
            ["rates", name, delay, weights] => {
                let bot = g.robots.iter_mut().find(|b| b.name == *name).unwrap();
                bot.delay = delay.parse().unwrap();
                assert!(bot.delay.is_finite() && bot.delay >= 0.);
                bot.mix = weights.split(',').map(prob).collect();
                assert_eq!(bot.mix.len(), bot.tele.len());
            }
            ["field", w, h, r] => g.field = Some(physics::Field::new(w, h, r)),
            ["quality", name, q] => {
                g.robots
                    .iter_mut()
                    .find(|b| b.name == *name)
                    .expect("declare robot first")
                    .quality = prob(q)
            }
            ["face" | "start" | "target" | "source" | "drive" | "obstacle", ..] => g
                .field
                .as_mut()
                .expect("declare field first")
                .add(&fields, &ids, &pools, &g.robots),
            _ => panic!("bad directive on line {}: {line}", i + 1),
        }
    }
    assert!(!g.robots.is_empty() && g.clock[1] > 0);
    if g.actions.iter().any(|a| a.recycle || !a.windows.is_empty()) {
        assert!(
            g.field.is_some() && g.rebuilt.is_none(),
            "generic windows and recycling require a generic physics season"
        );
    }
    for (i, other) in [g.auto.is_some(), g.coverage.is_some(), g.finish.is_some()]
        .into_iter()
        .enumerate()
    {
        assert!(
            g.counts[i].is_none() || (!other && g.rebuilt.is_none()),
            "conflicting RP slot"
        );
    }
    if g.strategy.is_some() {
        assert!(g.rebuilt.is_some() && g.field.is_some() && g.clock[..2] == [20, 140]);
    }
    if let Some(f) = &g.field {
        f.validate(&g)
    }
    g
}
// SplitMix64
struct Random(u64);
impl Random {
    fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9e3779b97f4a7c15);
        let mut x = self.0;
        x = (x ^ (x >> 30)).wrapping_mul(0xbf58476d1ce4e5b9);
        x = (x ^ (x >> 27)).wrapping_mul(0x94d049bb133111eb);
        x ^ (x >> 31)
    }
    fn unit(&mut self) -> f64 {
        (self.next() >> 11) as f64 / 9007199254740992.
    }
}
struct Score {
    flow: [u32; 4],
    points: u32,
    end: u32,
    gift: u32,
    hits: Vec<u32>,
    left: Vec<u32>,
    auto: bool,
}
impl Score {
    fn open(&self, g: &Game, id: usize) -> bool {
        let a = &g.actions[id];
        self.hits[id] < a.cap && self.left[a.pool] > 0
    }
    fn attempt(&mut self, g: &Game, s: Step, phase: usize, r: &mut Random) -> u32 {
        if !self.open(g, s.id) || r.unit() >= s.p {
            return 0;
        }
        self.left[g.actions[s.id].pool] -= 1;
        self.credit(g, s.id, phase, r)
    }
    fn credit(&mut self, g: &Game, id: usize, phase: usize, r: &mut Random) -> u32 {
        let a = &g.actions[id];
        self.hits[id] += 1;
        self.points += a.pts[phase];
        if a.gift > 0 && r.unit() < a.chance {
            self.gift += a.gift
        }
        a.pts[phase]
    }
    fn bonuses(&self, g: &Game, opp: &Self) -> [bool; 3] {
        if let Some(r) = g.rebuilt {
            let [a, b, c] = r.thresholds;
            let fuel = self.hits[r.fuel];
            return [
                fuel >= a,
                fuel >= b,
                self.end + self.hits[r.tower] * g.actions[r.tower].pts[0] >= c,
            ];
        }
        let mut result = [
            self.auto,
            g.coverage.as_ref().is_some_and(|(n, k, m, l)| {
                let coop = self.hits[*k] >= *m && opp.hits[*k] >= *m;
                l.iter().filter(|&&id| self.hits[id] >= *n).count() + usize::from(coop) >= l.len()
            }),
            g.finish.is_some_and(|n| self.end >= n),
        ];
        for (i, rule) in g.counts.iter().enumerate() {
            if let Some((n, keys)) = rule {
                result[i] = keys.iter().map(|&id| self.hits[id]).sum::<u32>() >= *n;
            }
        }
        result
    }
}
fn empty_score(g: &Game) -> Score {
    Score {
        flow: [0; 4],
        points: 0,
        end: 0,
        gift: 0,
        hits: vec![0; g.actions.len()],
        left: g.pools.clone(),
        auto: false,
    }
}
fn play(g: &Game, team: Lineup, r: &mut Random) -> Score {
    let mut s = empty_score(g);

    let bots = team.map(|i| &g.robots[i]);
    for phase in 0..2 {
        let mut index = [0; 3];
        let mut events = [None; 3];
        let mut now = 0;
        loop {
            for (i, b) in bots.iter().enumerate() {
                if events[i].is_some() {
                    continue;
                }
                if phase == 0 {
                    if let Some(&step) = b.auto.get(index[i]) {
                        index[i] += 1;
                        if now + step.time <= g.clock[0] {
                            events[i] = Some((now + step.time, step))
                        } else {
                            index[i] = b.auto.len()
                        }
                    }
                } else {
                    let limit = g.clock[1] - b.finish.time;
                    for &step in &b.tele {
                        if !s.open(g, step.id) {
                            continue;
                        }
                        let duration = (step.time as f64 * (0.85 + 0.30 * r.unit())).round() as u32;
                        if now + duration <= limit {
                            events[i] = Some((now + duration, step));
                            break;
                        }
                    }
                    // No more cycles fit. Avoid resampling on teammates' events.
                    if events[i].is_none() {
                        events[i] = Some((u32::MAX, b.finish))
                    }
                }
            }
            let Some((time, i)) = events
                .iter()
                .enumerate()
                .filter_map(|(i, e)| e.map(|(t, _)| (t, i)))
                .min()
            else {
                break;
            };
            if time == u32::MAX {
                break;
            }
            now = time;
            let mut step = events[i].take().unwrap().1;
            if g.actions[step.id].pool != 0 {
                step.p *= bots[i].quality;
            }
            s.attempt(g, step, phase, r);
        }
        if phase == 0 {
            s.auto = g
                .auto
                .as_ref()
                .is_some_and(|(k, l)| s.hits[*k] == 3 && l.iter().any(|&id| s.hits[id] > 0))
        }
    }
    for b in bots {
        let pts = s.attempt(g, b.finish, 1, r);
        s.end += pts
    }
    s
}
#[derive(Default, Clone)]
struct Stats {
    sum: [f64; 8],
}
impl Stats {
    fn record(&mut self, g: &Game, a: &Score, b: &Score) {
        let x = a.points + b.gift;
        let y = b.points + a.gift;
        let bonus = a.bonuses(g, b).map(u32::from);
        let rp = if x > y {
            g.clock[2]
        } else if x == y {
            g.clock[3]
        } else {
            0
        };
        for (v, k) in self.sum.iter_mut().zip([
            x,
            y,
            100 * u32::from(x > y),
            100 * u32::from(x == y),
            rp + bonus.iter().sum::<u32>(),
            bonus[0] * 100,
            bonus[1] * 100,
            bonus[2] * 100,
        ]) {
            *v += k as f64
        }
    }
    fn row(&self, label: &str, n: f64) -> String {
        let mut line = label.to_string();
        for v in self.sum {
            line.push_str(&format!(",{:.3}", v / n))
        }
        line
    }
}
fn main() {
    let mut args = env::args().skip(1);
    let path = args.next().unwrap_or("games/2025.game".into());
    let trials: usize = args.next().map_or(1000, |s| s.parse().unwrap());
    assert!(trials > 0);
    let seed = args.next().map_or(42, |s| s.parse().unwrap());
    let source = fs::read_to_string(&path).unwrap();
    let mut g = parse(&source);
    if let Some(order) = args.next() {
        if order == "--kickoff" {
            builds::kickoff(&mut g, trials, seed);
            return;
        }
        if order == "--climb-study" {
            study::climbs(&mut g, trials, seed, &args.collect::<Vec<_>>());
            return;
        }
        if order == "--evolve" {
            evolution::search(
                &source,
                trials,
                seed,
                args.next().map_or(6, |s| s.parse().unwrap()),
            );
            return;
        }
        if order == "--events" {
            study::events(&source, trials, seed, &args.collect::<Vec<_>>());
            return;
        }
        if order == "--sensitivity" {
            study::sensitivity(
                &mut g,
                trials,
                seed,
                &args.next().expect("build"),
                &args.next().expect("comparison build"),
            );
            return;
        }
        if order == "--sample" {
            let mut rng = Random(seed);
            println!(
                "score,barge,auto_bonus,coral_bonus,barge_bonus,{}",
                g.names.join(",")
            );
            // Bound memory for large calibration samples while retaining seed order.
            let workers = parallel::workers();
            for start in (0..trials).step_by(4096) {
                let jobs = (0..(trials - start).min(4096))
                    .map(|_| {
                        let slots = [(); 6].map(|_| rng.next() as usize % g.robots.len());
                        (slots, rng.next())
                    })
                    .collect::<Vec<_>>();
                let results = parallel::ordered(jobs.len(), workers, |i| {
                    let (slots, key) = jobs[i];
                    physics::simulate(&g, slots, key, None)
                });
                for scores in results {
                    for side in 0..2 {
                        let s = &scores[side];
                        let opp = &scores[1 - side];
                        let [a, c, b] = s.bonuses(&g, opp).map(u32::from);
                        println!(
                            "{},{},{a},{c},{b},{}",
                            s.points + opp.gift,
                            s.end,
                            s.hits
                                .iter()
                                .map(u32::to_string)
                                .collect::<Vec<_>>()
                                .join(",")
                        );
                    }
                }
            }
            return;
        }
        let teams: [usize; 6] = order
            .split(',')
            .map(|name| {
                g.robots
                    .iter()
                    .position(|b| b.name == name)
                    .expect("unknown robot")
            })
            .collect::<Vec<_>>()
            .try_into()
            .expect("provide six names");
        physics::simulate(&g, teams, seed, Some(&mut std::io::stdout().lock()));
        return;
    }
    let n = g.robots.len();
    let mut rng = Random(seed);
    let schedule = (0..trials)
        .map(|_| {
            let team = [(); 3].map(|_| rng.next() as usize % n);
            (team, rng.next(), rng.next())
        })
        .collect::<Vec<_>>();
    let workers = parallel::workers();
    let mut teams = vec![];
    if g.population {
        teams.push(None);
    } else {
        for i in 0..n {
            for j in i..n {
                for k in j..n {
                    teams.push(Some([i, j, k]));
                }
            }
        }
    }
    // Split long schedules as well as lineups, including population mode
    // where the whole reference run is a single row.
    let parts = trials.min((workers * 4).div_ceil(teams.len()));
    let chunks = parallel::ordered(teams.len() * parts, workers, |index| {
        let team = teams[index / parts];
        let part = index % parts;
        let mut stats = Stats::default();
        let mut best = None;
        for &(opp, key, shuffle) in &schedule[part * trials / parts..(part + 1) * trials / parts] {
            let mut r = Random(shuffle);
            let order = if let Some(mut order) = team {
                order.swap(2, r.next() as usize % 3);
                order.swap(1, r.next() as usize % 2);
                order
            } else {
                [(); 3].map(|_| r.next() as usize % n)
            };
            let slots = [order[0], order[1], order[2], opp[0], opp[1], opp[2]];
            let [a, b] = if g.field.is_some() {
                physics::simulate(&g, slots, key, None)
            } else {
                [play(&g, order, &mut r), play(&g, opp, &mut Random(key))]
            };
            stats.record(&g, &a, &b);
            let x = a.points + b.gift;
            let y = b.points + a.gift;
            let rank = (
                x == y,
                x.abs_diff(y),
                std::cmp::Reverse(x as u64 + y as u64),
            );
            if best.as_ref().is_none_or(|&(prev, _)| rank < prev) {
                best = Some((rank, (slots, key, shuffle, x, y)));
            }
        }
        (stats, best.unwrap())
    });
    // min_by_key keeps the first tied replay in canonical lineup/trial order.
    let (_, best) = chunks
        .iter()
        .min_by_key(|(_, candidate)| candidate.0)
        .unwrap()
        .1;
    let mut rows = vec![];
    let mut individual = vec![Stats::default(); if g.population { 0 } else { n }];
    for (team, group) in teams.into_iter().zip(chunks.chunks(parts)) {
        let mut stats = Stats::default();
        for (partial, _) in group {
            for (sum, x) in stats.sum.iter_mut().zip(partial.sum) {
                *sum += x
            }
        }
        let Some(team) = team else {
            rows.push(("Population".to_owned(), stats));
            continue;
        };
        // Weight each fixed robot by ordered draws of its two partners.
        for slot in 0..3 {
            let a = team[(slot + 1) % 3];
            let b = team[(slot + 2) % 3];
            if slot > 0 && team[slot] == team[slot - 1] {
                continue;
            }
            for (v, x) in individual[team[slot]].sum.iter_mut().zip(stats.sum) {
                *v += x * if a == b { 1. } else { 2. }
            }
        }
        rows.push((team.map(|x| g.robots[x].name.as_str()).join("+"), stats));
    }
    eprintln!(
        "{} reference matches, {} lineups, {workers} workers, seed {seed}, {path}",
        rows.len() * trials,
        rows.len()
    );
    let mut csv = String::from(
        "type,name,score,against,win_pct,tie_pct,mean_rp,auto_pct,coverage_pct,finish_pct\n",
    );
    if g.utility {
        csv.pop();
        csv.push_str(",fixed_rp,paired_rp_se,varied_matches,fixed_varied_matches,finish_hits,fixed_finish_hits,finish_start_remaining_s,fixed_finish_start_remaining_s,attempt_mix\n");
    }
    for (kind, mut data, count) in [
        (
            "robot",
            g.robots
                .iter()
                .map(|b| b.name.clone())
                .zip(individual)
                .collect(),
            trials * n * n,
        ),
        ("lineup", rows, trials),
    ] {
        data.sort_by(|a, b| b.1.sum[2].total_cmp(&a.1.sum[2]));
        for (name, s) in data {
            csv.push_str(&format!(
                "{kind},{}{}\n",
                s.row(&name, count as f64),
                if g.utility { ",,,,,,,,," } else { "" }
            ))
        }
    }
    builds::compare(&mut g, trials, seed, &mut csv);
    let (slots, key, shuffle, x, y) = best;
    let stamp = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let dir = std::path::PathBuf::from(format!("replays/{stamp}"));
    fs::create_dir_all(&dir).unwrap();
    fs::write(dir.join("season.game"), source).unwrap();
    fs::write(dir.join("results.csv"), &csv).unwrap();
    if g.field.is_some() {
        let mut out = std::io::BufWriter::new(fs::File::create(dir.join("trace.csv")).unwrap());
        let [a, b] = physics::simulate(&g, slots, key, Some(&mut out));
        std::io::Write::flush(&mut out).unwrap();
        assert_eq!((x, y), (a.points + b.gift, b.points + a.gift));
    }
    let order = slots.map(|i| g.robots[i].name.as_str()).join(",");
    fs::write(
        dir.join("match.txt"),
        format!("{seed} {trials} {key} {shuffle} {x} {y} {order}"),
    )
    .unwrap();
    eprintln!("Saved {}", dir.display());
    print!("{csv}");
}

#[cfg(test)]
mod tests {
    use super::*;
    fn season() -> Game {
        parse(include_str!("../games/2025.game"))
    }
    #[test]
    fn calibrated_population_replays_and_uses_a_fixed_build_policy() {
        let mut g = parse(include_str!("../games/2025-calibrated.game"));
        assert!(g.population);
        assert!(g
            .robots
            .iter()
            .all(|r| (r.mix.iter().sum::<f64>() - 1.).abs() < 0.00001));
        let (id, base) = g.catalog.base.as_ref().unwrap();
        assert!(base.mix.is_empty());
        assert_eq!(base.delay, g.robots[*id].delay);
        let mut csv = String::new();
        builds::compare(&mut g, 1, 42, &mut csv);
        assert_eq!(csv.lines().count(), 72);
        let mut replay = String::new();
        builds::compare(&mut g, 1, 42, &mut replay);
        assert_eq!(csv, replay);
    }
    #[test]
    fn manual_points() {
        let g = season();
        assert_eq!(
            g.actions.iter().map(|a| a.pts).collect::<Vec<_>>(),
            [
                [3, 0],
                [3, 2],
                [4, 3],
                [6, 4],
                [7, 5],
                [6, 6],
                [4, 4],
                [0, 2],
                [0, 6],
                [0, 12]
            ]
        );
    }
    #[test]
    fn deadlines_capacity_and_transfer() {
        let g = parse(
            "match 5 10 3 1
pool p 4
action leave 3 0 3 - 0 0
action goal 7 5 5 p 0 0
action pass 0 6 2 - 4 1
action end 0 6 3 - 0 0
auto_bonus leave goal
finish_bonus 18
robot A leave:1:1,goal:4:1,goal:1:1 goal:1:1,pass:1:1 end:5:1",
        );
        let s = play(&g, [0; 3], &mut Random(0));
        assert_eq!(s.hits, [3, 4, 2, 3]);
        assert_eq!(s.points, 65);
        assert_eq!(s.gift, 8);
        assert_eq!(s.bonuses(&g, &s), [true, false, true]);
        let mut stats = Stats::default();
        stats.record(&g, &s, &s);
        assert_eq!(stats.sum, [73., 73., 0., 100., 3., 100., 0., 100.]);
    }
    #[test]
    fn coop_and_barge_boundaries() {
        let g = season();
        let mut a = play(&g, [0; 3], &mut Random(4));
        let mut b = play(&g, [1; 3], &mut Random(9));
        a.hits[1..=5].copy_from_slice(&[7, 7, 7, 6, 2]);
        a.end = 15;
        b.hits[5] = 1;
        assert_eq!(a.bonuses(&g, &b)[1..], [false, false]);
        b.hits[5] = 2;
        a.end = 16;
        assert_eq!(a.bonuses(&g, &b)[1..], [true, true]);
        a.hits[5] = 1;
        assert!(!a.bonuses(&g, &b)[1]);
        a.hits[4] = 7;
        assert!(a.bonuses(&g, &b)[1]);
    }
    #[test]
    fn zero_accuracy() {
        let g = parse("match 1 2 3 1\naction x 1 1 5 - 0 0\nrobot A x:1:0 x:1:0 x:1:0");
        assert_eq!(play(&g, [0; 3], &mut Random(1)).points, 0);
    }
}
