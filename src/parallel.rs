//! Assign work dynamically but return results in input order. Workers never
//! share RNG state or write to the output streams.
use std::sync::atomic::{AtomicUsize, Ordering};
use std::thread;

pub fn workers() -> usize {
    match std::env::var("FRCSIM_THREADS") {
        Ok(value) => value
            .parse::<std::num::NonZeroUsize>()
            .expect("FRCSIM_THREADS must be a positive integer")
            .get(),
        Err(_) => thread::available_parallelism().map_or(1, usize::from),
    }
}

pub fn ordered<T: Send>(count: usize, threads: usize, job: impl Fn(usize) -> T + Sync) -> Vec<T> {
    if threads <= 1 || count <= 1 {
        return (0..count).map(job).collect();
    }
    let next = AtomicUsize::new(0);
    let mut results: Vec<_> = (0..count).map(|_| None).collect();
    thread::scope(|scope| {
        let handles: Vec<_> = (0..threads.min(count))
            .map(|_| {
                scope.spawn(|| {
                    let mut local = Vec::new();
                    loop {
                        let i = next.fetch_add(1, Ordering::Relaxed);
                        if i >= count {
                            break;
                        }
                        local.push((i, job(i)));
                    }
                    local
                })
            })
            .collect();
        for handle in handles {
            for (i, value) in handle.join().unwrap() {
                results[i] = Some(value);
            }
        }
    });
    results.into_iter().map(Option::unwrap).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn handles_short_and_uneven_schedules() {
        for count in [0, 1, 3, 101] {
            assert_eq!(ordered(count, 4, |i| i * i), ordered(count, 1, |i| i * i));
        }
    }
}
