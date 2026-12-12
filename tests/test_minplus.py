from itertools import product
from pathlib import Path
import sys
import unittest

sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "examples" / "python"))
from minplus import (convolution, cumulative, curve, delay_and_backlog,
                     measured_limits, residual, simulate)


class FiniteMinPlusTests(unittest.TestCase):
    def test_exhaustive_residuation(self):
        triples = list(product(range(-1, 2), repeat=3))
        for target, kernel, x in product(triples, repeat=3):
            # Independent dense inequality oracle: each split must clear
            # its target; the row minima used by convolution are not needed.
            constraints = all(x[i] + kernel[j] >= target[i + j]
                              for i, j in product(range(3), repeat=2) if i + j < 3)
            least = residual(target, kernel)
            self.assertEqual(all(a >= b for a, b in zip(x, least)), constraints)
            self.assertEqual(all(a >= b for a, b in zip(convolution(x, kernel), target)),
                             constraints)
            self.assertTrue(all(a >= b for a, b in zip(convolution(least, kernel), target)))

    def test_invalid_horizons(self):
        for operation in (convolution, residual):
            for a, b in (([], []), ([1], [0, 1])):
                with self.assertRaises(ValueError):
                    operation(a, b)


def admitted(trace, burst, rate):
    # Enumerate every nonempty contiguous arrival interval from raw batches.
    return all(sum(trace[i:j]) <= burst + rate * (j-i)
               for i in range(len(trace)) for j in range(i+1, len(trace)+1))


def fifo_count_oracle(trace, stages):
    # Rebuild one unit at a time using a free service slot calendar, not a
    # per-slot backlog recurrence. Slot availability starts at slot 1.
    times = [t for t, n in enumerate(trace, 1) for _ in range(n)]
    for capacity, latency in stages:
        used = {}
        latest = 1
        output = []
        for t in times:
            slot = max(latest, t)
            while used.get(slot, 0) == capacity:
                slot += 1
            used[slot] = used.get(slot, 0) + 1
            output.append(slot + latency)
            latest = slot
        times = output
    return [sum(t <= u for t in times) for u in range(len(trace) + 1)]


class TandemTests(unittest.TestCase):
    def test_curve_composition(self):
        for r1, r2, t1, t2 in product(range(1, 4), range(1, 4), range(4), range(4)):
            self.assertEqual(convolution(curve(r1, t1, 12), curve(r2, t2, 12)),
                             curve(min(r1, r2), t1 + t2, 12))

    def test_bounded_traces(self):
        count = 0
        for b, r, r1, r2, t1, t2 in product(range(3), range(3), range(1, 4),
                                             range(1, 4), range(2), range(2)):
            if r > min(r1, r2):
                continue
            stages = [(r1, t1), (r2, t2)]
            d_bound, b_bound = delay_and_backlog(b, r, stages)
            for trace in product(range(4), repeat=3):
                if not admitted(trace, b, r):
                    continue
                full = trace + (0,) * (d_bound + 1)
                arrivals = cumulative(full)
                departures = simulate(full, stages)
                self.assertEqual(departures, fifo_count_oracle(full, stages))
                composed = curve(min(r1, r2), t1 + t2, len(full))
                self.assertEqual(convolution(arrivals, composed), departures)
                delay, backlog = measured_limits(arrivals, departures, len(trace))
                self.assertLessEqual(delay, d_bound)
                self.assertLessEqual(backlog, b_bound)
                count += 1
        self.assertEqual(count, 5360)  # explicit enumeration coverage guard

    def test_scope_errors(self):
        for args in ((0, 3, [(2, 0)]), (0, 0, []), (0, 0, [(0, 0)]),
                     (0, 0, [(1, -1)])):
            with self.assertRaises(ValueError):
                delay_and_backlog(*args)
        with self.assertRaises(ValueError):
            measured_limits([0, 2], [0, 1], 1)


if __name__ == "__main__":
    unittest.main()
