//! Integer-slot network calculus examples. Compile with rustc --edition=2021.
//! Small integer inputs; callers must keep intermediate arithmetic in range.

fn convolution(left: &[i64], right: &[i64]) -> Option<Vec<i64>> {
    if left.is_empty() || left.len() != right.len() {
        return None;
    }
    (0..left.len())
        .map(|t| {
            (0..=t)
                .map(|s| left[s].checked_add(right[t - s]))
                .collect::<Option<Vec<_>>>()?
                .into_iter()
                .min()
        })
        .collect()
}

fn residual(target: &[i64], kernel: &[i64]) -> Option<Vec<i64>> {
    if target.is_empty() || target.len() != kernel.len() {
        return None;
    }
    (0..target.len())
        .map(|t| {
            (0..target.len() - t)
                .map(|s| target[t + s].checked_sub(kernel[s]))
                .collect::<Option<Vec<_>>>()?
                .into_iter()
                .max()
        })
        .collect()
}

#[cfg(test)]
fn curve(rate: usize, latency: usize, horizon: usize) -> Vec<i64> {
    (0..=horizon)
        .map(|t| (rate * t.saturating_sub(latency)) as i64)
        .collect()
}

fn delay_and_backlog(burst: usize, arrival_rate: usize, stages: &[(usize, usize)])
    -> Option<(usize, usize)>
{
    let rate = stages.iter().map(|&(rate, _)| rate).min()?;
    if rate == 0 || arrival_rate > rate {
        return None;
    }
    let latency = stages.iter().try_fold(0usize, |sum, &(_, t)| sum.checked_add(t))?;
    Some((
        latency.checked_add(burst.div_ceil(rate))?,
        burst.checked_add(arrival_rate.checked_mul(latency)?)?,
    ))
}

fn cumulative(trace: &[usize]) -> Vec<i64> {
    let mut total = 0;
    let mut result = vec![0];
    for &value in trace {
        total += value as i64;
        result.push(total);
    }
    result
}

fn simulate(trace: &[usize], stages: &[(usize, usize)]) -> Vec<i64> {
    let mut trace = trace.to_vec();
    for &(rate, latency) in stages {
        let mut waiting = 0;
        let served: Vec<_> = trace.iter().map(|&arrivals| {
            waiting += arrivals;
            let released = waiting.min(rate);
            waiting -= released;
            released
        }).collect();
        trace.fill(0);
        let start = latency.min(trace.len());
        let count = trace.len() - start;
        trace[start..].copy_from_slice(&served[..count]);
    }
    cumulative(&trace)
}

fn measured_limits(arrivals: &[i64], departures: &[i64], last: usize) -> Option<(usize, i64)> {
    if last >= arrivals.len() || last >= departures.len() {
        return None;
    }
    let (mut delay, mut backlog) = (0, 0);
    for t in 0..=last {
        backlog = backlog.max(arrivals[t] - departures[t]);
        let lag = departures[t..].iter().position(|&delivered| delivered >= arrivals[t])?;
        delay = delay.max(lag);
    }
    Some((delay, backlog))
}

fn format(values: &[i64]) -> String {
    values.iter().map(i64::to_string).collect::<Vec<_>>().join(", ")
}

fn main() {
    let (f, g) = ([0, 5, 6, 9], [0, 2, 4, 6]);
    let x = residual(&f, &g).unwrap();
    println!("finite residual: {}", format(&x));
    println!("reconstructed: {}", format(&convolution(&x, &g).unwrap()));
    let mut trace = vec![4, 1, 1, 1, 0, 1];
    trace.resize(14, 0);
    let stages = [(3, 1), (2, 2)];
    let (delay, backlog) = measured_limits(&cumulative(&trace), &simulate(&trace, &stages), 6)
        .unwrap();
    let (d_bound, b_bound) = delay_and_backlog(3, 1, &stages).unwrap();
    println!("tandem delay: observed {delay} slots, bound {d_bound} slots");
    println!("tandem backlog: observed {backlog} units, bound {b_bound} units");
}

#[cfg(test)]
mod tests {
    use super::*;

    fn triple(mut index: usize, radix: usize) -> [usize; 3] {
        std::array::from_fn(|_| {
            let value = index % radix;
            index /= radix;
            value
        })
    }

    #[test]
    fn exhaustive_residuation() {
        let triples: Vec<_> = (0..27).map(|i| triple(i, 3).map(|x| x as i64 - 1)).collect();
        for target in &triples {
            for kernel in &triples {
                let least = residual(target, kernel).unwrap();
                assert!(convolution(&least, kernel).unwrap().iter().zip(target).all(|(a, b)| a >= b));
                for x in &triples {
                    let constraints = (0..3).all(|i| (0..3-i).all(|j| x[i] + kernel[j] >= target[i+j]));
                    assert_eq!(x.iter().zip(&least).all(|(a, b)| a >= b), constraints);
                    assert_eq!(convolution(x, kernel).unwrap().iter().zip(target).all(|(a, b)| a >= b),
                               constraints);
                }
            }
        }
    }

    #[test]
    fn invalid_horizons_and_overflow() {
        for operation in [convolution, residual] {
            assert_eq!(operation(&[], &[]), None);
            assert_eq!(operation(&[0], &[0, 1]), None);
        }
        assert_eq!(convolution(&[i64::MAX], &[1]), None);
        assert_eq!(residual(&[i64::MIN], &[1]), None);
    }

    fn admitted(trace: &[usize], burst: usize, rate: usize) -> bool {
        (0..trace.len()).all(|i| (i+1..=trace.len())
            .all(|j| trace[i..j].iter().sum::<usize>() <= burst + rate * (j-i)))
    }

    fn fifo_oracle(trace: &[usize], stages: &[(usize, usize)]) -> Vec<i64> {
        use std::collections::BTreeMap;
        let mut times = Vec::new();
        for (i, &n) in trace.iter().enumerate() {
            times.extend(std::iter::repeat_n(i + 1, n));
        }
        for &(capacity, latency) in stages {
            let mut used = BTreeMap::new();
            let mut last = 1;
            for t in &mut times {
                let mut slot = last.max(*t);
                loop {
                    let allocation = used.entry(slot).or_insert(0);
                    if *allocation < capacity {
                        *allocation += 1;
                        *t = slot + latency;
                        last = slot;
                        break;
                    }
                    slot += 1;
                }
            }
        }
        (0..=trace.len()).map(|u| times.iter().filter(|&&t| t <= u).count() as i64).collect()
    }

    #[test]
    fn composition_equals_closed_form() {
        for r1 in 1..=3 {
            for r2 in 1..=3 {
                for t1 in 0..=3 {
                    for t2 in 0..=3 {
                        assert_eq!(convolution(&curve(r1, t1, 12), &curve(r2, t2, 12)).unwrap(),
                                   curve(r1.min(r2), t1+t2, 12));
                    }
                }
            }
        }
    }

    #[test]
    fn bounded_traces() {
        let mut count = 0;
        for b in 0..=2 {
            for r1 in 1..=3 {
                for r2 in 1..=3 {
                    let bottleneck = r1.min(r2);
                    for r in 0..=2.min(bottleneck) {
                        for t1 in 0..=1 {
                            for t2 in 0..=1 {
                                let stages = [(r1, t1), (r2, t2)];
                                let (d_bound, b_bound) = delay_and_backlog(b, r, &stages).unwrap();
                                for i in 0..64 {
                                    let mut trace = triple(i, 4).to_vec();
                                    if !admitted(&trace, b, r) {
                                        continue;
                                    }
                                    trace.resize(4 + d_bound, 0);
                                    let arrivals = cumulative(&trace);
                                    let departures = simulate(&trace, &stages);
                                    assert_eq!(departures, fifo_oracle(&trace, &stages));
                                    assert_eq!(departures, convolution(&arrivals,
                                                &curve(bottleneck, t1+t2, trace.len())).unwrap());
                                    let (delay, backlog) = measured_limits(&arrivals, &departures, 3)
                                        .unwrap();
                                    assert!(delay <= d_bound && backlog <= b_bound as i64);
                                    count += 1;
                                }
                            }
                        }
                    }
                }
            }
        }
        assert_eq!(count, 5360);
    }

    #[test]
    fn scope_errors() {
        assert_eq!(delay_and_backlog(0, 3, &[(2, 0)]), None);
        assert_eq!(delay_and_backlog(0, 0, &[]), None);
        assert_eq!(delay_and_backlog(0, 0, &[(0, 0)]), None);
        assert_eq!(measured_limits(&[0, 2], &[0, 1], 1), None);
    }
}
