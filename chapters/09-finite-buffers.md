# 9. Bounding discards in finite systems

Think of loss as a cumulative counter, not a negative departure. A finite queue puts a ceiling on unfinished work; a deadline puts a ceiling on how old accepted work may become. The two constraints can select different traffic to discard. The companion's examples are original; the authors report subsequent bug fixes in the online edition.

## 9.1 Express loss through admission constraints

Write A for offered traffic, I for admitted traffic, D for departures and L = A−I for cumulative ingress discards. Require both I and L to be nondecreasing: admitting 5 new units when only 3 arrived would otherwise let the admission process “resurrect” earlier drops. Given a monotone model for the departure mapping, seek the largest feasible admission trajectory under the constraints. Using only a lower service curve gives an upper bound on losses, not necessarily an exact count for every device meeting that curve.

### 9.1.1 Overflow and disjoint overload windows

With buffer X, require I(t)−D(t) ≤ X. For the ideal system whose departure operator is convolution with β, an interval (s,t] contributes potential overload A(t)−A(s)−β(t−s)−X. The loss representation takes the supremum of summed overload across ordered, non-overlapping intervals (allow choosing none, for zero). That construction pays X once per selected interval and does not charge the same arrivals twice. Use the sum rather than just the worst individual interval to bound cumulative losses after repeated bursts. For example, a fluid queue with 2 units of storage sees a practically instantaneous 5-unit burst twice, far enough apart to empty between bursts. It loses about 3 units from each burst, not merely 3 total. The whole-packet case requires a model of indivisible admission and the selected event order.

### 9.1.2 Admission when work has an age limit

If accepted FIFO fluid traffic must finish within d, require I(t) ≤ D(t+d). The deadline version uses the corresponding test A(t)−A(s)−β(t−s+d) rather than subtracting a buffer allowance. In a deadline-aware admission model both tests can apply, which amounts to using the smaller effective allowance of the two in the interval expression. For a fresh empty link of 3 units/ms and d = 2 ms, a coincident 8-unit burst cannot all meet its deadlines even with unlimited memory; at most 6 units can be serialized by the deadline. In a live model, waiting work can tighten this number. Distinguish a policy that rejects impossible work immediately from one that admits it and expires it later; the instantaneous loss counters can differ.

## 9.2 From an arrival envelope to a fraction lost

An upper arrival envelope α bounds A(t)−A(s) for the length of each candidate interval. At each positive duration u with α(u) > 0, compare β(u)+X to α(u). A uniform fractional loss upper bound is the nonnegative part of 1 minus the infimum of that ratio over possible interval lengths. The proof applies the same fraction to each interval's offered traffic, then uses disjointness to bound the total by that fraction times A. For a finite observation horizon restrict durations to that horizon; define the observed fraction only when some data arrived. For example, α(u) = 10 + 2u for u > 0, β(u) = 5u, X = 4 gives a ratio increasing from 0.4, hence a bound of 60%. That is a deterministic ceiling, not a prediction that the drop rate will be 60%.

## 9.3 Replace a complex lossy element by simpler comparators

A useful comparator must see the specified traffic trace and obey the theorem's buffer, service and independence conditions. Pointwise dominance of cumulative losses does not turn into dominance at every time of the actual loss events. Compare quantities in units of data rather than interpreting the result as a bound on the length of a congestion alarm.

### 9.3.1 Separate overflow from conformance discard

One upper-bounding construction uses a storage element with the same capacity X and an isotone departure map no slower pointwise than the target, then restrains its output with the matching policer. Sum the storage discards and the policer discards on the same horizon. To see why this can dominate the original loss accounting, the faster element's output on a window is at least that window's offered increment minus buffering slack and its storage losses. Any residual excess over the policer's target curve has to appear in the policing account. Summing over disjoint windows preserves the inequality. For example, two comparator counters of 7 and 4 units imply an upper bound of 11 for the original; the split into 7 and 4 belongs to the comparator, not to the underlying device.

### 9.3.2 Variable-rate contract via constant-rate surrogates

For an idealized VBR shaper with peak P, sustainable M ≤ P, burst allowance B and buffer X, the service allowance is min(Pu, Mu+B). Two parallel constant-rate comparators can use rates P and M with buffers X and X+B, respectively, fed copies of the same offered trace. Interval overload against the smaller allowance becomes the larger of the two comparison overloads, bounded by the sum of their positive parts. A different construction uses cascaded comparators, where the second sees the first's output instead of the original traffic. Do not sum counts from a hybrid of the two models or infer identical drop times. If choosing a model for engineering work, validate with a trace containing both a single large burst and repeated bursts, since a comparator that is sharp for one may be loose for the other.

## 9.4 Keeping a queue between two reflecting barriers

Start with an unconstrained net-input path z and form Q = z+U−L, with 0 ≤ Q ≤ X. U accounts for unused service at the empty boundary; L accounts for loss at the full boundary. The regulators are nondecreasing and should increase only to prevent crossing their corresponding barriers. In an integer-step fluid illustration with X = 4, Q initially 0 and net increments [6, −7, 3], clamping after each increment gives [4, 0, 3]. The upper regulator rises by 2 on step 1, the lower by 3 on step 2, and neither rises on step 3. The balance check is final net input 2 plus unused service 3 minus losses 2 = final queue 3. This rule applies to the stated net-step model; it does not resolve arrival–service ordering within a slot. A simultaneous arrival and service event with an ingress buffer cap may produce different loss totals depending on that ordering.

## 9.5 Checks before using a loss bound

Read the assumptions of the underlying service curve and compare them with the actual discard policy: tail drop, deadline clipping and explicit policing create different admission trajectories. The online author revision documents corrections, so check the current formulas rather than copying the typeset 2001 equations uncritically. Use a small event trace and the conservation identity before applying the assumptions to aggregate field measurements.

**Q:** Can adding a unit of buffer fix a case in which service cannot finish the admitted burst before its hard deadline?

**A:** Not by itself. Extra storage changes the overflow constraint but does not improve the work that can depart by t+d. A faster service path, a larger deadline, lower intake or an explicit discard policy is needed.
