//! Common lineups, seeds and rival policies for each generation.
use super::*;
type Policy = [u32; 5];
const OPTIONS: [&[u32]; 5] = [
    &[30, 50, 75, 100],
    &[0, 3, 6, 10],
    &[0, 1],
    &[0, 1],
    &[0, 1, 2],
];
fn mutate(mut p: Policy, r: &mut Random) -> Policy {
    let k = r.next() as usize % 5;
    let choices = OPTIONS[k];
    let before = p[k];
    while p[k] == before {
        p[k] = choices[r.next() as usize % choices.len()];
    }
    p
}
pub fn search(source: &str, n: usize, seed: u64, generations: usize) {
    let game = parse(source);
    let base = game.strategy.expect("requires strategy season")[0];
    let mut rng = Random(seed);
    let mut pool = vec![base, [30, 0, 0, 0, 0], [100, 6, 1, 1, 1], [75, 3, 0, 1, 2]];
    let mut finalists = pool.clone();
    println!("generation,fill,lead,supplier,contest,climb,score,against,win_pct,tie_pct,mean_rp,energized,supercharged,traversal,neutral,passed,received,reopening_fuel,delta_rp,paired_se");
    for gen_id in 0..=generations {
        let test = gen_id == generations;
        if test {
            // Also isolate each lever against the season default.
            for (k, value) in [50, 0, 1, 1, 2].into_iter().enumerate() {
                let mut variant = base;
                variant[k] = value;
                if !finalists.contains(&variant) {
                    finalists.push(variant);
                }
            }
            pool = finalists.clone()
        } else {
            let parents = pool.len();
            while pool.len() < 12 {
                let child = mutate(pool[rng.next() as usize % parents], &mut rng);
                if !pool.contains(&child) {
                    pool.push(child)
                }
            }
        }
        let trials = if test { n * 4 } else { n };
        let schedule = (0..trials)
            .map(|_| {
                let team = [(); 6].map(|_| rng.next() as usize % game.robots.len());
                let rival = if test {
                    base
                } else {
                    pool[rng.next() as usize % pool.len()]
                };
                (team, rng.next(), rival)
            })
            .collect::<Vec<_>>();
        let mut rows = parallel::ordered(pool.len(), parallel::workers(), |i| {
            let mut g = parse(source);
            let mut stats = Stats::default();
            let mut counts = [0u64; 4];
            let mut rp = Vec::with_capacity(trials);
            for &(team, key, rival) in &schedule {
                g.strategy = Some([pool[i], rival]);
                let [a, b] = physics::simulate(&g, team, key, None);
                let prev = stats.sum[4];
                stats.record(&g, &a, &b);
                rp.push(stats.sum[4] - prev);
                for (c, num) in counts.iter_mut().zip(a.flow) {
                    *c += num as u64;
                }
            }
            (pool[i], stats, counts, rp)
        });
        let reference = rows.iter().find(|r| r.0 == base).map(|r| r.3.clone());
        rows.sort_by(|a, b| {
            b.1.sum[4]
                .total_cmp(&a.1.sum[4])
                .then_with(|| b.1.sum[0].total_cmp(&a.1.sum[0]))
        });
        let label = if test {
            "test".into()
        } else {
            gen_id.to_string()
        };
        for ([a, b, c, d, e], s, counts, rp) in &rows {
            let paired = if let Some(b) = &reference {
                let n = trials as f64;
                let deltas = rp.iter().zip(b).map(|(x, y)| x - y);
                let mean = deltas.clone().sum::<f64>() / n;
                let se = if trials > 1 {
                    format!(
                        "{:.4}",
                        (deltas.map(|x| (x - mean).powi(2)).sum::<f64>() / n / (n - 1.)).sqrt()
                    )
                } else {
                    String::new()
                };
                format!("{mean:.4},{se}")
            } else {
                ",".to_string()
            };
            println!(
                "{},{:.2},{:.2},{:.2},{:.2},{paired}",
                s.row(&format!("{label},{a},{b},{c},{d},{e}"), trials as f64),
                counts[0] as f64 / trials as f64,
                counts[1] as f64 / trials as f64,
                counts[2] as f64 / trials as f64,
                counts[3] as f64 / trials as f64
            );
        }
        if !test {
            pool = rows.iter().take(4).map(|x| x.0).collect();
            if !finalists.contains(&pool[0]) {
                finalists.push(pool[0])
            }
        }
    }
}
