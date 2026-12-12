# 8. Shaping with a moving traffic budget

If an egress contract changes with the calendar, a rate measured since startup cannot describe every admissible burst. Use a two-time constraint and log the state that crosses a change point. Shaping postpones output; policing may drop nonconforming input instead.

## 8.1 Model the change rather than averaging it away

An uplink might be allocated 10 units per tick during a maintenance window and only 3 afterward. Averaging these capacities makes a quiet maintenance period look like credit that can be spent long after the allocation changes. A time-dependent regulator states what the output is allowed to do in each interval; a separate queue holds data that is still waiting. Use it when the service schedule is a known function of time rather than a random average.

## 8.2 A two-endpoint bound and its closure

Write D(t) ≤ D(s) + H(t,s) for s ≤ t, with D ≤ A to prevent sending nonexistent traffic. For a finite tick model with H(t,t) = 0 and fixed D(0) = A(0) = 0, compute the greedy D(t) as the minimum of A(t) and D(s) + H(t,s) over earlier s. Induction shows that any feasible cumulative output is no larger; for this construction to represent a flow, require that the modeled constraints admit a nondecreasing causal output. The min-plus closure replaces a direct H with the least cost over chains of increasing timestamps: if H(1,0) = 2, H(2,1) = 2 and H(2,0) = 7, the first two constraints already restrict D(2) to at most 4. One valid use is a conjunction of initially empty leaky-bucket meters, with H(t,s) for t > s given by the minimum across meters of their current occupancy caps bⱼ(t) plus the leakage ∫ from s to t of rⱼ(u) du. The cap is evaluated at t; it is not necessarily the cap that applied at s.

## 8.3 Fixed parameters with a warm start

A steady configuration may begin with queue contents or partially consumed burst allowance. These states are independent. On a live handoff, record both: restoring only the traffic queue can create a burst that would not have been legal before the handoff.

### 8.3.1 Existing work in the holding queue

Let W₀ be buffered work, A the later cumulative input, D the cumulative departures since handoff, and σ the stationary shaping envelope. The queue begins with available data W₀ but with D(0) = 0, so constraints include D(t) ≤ A(t) + W₀ and D(t) ≤ σ(t), as well as all later interval inequalities. For a suitable subadditive σ, the greedy result is min(σ(t), W₀ + (A ⊗ σ)(t)). With no new work, W₀ = 5 and σ(t) = 2t, it releases 2 units by t = 1 and has released all 5 by t = 2.5. Useful for checkpoint/restart or when zooming into a nonempty queue mid-trace.

### 8.3.2 Previously consumed burst allowance

Use the leaky-bucket occupancy convention: initial occupancy q₀ is past consumption, so available burst allowance is b−q₀, not q₀. For times after the start, the bound from the origin is rt + b−q₀; intervals wholly after the start must still satisfy the stationary bucket bound. The initial-origin bound for several buckets is the minimum of their individual bounds. With b = 7, q₀ = 5 and r = 3, immediately after a handoff at most 2 units of burst room remain. A token-bucket implementation starts with 2 tokens in the equivalent credit convention, not 5.

## 8.4 When the meter settings change during a trace

Piecewise constant settings let you carry both the queue and each meter occupancy across a rate change and use stationary formulas on the next segment. As an example, a backlog of 9 units starts a fresh segment with b = 6, q₀ = 4 and r = 1 unit/ms. With no new input, the segment can release at most 2 units immediately and at most 5 by 3 ms. Resetting the meter would incorrectly allow 6 immediately. When a proposed new cap lies below the current occupancy, decide on the transition semantics explicitly: the ideal bound may require a different earlier schedule to avoid that state, while a causal implementation might forbid new output until enough occupancy leaks away. Neither model silently makes already sent bytes disappear.

## 8.5 Where to check the assumptions

Read Chapter 4's closure method alongside Chapter 8 before replacing an interval operator with a stationary convolution. When checking published or product-specific shapers, separate fluid bounds from packet admission rules: a 4-unit packet may have to wait when exactly 3 units are permitted even if the fluid model has positive output. Also specify whether the guarantees apply continuously or only at sampling instants.

**Q:** If two consecutive one-tick constraints each allow 3 units and the direct two-tick constraint allows 8, how many may depart in the two ticks?

**A:** At most 6, assuming compatible constraints at the intermediate timestamp. The direct upper bound is not the only bound; closure accounts for the intermediate timestamp.
