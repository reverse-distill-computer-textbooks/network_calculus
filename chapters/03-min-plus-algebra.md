# 3. The algebra of timing bounds

This chapter gives the arithmetic behind traffic envelopes, service guarantees, and shaping. Minimum selects the limiting allocation; ordinary addition charges each segment of that allocation. Keep track of whether a variable is an interval length, an absolute time, or a data volume. The same algebra operates on all three, but an interpretation that mixes their units is wrong.

## 3.1 Algebra with minimum as the choice operation

Treat the pointwise minimum of two upper envelopes as the stronger envelope. The counterpart of multiplication for two compatible stages is convolution, not pointwise addition. This distinction matters: using a pointwise sum of two service curves effectively gives both stages the full elapsed time, which a single bit traversing both stages does not have.

### 3.1.1 A greatest lower bound need not be achieved

The infimum of the values of a function on a domain is its greatest lower bound. Call it a minimum only if some input attains it. For example, the costs 1 + 1/n for positive integers n have infimum 1 but no minimizing integer. For a finite trace, a nonempty finite collection of finite values always attains its minimum. For continuous-time arguments, compactness and lower semicontinuity are one route from infimum to minimum; do not use a minimizing split in a proof unless its existence has been justified.

### 3.1.2 The extended-number arithmetic

In the min-plus arithmetic, a ⊕ b = min(a,b) and a ⊗ b = a+b. The identity for choice is +∞, while the identity for combination is 0. The choice operation is idempotent: a ⊕ a = a. Adding a finite cost to +∞ still gives +∞, so an impossible option cannot win a finite minimization. Distributivity follows by shifting both candidates by the same cost. If you also use −∞, set out the conventions explicitly; the indeterminate mixed sum must not silently acquire an ordinary-real meaning.

### 3.1.3 A toolbox of nondecreasing curves

Choose curves according to what they describe. A constant-rate server starts gaining credit immediately, while a rate-latency model stays at zero until its latency has elapsed. An affine burst envelope may have α(0)=0 and a positive right-hand limit there; it permits very short intervals with a large increment. A cumulative staircase instead records individual packets or sampled arrivals. Plot the value at zero separately before treating a jump as part of an ordinary affine formula.

### 3.1.4 Inverting monotone curves at a threshold

The earliest time a cumulative amount F reaches volume b can be expressed as inf{t : F(t) ≥ b}, with +∞ when the set is empty. Some definitions instead ask for strict passage above b or for the last time at or below b. These agree poorly on plateaus: if F first reaches 8 at time 4, stays at 8 through time 7, and then becomes 9, the weak crossing occurs at 4 and the strict crossing has infimum 7. Specify the inequality when translating bits into service times, especially for equalities at packet boundaries.

### 3.1.5 Curve shape and how it constrains combinations

Convexity bounds the graph from above by chords; concavity bounds it from below. Star-shaped conditions compare a curve with chords from a distinguished point, usually the origin. For example, a concave nonnegative f with f(0)=0 has f(λt) ≥ λf(t) for 0≤λ≤1, so per-unit budget f(t)/t cannot increase with t. This helps show f(s+t)≤f(s)+f(t): apply that chord bound separately to s and t with endpoint s+t. A burst-plus-rate envelope can also be subadditive directly, without invoking differentiability or chord arguments.

### 3.1.6 Compose interval costs by splitting the clock

Define (f⊗g)(t)=inf over 0≤s≤t of f(s)+g(t−s). If f and g on integer times are [0,3,6,9] and [0,2,4,6], the four candidates at t=3 are 6, 7, 8, and 9; the result is 6. Associativity follows because either parenthesization searches nonnegative allocations across the same three intervals. The convolution identity is the curve with value 0 at t=0 and +∞ afterward. For communication links, apply the theorem that connects the abstract operator to the stages' specific guarantees before using the resulting curve.

### 3.1.7 When splitting cannot improve an envelope

Subadditivity means f(s+t)≤f(s)+f(t). If f(0)=0, the two-piece convolution satisfies f⊗f=f: all splits cost at least f(t), and the split (0,t) attains that value. This is a useful test for whether repeated enforcement of the same allowance could tighten the mathematical envelope. It does not say that arbitrarily placed real implementations have identical delay or buffer occupancy.

### 3.1.8 Close a constraint under repeated partitions

An incremental bound can be tightened by taking the infimum across partitions, equivalently the pointwise infimum of the convolution powers, including the convolution identity as power zero. For instance, suppose the allowed increments at slot lengths 1 and 2 are 3 and 8. Two adjacent length-1 intervals give a stronger length-2 bound of 6. At length 2 compare the original bound with 3+3 rather than fitting a trend by eye. For a nonnegative discrete curve with f(0)=0, dynamic programming over positive segment lengths computes this closure, and the result is the greatest subadditive minorant. State the domain if you take an infimum over arbitrarily fine continuous partitions.

### 3.1.9 Recover an envelope by looking at shifted differences

Define (f⊘g)(t)=sup over u≥0 of f(t+u)−g(u) when these differences are defined. It is the least h satisfying f≤h⊗g under the corresponding ordinary-order hypotheses: the inequality against an infimum means beating every split, so rearrangement demands h(t)≥f(t+u)−g(u) for each u. By contrast with convolution, t fixes the shift rather than the total duration. For finite arrays [0,2,7] and [0,3,8], the visible candidates at t=1 are 2−0 and 7−3, giving 4 on the observed horizon. Unseen future samples may increase the true supremum.

### 3.1.10 Express shifted differences using time reversal

Extend f to negative times by −∞ for an unrestricted sup expression and define a reversed, negated kernel r with r(−u)=−g(u) on u≥0 and r(v)=−∞ for v>0. Then the max-plus convolution of f and r, evaluated at t, checks f(t−v)+r(v). The finite terms have v≤0 and reproduce the deconvolution's shifted differences. Time reversal is a change of variables, not a claim that a router can know future arrivals. This representation is useful when shifting to a max-plus solver or exchanging the roles of time indices and event counters.

## 3.2 Algebra with maximum as the choice operation

Maximum selects the latest or largest candidate instead of the least. In scheduling, the start of an operation can depend on several predecessor finish times. If a device becomes available at 9 and an item arrives at 6, a two-unit service finishes at max(9,6)+2=11. Writing that as max-plus makes the dependency and added duration explicit.

### 3.2.1 Maximum over splits and its companion residual

The max-plus convolution uses sup over candidate splits of their summed costs. Its natural companion takes infima of shifted differences rather than suprema. Use max-plus to propagate lower constraints on event times: given a chain of serial prerequisites, no start may precede its latest active prerequisite. Before translating a min-plus identity by negation, check whether the domain, the infinities, and which quantities are finite translate with it.

### 3.2.2 Why the deconvolution acts linearly in the max algebra

Fix g and consider D(f)(t)=sup over u≥0 of f(t+u)−g(u). For pointwise max of f₁ and f₂, the sup of their pointwise max equals the max of their individual sups. Also D(f+c)=D(f)+c for any finite c because a common shift can move through a supremum. Thus D preserves max and ordinary additive shifts, the two max-plus operations. The reasoning holds for the argument being shifted; it does not imply that the same map is linear in the subtracted kernel or that changing a measured window is harmless.

## 3.3 Practice and checks

**Question:** Why does combining two ideal servers at rates 3 and 2 give a rate of 2 rather than 5 in the split model? **Answer:** At t the infimum of 3s+2(t−s) occurs at s=0, giving 2t. The same volume must pass both stages; separate parallel service would require a different model.

**Question:** Can finite-window deconvolution certify a worst-case upper bound for a curve specified only on a prefix? **Answer:** No. The supremum over visible u is a lower bound on the supremum over all u. To turn a finite search into a certificate, prove a tail bound or show the supremum must already occur in the measured range.

**Run it:** [Finite residual lab](../start.md#finite-residual-lab).
