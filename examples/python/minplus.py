"""Integer-slot network calculus examples; no third-party dependencies."""


def convolution(left, right):
    """Return (left ⊗ right)[0..N] for two arrays of length N+1."""
    if not left or len(left) != len(right):
        raise ValueError("equal, nonempty horizons required")
    return [min(left[s] + right[t - s] for s in range(t + 1))
            for t in range(len(left))]


def residual(target, kernel):
    """Pointwise least x with x ⊗ kernel >= target on the same horizon.

    Only t+s <= N is observed. This is a finite triangular residual,
    not a bound on the infinite-horizon deconvolution.
    """
    if not target or len(target) != len(kernel):
        raise ValueError("equal, nonempty horizons required")
    return [max(target[t + s] - kernel[s] for s in range(len(target) - t))
            for t in range(len(target))]


def curve(rate, latency, horizon):
    return [rate * max(0, t - latency) for t in range(horizon + 1)]


def delay_and_backlog(burst, arrival_rate, stages):
    """Return (delay slots, backlog units) for admissible integer-slot arrivals.

    stages is a nonempty iterable of (units per slot, pure delay in slots).
    Require r <= every stage rate; endpoint arrivals enter before slot service.
    """
    stages = list(stages)
    if (not stages or burst < 0 or arrival_rate < 0
            or any(rate <= 0 or latency < 0 for rate, latency in stages)):
        raise ValueError("burst, rates and delays outside the model")
    rate = min(r for r, _ in stages)
    if arrival_rate > rate:
        raise ValueError("arrival rate exceeds bottleneck rate")
    latency = sum(t for _, t in stages)
    return latency + (burst + rate - 1) // rate, burst + arrival_rate * latency


def cumulative(trace):
    """Prefix counts, including the empty prefix at slot 0."""
    out = [0]
    for arrivals in trace:
        out.append(out[-1] + arrivals)
    return out


def simulate(trace, stages):
    """Apply greedy capacity, then pure delay, at every stage.

    Input batches enter at slots 1..N, and output is truncated at N.
    Pass explicit zero slots if future departures are needed.
    """
    trace = list(trace)
    for rate, latency in stages:
        waiting = 0
        served = []
        for arrivals in trace:
            waiting += arrivals
            released = min(waiting, rate)
            waiting -= released
            served.append(released)
        trace = [0] * min(latency, len(trace)) + served[:max(0, len(trace) - latency)]
    return cumulative(trace)


def measured_limits(arrivals, departures, last_arrival_slot):
    """Return virtual delay and backlog on the observed prefix.

    The departure trace must extend far enough to drain every measured prefix.
    """
    delay, backlog = 0, 0
    for t in range(last_arrival_slot + 1):
        backlog = max(backlog, arrivals[t] - departures[t])
        for lag, delivered in enumerate(departures[t:]):
            if delivered >= arrivals[t]:
                delay = max(delay, lag)
                break
        else:
            raise ValueError("observation horizon ends before measured prefix drains")
    return delay, backlog


def main():
    f, g = [0, 5, 6, 9], [0, 2, 4, 6]
    x = residual(f, g)
    fmt = lambda values: ", ".join(map(str, values))
    print("finite residual:", fmt(x))
    print("reconstructed:", fmt(convolution(x, g)))
    trace, stages = [4, 1, 1, 1, 0, 1] + [0] * 8, [(3, 1), (2, 2)]
    arrivals, departures = cumulative(trace), simulate(trace, stages)
    delay, backlog = measured_limits(arrivals, departures, 6)
    d_bound, b_bound = delay_and_backlog(3, 1, stages)
    print(f"tandem delay: observed {delay} slots, bound {d_bound} slots")
    print(f"tandem backlog: observed {backlog} units, bound {b_bound} units")


if __name__ == "__main__":
    main()
