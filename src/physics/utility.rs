//! Teleop decisions use only the state visible at the start of a tick.
use super::*;

pub(super) struct View<'a> {
    pub scores: &'a [Score; 2],
    pub bodies: &'a [Body; 6],
    pub team: &'a [usize; 6],
    pub intentions: [Option<usize>; 6],
    pub remaining: u32,
}

pub(super) fn travel(distance: f64, speed: f64, accel: f64) -> f64 {
    if distance < speed * speed / accel {
        2. * (distance / accel).sqrt()
    } else {
        distance / speed + speed / accel
    }
}

impl Agent<'_> {
    pub(super) fn choose(&self, g: &Game, view: &View, i: usize) -> Option<Step> {
        let f = g.field.as_ref().unwrap();
        let s = &view.scores[i / 3];
        let opp = &view.scores[1 - i / 3];
        let margin = (s.points + opp.gift) as f64 - (opp.points + s.gift) as f64;
        let seconds = view.remaining as f64 * DT;
        let bot = self.profile;
        let d = self.driver;
        let pos = view.bodies[i].p;
        let speed = d.speed * (0.55 + 0.3 * d.skill + 0.15 * d.risk);
        let handling = 1.25 - 0.25 * d.skill - 0.18 * d.risk;
        let cage = f.site(&f.targets[&bot.finish.id], i);
        let finish = &g.actions[bot.finish.id];
        let finish_points = finish.pts[1] as f64 * bot.finish.p;
        let bonus_in_reach = g
            .finish
            .is_some_and(|n| s.end < n && s.end + finish.pts[1] >= n);
        let buffer = (1. - d.risk) * 2. + if bonus_in_reach { 1. } else { 0. };
        let reserve =
            |p: V| bot.finish.time as f64 + travel((p - cage).len(), speed, d.accel) + buffer;
        if seconds <= reserve(pos) {
            return None;
        }
        let mut best = None;
        let mut high = f64::NEG_INFINITY;
        for &step in &bot.tele {
            let a = &g.actions[step.id];
            if !a.remaining_window(g.clock[1] * HZ - view.remaining) {
                continue;
            }
            let held = a.pool == self.cargo;
            if s.hits[step.id] >= a.cap || (!held && s.left[a.pool] == 0) {
                continue;
            }
            let target = f.site(&f.targets[&step.id], i);
            let pickup = a.pool != 0 && !held;
            let first = if pickup {
                f.site(&f.sources[&a.pool], i)
            } else {
                target
            };
            let committed = self.current == Some(step.id);
            let mut eta = travel((first - pos).len(), speed, d.accel)
                + (step.time as f64 + bot.delay * 0.5) * handling;
            if pickup {
                eta += travel((first - target).len(), speed, d.accel)
                    + (f.pickup_times[&a.pool] + bot.delay * 0.5) * handling;
            }
            if committed {
                eta = (eta - self.progress as f64 * DT).max(DT)
            }
            // Congestion and competing claims on the last open slots.
            let mut claims = 0;
            let mut partners = 0;
            for (j, other) in view.bodies.iter().enumerate() {
                if j == i {
                    continue;
                }
                let gap = other.p + other.v * 0.35 - first;
                if gap.dot(gap) < 1.44 {
                    eta += if j / 3 == i / 3 { 0.6 } else { 1.2 };
                }
                if j / 3 == i / 3 {
                    if view.intentions[j] == Some(step.id) {
                        claims += 1;
                    }
                    let mate = &g.robots[view.team[j]];
                    if mate.tele.iter().enumerate().any(|(k, x)| {
                        x.id == step.id && (mate.mix.is_empty() || mate.mix[k] > 0.05)
                    }) {
                        partners += 1;
                    }
                }
            }
            if eta > seconds {
                continue;
            }
            let p = step.p * if a.pool == 0 { 1. } else { bot.quality };
            let mut value = p * (a.pts[1] as f64 - a.gift as f64 * a.chance);
            if let Some((threshold, coop, limit, levels)) = &g.coverage {
                let cooperative = s.hits[*coop] >= *limit && opp.hits[*coop] >= *limit;
                let needed = levels.len() - usize::from(cooperative);
                let covered = levels
                    .iter()
                    .filter(|&&id| s.hits[id] >= *threshold)
                    .count();
                if covered < needed {
                    // Price progress toward a reachable RP higher when the win
                    // is less contested and when partners cannot fill this level.
                    let gap = threshold.saturating_sub(s.hits[step.id]);
                    let weight = if margin.abs() < 12. { 1. } else { 1.7 };
                    if levels.contains(&step.id)
                        && gap > 0
                        && gap as f64 <= (seconds / eta).ceil() * (1. + partners as f64)
                    {
                        value +=
                            weight * p * (1. + (2 - partners) as f64 * 0.3) / (gap as f64).sqrt();
                    }
                    if step.id == *coop && s.hits[*coop] < *limit && opp.hits[*coop] >= *limit {
                        value += weight * p;
                    }
                }
            }
            if a.cap - s.hits[step.id] <= claims {
                value *= 0.35
            }
            // Compare the marginal cycle against sacrificing the finish.
            if eta + reserve(target) > seconds {
                let urgency = if margin < 0. && -margin > finish_points {
                    0.75
                } else {
                    1.
                };
                value -= urgency
                    * (finish_points + if bonus_in_reach { 4. } else { 0. })
                    * (1. - 0.35 * d.risk);
            }
            // A quick placement still consumes the piece. Include the cost
            // of replacing held cargo when another cycle is realistic.
            let reload = if held && a.pool != 0 && s.left[a.pool] > 0 {
                let source = f.site(&f.sources[&a.pool], i);
                let cost = travel((target - source).len(), speed, d.accel)
                    + (f.pickup_times[&a.pool] + 0.5 * bot.delay) * handling;
                if seconds - eta - reserve(target) > cost {
                    cost
                } else {
                    0.
                }
            } else {
                0.
            };
            let rate = value / (eta + reload);
            let utility = if committed && rate > 0. {
                rate * 1.18
            } else {
                rate
            };
            if utility > high {
                best = Some(step);
                high = utility
            }
        }
        best.filter(|_| high > 0.)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn chooses_by_rate_and_does_not_chase_a_full_goal() {
        let mut g = parse(include_str!("../../games/2025.game"));
        // Put the least valuable level first. Equal dwell isolates point value.
        g.robots[0].tele.reverse();
        for step in &mut g.robots[0].tele {
            step.time = 3;
        }
        let bot = &g.robots[0];
        let f = g.field.as_ref().unwrap();
        let mut agent = Agent {
            profile: bot,
            driver: f.drivers[&0],
            auto: 0,
            cargo: f.preload,
            finishing: false,
            done: false,
            current: None,
            progress: 0,
            rng: Random(42),
            jitter: 1.,
        };
        let mut scores = [empty_score(&g), empty_score(&g)];
        let mut bodies = [Body::default(); 6];
        bodies[0].p = f.site(f.start.as_ref().unwrap(), 0);
        let team = [0; 6];
        let choose = |agent: &Agent, scores: &[Score; 2], seconds| {
            agent
                .choose(
                    &g,
                    &View {
                        scores,
                        bodies: &bodies,
                        team: &team,
                        intentions: [None; 6],
                        remaining: seconds * HZ,
                    },
                    0,
                )
                .map(|s| g.names[s.id].as_str())
        };
        assert_eq!(choose(&agent, &scores, 100), Some("L4"));
        let id = bot.tele.last().unwrap().id;
        scores[0].hits[id] = g.actions[id].cap;
        assert_eq!(choose(&agent, &scores, 100), Some("L3"));
        assert_eq!(choose(&agent, &scores, 5), None);
        agent.cargo = 0;
        scores[0].left[f.preload] = 0;
        assert_eq!(choose(&agent, &scores, 100), None);
    }
}
