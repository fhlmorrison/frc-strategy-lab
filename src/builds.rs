use super::*;

#[derive(Default)]
pub(super) struct Catalog {
    pub base: Option<(usize, Robot)>,
    options: Vec<Capability>,
    limits: HashMap<String, f64>,
}
struct Capability {
    usage: HashMap<String, f64>,
    overlap: Option<Overlap>,
    upgrade: [u32; 3],
    kg: f64,
    loss: f64,
    failure: f64,
    name: String,
    requires: usize,
    group: String,
    tele: Vec<Step>,
    preload: Option<Vec<Step>>,
    finish: Vec<Step>,
}
impl Catalog {
    pub fn add(
        &mut self,
        name: &str,
        requires: &str,
        group: &str,
        tele: Vec<Step>,
        preload: Option<Vec<Step>>,
        finish: Vec<Step>,
    ) {
        assert!(self.options.len() < 12 && !self.options.iter().any(|c| c.name == name));
        let requires = if requires == "-" {
            0
        } else {
            1 << self
                .options
                .iter()
                .position(|c| c.name == requires)
                .expect("list prerequisite first")
        };
        self.options.push(Capability {
            usage: HashMap::new(),
            overlap: None,
            upgrade: [0; 3],
            kg: 0.,
            loss: 0.,
            failure: 0.,
            name: name.into(),
            requires,
            group: group.into(),
            tele,
            preload,
            finish,
        });
    }
    pub fn resource(&mut self, key: &str, limit: f64) {
        assert!(
            limit.is_finite() && limit >= 0. && self.limits.insert(key.into(), limit).is_none()
        );
    }
    pub fn uses(&mut self, name: &str, key: &str, value: f64) {
        assert!(self.limits.contains_key(key) && value.is_finite() && value >= 0.);
        let c = self
            .options
            .iter_mut()
            .find(|c| c.name == name)
            .expect("unknown capability");
        assert!(c.usage.insert(key.into(), value).is_none());
    }
    pub fn overlap(&mut self, name: &str, spec: Overlap) {
        let c = self
            .options
            .iter_mut()
            .find(|c| c.name == name)
            .expect("unknown capability");
        assert!(c.overlap.replace(spec).is_none(), "duplicate overlap");
    }
    pub fn upgrade(&mut self, name: &str, h: u32, i: u32, s: u32) {
        assert!(h <= 504 && i <= 20 && s <= 20);
        self.options
            .iter_mut()
            .find(|c| c.name == name)
            .unwrap()
            .upgrade = [h, i, s];
    }
    pub fn burden(&mut self, name: &str, kg: f64, loss: f64, failure: f64) {
        assert!(kg.is_finite() && kg >= 0.);
        let c = self
            .options
            .iter_mut()
            .find(|x| x.name == name)
            .expect("declare capability before burden");
        c.kg = kg;
        c.loss = loss;
        c.failure = failure;
    }
    pub fn named(&self, name: &str) -> Robot {
        (0..1 << self.options.len())
            .filter_map(|m| self.build(m))
            .find(|b| b.name == name)
            .expect("unknown or invalid build")
    }
    fn build(&self, mask: usize) -> Option<Robot> {
        let mut bot = self.base.as_ref()?.1.clone();
        let mut groups = vec![];
        let mut remaining = self.limits.clone();
        let mut names = vec![];
        let mut repeat = false;
        for (i, c) in self.options.iter().enumerate() {
            if mask & (1 << i) == 0 {
                continue;
            }
            if mask & c.requires != c.requires || (c.group != "-" && groups.contains(&c.group)) {
                return None;
            }
            for (key, amount) in &c.usage {
                let left = remaining.get_mut(key).unwrap();
                *left -= amount;
                if *left < -1e-8 {
                    return None;
                }
            }
            groups.push(c.group.clone());
            names.push(c.name.as_str());
            bot.overlap = c.overlap.or(bot.overlap);
            bot.hopper += c.upgrade[0];
            bot.intake += c.upgrade[1] as f64;
            bot.shooter += c.upgrade[2] as f64;
            bot.kg += c.kg;
            bot.quality = (bot.quality - c.loss).max(0.);
            bot.failure = 1. - (1. - bot.failure) * (1. - c.failure);
            bot.tele.splice(0..0, c.tele.iter().copied());
            match &c.preload {
                None => repeat = true,
                Some(steps) => {
                    if let Some(step) = steps.first() {
                        *bot.auto.last_mut().expect("base needs preload") = *step
                    }
                }
            }
            if let Some(step) = c.finish.first() {
                bot.finish = *step
            }
        }
        if repeat {
            bot.auto.push(*bot.auto.last().expect("base needs preload"))
        }
        bot.name = if mask == 0 {
            "Base".into()
        } else {
            names.join("+")
        };
        Some(bot)
    }
}

// Replace only the focal robot. All builds face identical match contexts.
pub(super) fn compare(g: &mut Game, trials: usize, seed: u64, csv: &mut String) {
    let Some((driver, _)) = g.catalog.base else {
        return;
    };
    let n = g.robots.len();
    let mut rng = Random(seed ^ 0x4255494c44);
    let schedule = (0..trials)
        .map(|_| {
            let mut slots = [(); 6].map(|_| rng.next() as usize % n);
            slots[rng.next() as usize % 3] = n;
            (slots, rng.next())
        })
        .collect::<Vec<_>>();
    // Install candidates once so every worker can borrow the same immutable
    // field. Only the focal slot ever indexes the appended profiles.
    for mask in 0..1 << g.catalog.options.len() {
        if let Some(bot) = g.catalog.build(mask) {
            g.field
                .as_mut()
                .expect("build study requires physics")
                .copy_driver(driver, g.robots.len());
            g.robots.push(bot);
        }
    }
    let rows = parallel::ordered(g.robots.len() - n, parallel::workers(), |offset| {
        let mut stats = Stats::default();
        let mut baseline = Stats::default();
        let mut played = physics::Observations::new(g.actions.len());
        let mut fixed = physics::Observations::new(g.actions.len());
        let mut sum_sq = 0.;
        for &(mut slots, key) in &schedule {
            let slot = slots.iter().position(|&id| id == n).unwrap();
            slots[slot] += offset;
            let before = stats.sum[4] - baseline.sum[4];
            let [a, b] = physics::observe(g, slots, key, slot, g.utility, &mut played);
            stats.record(g, &a, &b);
            if g.utility {
                let [a, b] = physics::observe(g, slots, key, slot, false, &mut fixed);
                baseline.record(g, &a, &b);
                sum_sq += (stats.sum[4] - baseline.sum[4] - before).powi(2);
            }
        }
        let count = trials as f64;
        let mut row = stats.row(&g.robots[n + offset].name, count);
        if g.utility {
            let diff = (stats.sum[4] - baseline.sum[4]) / count;
            let se = if trials > 1 {
                format!(
                    "{:.4}",
                    ((sum_sq / count - diff * diff).max(0.) / (count - 1.)).sqrt()
                )
            } else {
                String::new()
            };
            let mix = g
                .names
                .iter()
                .enumerate()
                .filter_map(|(id, name)| {
                    let [a, b] = played.attempts[id];
                    let [c, d] = fixed.attempts[id];
                    (a + b + c + d > 0).then(|| format!("{name}:{a}:{b}:{c}:{d}"))
                })
                .collect::<Vec<_>>()
                .join("|");
            let finish = |o: &physics::Observations| o.finish_seconds / o.commitments.max(1) as f64;
            row.push_str(&format!(
                ",{:.4},{se},{},{},{},{},{:.2},{:.2},{mix}",
                baseline.sum[4] / count,
                played.varied,
                fixed.varied,
                played.finishes,
                fixed.finishes,
                finish(&played),
                finish(&fixed)
            ));
        }
        row
    });
    g.robots.truncate(n);
    g.field.as_mut().unwrap().retain_drivers(n);
    for row in rows {
        csv.push_str(&format!("build,{row}\n"))
    }
}
/// Preserve individual RP outcomes for paired comparisons across assumptions.
pub(super) fn kickoff(g: &mut Game, trials: usize, seed: u64) {
    let n = g.robots.len();
    let driver = g.catalog.base.as_ref().expect("kickoff requires a base").0;
    let mut rng = Random(seed ^ 0x4255494c44);
    let schedule = (0..trials)
        .map(|_| {
            let team = [(); 6].map(|_| rng.next() as usize % n);
            (team, rng.next() as usize % 3, rng.next())
        })
        .collect::<Vec<_>>();
    for mask in 0..1 << g.catalog.options.len() {
        if let Some(bot) = g.catalog.build(mask) {
            g.field
                .as_mut()
                .unwrap()
                .copy_driver(driver, g.robots.len());
            g.robots.push(bot);
        }
    }
    let rows = parallel::ordered(g.robots.len() - n, parallel::workers(), |offset| {
        let mut row = g.robots[n + offset].name.clone();
        for &(mut team, i, key) in &schedule {
            team[i] = n + offset;
            let [a, b] = physics::simulate(g, team, key, None);
            let mut stats = Stats::default();
            stats.record(g, &a, &b);
            row.push(',');
            row.push_str(&stats.sum[4].to_string());
        }
        row
    });
    for row in rows {
        println!("{row}");
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn engineering_tradeoffs_compound() {
        let g = parse(include_str!("../games/2025.game"));
        let b = g.catalog.build(3).unwrap();
        assert_eq!(b.kg, 4.);
        assert!((b.quality - 0.945).abs() < 1e-9);
        assert!((b.failure - (1. - 0.995 * 0.993)).abs() < 1e-9);
    }
    #[test]
    fn valid_combinations() {
        let g = parse(include_str!("../games/2025.game"));
        let c = &g.catalog;
        assert_eq!((0..256).filter(|&m| c.build(m).is_some()).count(), 72);
        assert!(c.build(4).is_none() && c.build(24).is_none() && c.build(96).is_none());
        let bot = c.build(7 | 128 | 64).unwrap();
        assert_eq!(bot.auto.len(), 3);
        assert_eq!(g.names[bot.auto[2].id], "L4");
        assert_eq!(g.names[bot.finish.id], "deep");
        assert_eq!(bot.tele.len(), 4);
    }
}
