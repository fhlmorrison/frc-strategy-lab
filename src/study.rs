//! Additional studies run in a separate CLI process using the saved season.
use super::*;

fn install(g: &mut Game, bot: Robot) -> usize {
    let id = g.robots.len();
    let driver = g.catalog.base.as_ref().unwrap().0;
    g.field.as_mut().unwrap().copy_driver(driver, id);
    g.robots.push(bot);
    id
}
pub fn sensitivity(g: &mut Game, n: usize, seed: u64, name: &str, other: &str) {
    let population = g.robots.len();
    let candidate = g.catalog.named(name);
    let reference = install(g, g.catalog.named(other));
    let (skill, risk) = g.field.as_ref().unwrap().driver_traits(reference);
    let mut cases = vec![("alternative", 0., reference)];
    let mut add = |label, value, bot: Robot, s, r| {
        let id = install(g, bot);
        g.field.as_mut().unwrap().set_traits(id, s, r);
        cases.push((label, value, id));
    };
    add("nominal", candidate.quality, candidate.clone(), skill, risk);
    for k in 10..=20 {
        let q = k as f64 / 20.;
        add(
            "quality",
            q,
            Robot {
                quality: q,
                ..candidate.clone()
            },
            skill,
            risk,
        );
    }
    for delta in [-0.15, 0.15] {
        let s = (skill + delta).clamp(0., 1.);
        let r = (risk + delta).clamp(0., 1.);
        add("skill", s, candidate.clone(), s, risk);
        add("risk", r, candidate.clone(), skill, r);
    }
    for loss in [0., 0.05, 0.1] {
        add(
            "failure",
            loss,
            Robot {
                failure: loss,
                ..candidate.clone()
            },
            skill,
            risk,
        );
    }
    for t in [(candidate.delay - 5.).max(0.), candidate.delay + 5.] {
        add(
            "delay",
            t,
            Robot {
                delay: t,
                ..candidate.clone()
            },
            skill,
            risk,
        );
    }
    // Match the exact schedule used by the planner, including station.
    let mut rng = Random(seed ^ 0x4255494c44);
    let schedule = (0..n)
        .map(|_| {
            let team = [(); 6].map(|_| rng.next() as usize % population);
            (team, rng.next() as usize % 3, rng.next())
        })
        .collect::<Vec<_>>();
    let outcomes = parallel::ordered(cases.len(), parallel::workers(), |i| {
        schedule
            .iter()
            .map(|&(mut slots, k, key)| {
                slots[k] = cases[i].2;
                let [a, b] = physics::simulate(g, slots, key, None);
                let mut s = Stats::default();
                s.record(g, &a, &b);
                s.sum[4]
            })
            .collect::<Vec<_>>()
    });
    println!("parameter,value,mean_rp,delta_rp,paired_se");
    for ((label, x, _), v) in cases.iter().zip(&outcomes) {
        let diff: Vec<_> = v.iter().zip(&outcomes[0]).map(|(a, b)| a - b).collect();
        let mean = diff.iter().sum::<f64>() / n as f64;
        let se = if n > 1 {
            (diff.iter().map(|d| (d - mean).powi(2)).sum::<f64>() / (n as f64 * (n - 1) as f64))
                .sqrt()
                .to_string()
        } else {
            String::new()
        };
        println!(
            "{label},{x:.4},{:.4},{mean:.4},{se}",
            v.iter().sum::<f64>() / n as f64
        );
    }
}

const TEAMS: usize = 36;
const ROUNDS: usize = 10;

fn shuffle<T>(v: &mut [T], rng: &mut Random) {
    for i in (1..v.len()).rev() {
        v.swap(i, rng.next() as usize % (i + 1));
    }
}

// FIRST 2025 manual Table 10-2. Pairings are (red, blue), with zero-based seeds.
fn bracket(mut play: impl FnMut(usize, usize) -> (usize, usize)) -> (usize, usize) {
    let (w1, l1) = play(0, 7);
    let (w2, l2) = play(3, 4);
    let (w3, l3) = play(1, 6);
    let (w4, l4) = play(2, 5);
    let (w5, _) = play(l1, l2);
    let (w6, _) = play(l3, l4);
    let (w7, l7) = play(w1, w2);
    let (w8, l8) = play(w3, w4);
    let (w9, _) = play(l7, w6);
    let (w10, _) = play(l8, w5);
    let (w11, l11) = play(w7, w8);
    let (w12, _) = play(w10, w9);
    let (w13, _) = play(l11, w12);
    let first = play(w11, w13);
    let second = play(w11, w13);
    if first.0 == second.0 {
        first
    } else {
        play(w11, w13)
    }
}

fn event(qual: &Game, elim: &Game, key: u64) -> [usize; 5] {
    let mut rng = Random(key);
    let candidate = qual.robots.len() - 1;
    let mut profiles = [(); TEAMS].map(|_| rng.next() as usize % candidate);
    profiles[0] = candidate;
    let mut ids: [usize; TEAMS] = std::array::from_fn(|i| i);
    let mut ranking = [0usize; TEAMS];
    let mut margin = [0i64; TEAMS];
    for _ in 0..ROUNDS {
        shuffle(&mut ids, &mut rng);
        for group in ids.as_chunks::<6>().0 {
            let slots = std::array::from_fn(|i| profiles[group[i]]);
            let scores = physics::simulate(qual, slots, rng.next(), None);
            for side in 0..2 {
                let mut stats = Stats::default();
                stats.record(qual, &scores[side], &scores[1 - side]);
                for &team in &group[side * 3..side * 3 + 3] {
                    ranking[team] += stats.sum[4] as usize;
                    margin[team] += (stats.sum[0] - stats.sum[1]) as i64;
                }
            }
        }
    }
    ids.sort_by_key(|&id| std::cmp::Reverse((ranking[id], margin[id])));
    let rank = 1 + ids.iter().position(|&id| id == 0).unwrap();
    // Captains stay with their seeds. Draft by qualification margin, snake order.
    let mut alliances = [[0usize; 3]; 8];
    for i in 0..8 {
        alliances[i][0] = ids[i]
    }
    ids[8..].sort_by_key(|&id| std::cmp::Reverse(margin[id]));
    for i in 0..8 {
        alliances[i][1] = ids[8 + i];
        alliances[7 - i][2] = ids[16 + i];
    }
    let selected = alliances.iter().position(|a| a.contains(&0));
    let (champ, runner) = bracket(|red, blue| {
        let team =
            std::array::from_fn(|i| profiles[alliances[if i < 3 { red } else { blue }][i % 3]]);
        let [a, b] = physics::simulate(elim, team, rng.next(), None);
        let x = a.points + b.gift;
        let y = b.points + a.gift;
        if x > y || (x == y && rng.next().is_multiple_of(2)) {
            (red, blue)
        } else {
            (blue, red)
        }
    });
    [
        rank,
        usize::from(rank <= 8),
        usize::from(selected.is_some()),
        usize::from(selected == Some(champ) || selected == Some(runner)),
        usize::from(selected == Some(champ)),
    ]
}
pub fn events(source: &str, n: usize, seed: u64, names: &[String]) {
    assert!(!names.is_empty());
    println!("build,events,mean_rank,captain_pct,playoff_pct,finals_pct,win_pct");
    let mut rng = Random(seed);
    let seeds = (0..n).map(|_| rng.next()).collect::<Vec<_>>();
    for name in names {
        let prepare = || {
            let mut g = parse(source);
            let bot = g.catalog.named(name);
            install(&mut g, bot);
            g
        };
        let qual = prepare();
        let mut elim = prepare();
        elim.coverage = None;
        elim.finish = None;
        let results = parallel::ordered(n, parallel::workers(), |i| event(&qual, &elim, seeds[i]));
        print!("{name},{n}");
        for k in 0..5 {
            let sum: usize = results.iter().map(|r| r[k]).sum();
            print!(
                ",{:.3}",
                sum as f64 / n as f64 * if k == 0 { 1. } else { 100. }
            );
        }
        println!()
    }
}

// Vary only the focal robot. Partners and opponents retain the season policy.
pub fn climbs(g: &mut Game, n: usize, seed: u64, names: &[String]) {
    assert!(g.strategy.is_some() && !names.is_empty());
    let population = g.robots.len();
    let mut cases = vec![];
    for name in names {
        let mut b = g.catalog.named(name);
        for (mode, label) in ["shoot", "situational", "commit"].iter().enumerate() {
            if mode > 0 && g.actions[b.finish.id].pts[1] == 0 {
                continue;
            }
            b.climb_mode = Some(mode as u32);
            cases.push((name, label, b.usable_capacity(g), install(g, b.clone())));
        }
    }
    let mut rng = Random(seed ^ 0x4255494c44);
    let schedule = (0..n)
        .map(|_| {
            let team = [(); 6].map(|_| rng.next() as usize % population);
            (team, rng.next() as usize % 3, rng.next())
        })
        .collect::<Vec<_>>();
    let fuel = g.rebuilt.unwrap().fuel;
    let results = parallel::ordered(cases.len() * n, parallel::workers(), |j| {
        let (mut team, i, key) = schedule[j % n];
        team[i] = cases[j / n].3;
        let [a, b] = physics::simulate(g, team, key, None);
        let mut stats = Stats::default();
        stats.record(g, &a, &b);
        (stats.sum[4], a.hits[fuel], a.end)
    });
    println!("build,mode,capacity,alliance_fuel,tele_tower,rp,delta_vs_first,paired_se,delta_vs_shoot,shoot_se");
    let mut shoot = 0;
    for (i, (name, label, capacity, _)) in cases.iter().enumerate() {
        if **label == "shoot" {
            shoot = i;
        }
        let rows = &results[i * n..(i + 1) * n];
        let count = n as f64;
        let comparison = |index: usize| {
            let d = rows
                .iter()
                .enumerate()
                .map(|(j, x)| x.0 - results[index * n + j].0);
            let mean = d.clone().sum::<f64>() / count;
            let se = if n > 1 {
                format!(
                    "{:.4}",
                    (d.map(|v| (v - mean).powi(2)).sum::<f64>() / count / (count - 1.)).sqrt()
                )
            } else {
                String::new()
            };
            format!("{mean:.4},{se}")
        };
        println!(
            "{name},{label},{capacity},{:.3},{:.3},{:.4},{},{}",
            rows.iter().map(|x| x.1 as f64).sum::<f64>() / count,
            rows.iter().map(|x| x.2 as f64).sum::<f64>() / count,
            rows.iter().map(|x| x.0).sum::<f64>() / count,
            comparison(0),
            comparison(shoot)
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn losses_feed_lower_bracket() {
        let mut played = vec![];
        let result = bracket(|a, b| {
            played.push((a, b));
            (a.min(b), a.max(b))
        });
        assert_eq!(result, (0, 1));
        assert_eq!(played.len(), 15);
        assert_eq!(played[4], (7, 4));
        assert_eq!(played[13], played[14]);
    }
}
