# 1. Traffic envelopes and service guarantees

A utilization figure answers how much work a link sees on average. A deterministic guarantee answers a different question: how bad can the queue get over *any* interval allowed by a contract? This chapter translates interval promises into storage and latency budgets.

## 1.1 Cumulative descriptions of a stream

Use increasing curves A and D for admitted and departed volume. Their units must match (bytes, cells, or bits). With an initially empty, lossless element, 0 ≤ D(t) ≤ A(t). This model removes packet identities but preserves the amount of outstanding work.

### 1.1.1 Clock conventions and cumulative curves

A(t)−A(s) counts arrivals in the interval defined by the endpoint convention. A left-continuous continuous-time curve can record volume strictly before t; a slotted trace can record everything through boundary t. Choose the convention before subtracting traces. A burst at a boundary should not accidentally serve itself a slot early.

### 1.1.2 Queue occupancy and virtual waiting

At t the vertical gap A(t)−D(t) is backlog; the shortest horizontal shift d ≥ 0 for which D(t+d) ≥ A(t) is virtual delay. For example, if A(7)=19 and D is 13, 16, then 19 at times 7, 8, 9, these quantities are six units and two slots. For FIFO this horizontal comparison tracks the last volume counted in A(t). Without FIFO it need not bound a specific packet; for a left-continuous jump use the right limit to include newly arrived bits.

### 1.1.3 Playback as a cumulative-demand problem

Suppose a decoder consumes frames by deadlines 8, 11, and 12 ms. A startup offset moves all three deadlines and may cover delivery jitter; capacity must still absorb frames arriving early. Compare cumulative reception to the shifted cumulative demand to check underrun, and subtract demand from reception to determine stored frames. An average frame rate alone sees neither problem.

## 1.2 Bounding arrivals by elapsed time

An arrival envelope α is a universal cap, not a fitted mean. Use one when policing a source or proving downstream buffer limits. A small envelope is useful only if the actual source complies.

### 1.2.1 The interval inequality

Require A(t)−A(s) ≤ α(t−s) for every s ≤ t. A burst allowance b and rate r give α(u)=b+ru for positive u and α(0)=0. A trace with burst 7 and sustained rate 2 can send 13 units over three time units, but it cannot emit that maximum independently in adjacent windows.

### 1.2.2 Buckets, timestamps, and cell conformance

A token-bucket policer refills at rate r up to b, charging each admitted packet its size. Its leaky-bucket counterpart accounts for outstanding debt; the generic cell-rate algorithm uses eligibility timestamps for fixed-size cells with a tolerance. With b=8 and r=2, spending 7 tokens leaves only 3 after one unit of time. Decide whether a nonconforming arrival is marked/dropped or queued: the latter is shaping and adds waiting.

### 1.2.3 Envelopes under partitioning

If a cap promises at most 5 units per slot, a stated cap of 15 over two slots is redundant: splitting the interval already proves 10. A subadditive envelope satisfies α(x+y) ≤ α(x)+α(y). Taking the infimum over partitions tightens a loose cap without excluding any conforming input. This is useful when a policy was produced by combining individually reasonable but inconsistent window limits.

### 1.2.4 Tight envelope of a fixed trace

For duration u, take the supremum of A(s+u)−A(s) over s. This trace-specific cap is as small as possible; splitting every window shows its subadditivity. On per-slot increments [1,4,0,3], the observed two-slot maximum is 5. An empirical maximum computed on a finite prefix is not a promise about future traffic.

## 1.3 Translating server behavior into a lower bound

A service curve β gives D(t) ≥ (A⊗β)(t), where convolution takes the infimum of A(s)+β(t−s) over 0 ≤ s ≤ t. It is a guarantee, not in general a complete server model.

### 1.3.1 Ordinary versus busy-period service

Ordinary service works by comparing at candidate cut points. A strict service curve additionally promises service during every continuously backlogged interval. That stronger property is useful when subtracting cross traffic; do not infer it from an end-to-end inequality. The output need not equal the convolution unless a suitable exact server model is assumed.

### 1.3.2 A rate with an initial wait

A link that can be denied up to T before receiving a reserved share R has the candidate rate–latency curve β(u)=R max(u−T,0), provided the scheduler establishes the guarantee. A pure lossless fixed delay instead has an impulse-like service curve: zero through the delay and unbounded after it, with the boundary interpreted consistently. For a bounded-rate real port, never replace serialization with an instantaneous delay element without justification.

## 1.4 Three calculations from the same curves

Measure curve gaps in the intended dimension. Lower service and upper arrivals are deliberately asymmetric.

### 1.4.1 Storage, time, and departure burstiness

Backlog is bounded by sup_u(α(u)−β(u)); FIFO time by the worst horizontal shift taking α under β. A departure envelope is given by deconvolution, (α⊘β)(u)=sup_v(α(u+v)−β(v)), with zero-duration normalization as needed. If b=6, r=2, R=5 and T=3 in the continuous fluid model, the backlog bound is 12 and the delay bound is 4.2. Positive-duration departures then admit burst 12 at sustained rate 2. If r exceeds R, there is no finite long-run bound from these curves.

### 1.4.2 Is the bound reachable?

The backlog and delay suprema can be tight over the whole class of conforming traffic and servers under suitable regularity assumptions. For the preceding rate–latency case, let traffic burst just after startup and continue at rate 2 while service waits until time 3. Backlog approaches or reaches 12 at release, depending on endpoint conventions. This does not establish tightness for a fixed implementation with a smaller admission burst or a server that starts sooner. Departure-envelope tightness is a separate, stronger construction.

### 1.4.3 Replacing a chain by one service curve

Associativity lets two serial guarantees β₁ and β₂ become β₁⊗β₂. In the fluid rate–latency case with rates 5 and 3 and latencies 2 and 4, the result is rate 3 and latency 6. Apply the source burst once; summing hop-level delay estimates can pay for it more than once. Intervening arrivals, packetization, or non-series topology may require a model beyond this simple substitution.

### 1.4.4 Obtaining a less pessimistic storage estimate

With a strict service guarantee, if α(u₀) ≤ β(u₀) for some u₀ > 0, by u₀ service since the start of a busy period can match or exceed its admissible arrivals. A continuously backlogged interval therefore cannot persist past that point; search only shorter windows. For an ordinary service curve, subadditive α and superadditive β also let you discard full blocks of u₀ when bounding the gap, because each contributes a nonpositive difference. That algebraic argument alone says nothing about busy-period duration. For α(u)=6+2u and β(u)=5 max(0,u−3), the first positive crossing is u₀=7.

If a downstream lossless queue is preceded by a known regularizer or server, use any proven additional cap on its arrivals as well as the propagated envelope; the smaller cap is sound. For example, a node's upstream physical rate 4 imposes α(u)≤4u for fluid departures even if deconvolution gives 12+2u. At service latency 3 both may agree at 12, but at shorter windows the physical-rate cap can be much tighter. Recompute the supremum; lowering a curve at some points may not reduce the worst gap.

## 1.5 Lossless regulators that release as soon as allowed

Use shaping to convert bursty traffic to a declared profile before admitting it downstream. Budget queue memory and added delay: unlike a policer, a shaper retains nonconforming work.

### 1.5.1 Admissible output and work retention

A greedy fluid shaper respects its output envelope and releases the maximum feasible cumulative amount without creating work. Given a fixed input and constraint, greediness is an ordering property on output curves, not a demand to transmit at every instant.

### 1.5.2 Computing the greedy departure curve

For an initially empty fluid shaper with a suitable subadditive constraint σ and σ(0)=0, output is A⊗σ. At each t, all earlier s impose D(t)≤A(s)+σ(t−s), hence the tightest cap. For a batch of 9 available at startup, with burst budget 3 and rate 2, cumulative release starts at 3 and climbs to 9 in three time units. Keep startup convention explicit when turning that formula into a discrete test.

### 1.5.3 Idempotence and reshaping along a path

Because σ⊗σ=σ for a normalized subadditive σ, applying two identical ideal fluid shapers directly in series yields the same curve as one. A separately proven reshaping theorem may also avoid increasing a particular end-to-end worst-case bound in a chain; it does not imply zero waiting at every shaper. Packetization, altered shaping profiles, and initial contents must be checked separately.

## 1.6 Upper service limits and the distribution of waiting

A lower promise answers how quickly a queue *must* drain. An upper promise answers how fast it *can* deliver output under the model. Both are relevant to bounding traffic bursts and timing variation.

### 1.6.1 A service ceiling

One maximum-service representation is D≤A⊗γ, in contrast to D≥A⊗β. For a continuously serialized, unbuffered departure interface running at at most C, the cumulative departure cap is consistent with γ(u)=Cu; verify startup and quantities for batch departures. Combined service information can tighten output bounds or yield lower bounds on delay. It cannot justify a stronger lower throughput promise by itself.

### 1.6.2 Recovering time from occupancy

With FIFO, 18 queued bits and at least 6 bit/time of service until the backlog drains imply at most three time units to finish those bits if there is no residual latency. Add any still-possible startup delay. In a non-FIFO system, a small occupancy can hide a starved old packet, so a backlog estimate is not a substitute for a service/order argument.

### 1.6.3 Fixed transit versus jitter

Fixed transit time translates A and preserves relative spacing. Variable delay can bring distant arrivals together: if two packets depart together after individual delays of 5 and 1, they may have arrived four time units apart. A bounded-delay element can increase an envelope's burst allowance even when its average throughput is unchanged.

## 1.7 Whole packets are not fluid

Packet boundaries determine when a counted byte becomes visible to the next stage. Check whether service is measured at bit transmission, complete-packet completion, or admission to the next queue.

### 1.7.1 A regular line with irregular completion events

At one byte per time unit, sending packets of 1, 5, and 2 bytes produces completion times 1, 6, and 8. The visible release at time 6 jumps by five bytes, although nothing violated the one-byte physical rate. Counting completions therefore requires a packetization term in a departure envelope.

### 1.7.2 Rounding down to the last packet boundary

For cumulative packet boundaries L(n), map a transmitted volume x to the greatest L(n) ≤ x. If boundaries are 0, 4, 11, and 15, a fluid total of 10 advertises only 4 completed bytes; the deficit is less than maximum packet size 7. A bounded maximum packet size is a useful design assumption because it limits the gap from fluid service.

### 1.7.3 Order of shaping and packet completion

Applying a fluid envelope and then rounding to packet boundaries can shift when a whole packet counts against an interval. Showing that packetization is monotone and bounded in error does not prove that it commutes with a shaper. Compare intervals crossing a packet completion or use appropriate guaranteed-rate and packet-length hypotheses before substituting one order for another.

### 1.7.4 Regulating at packet granularity

An all-or-nothing regulator waits until a full packet is eligible. A standard bucket of capacity 5 cannot release a length-7 packet, even after an arbitrarily long idle period. Choose a burst allowance at least the largest legal packet, along with a rate, before sizing the regulator or proving its progress.

## 1.8 Admission from delay budgets and equivalent rates

Here “effective” concerns deterministic, lossless constraints; it is not a probabilistic large-deviation estimate. Treat capacity as a resource budget and retain the delay assumption alongside it.

### 1.8.1 A flow's rate demand at a chosen delay

For a fluid constant-rate link with zero extra latency, delay budget d>0 requires α(u)≤C(u+d) for all u≥0, using endpoint limits. The minimum C is the supremum of α(u)/(u+d). For a bucket (b,r)=(12,2) and d=3, C≥max(2,12/3)=4. No single equivalent rate is valid for every d.

### 1.8.2 Finding capacity for an aggregate

Sum individual envelopes for an always-safe aggregate bound, then compute the rate demand for the shared deadline. Summing each flow's independent maximum rate requirement can overestimate the aggregate requirement because the peak ratios may occur at different window lengths. If bursts are jointly constrained, prove the tighter aggregate cap rather than assuming their peaks cannot coincide.

### 1.8.3 A FIFO admission region

For n identical bucket flows with burst 4 and rate 1 on a fluid constant-rate 10 link and a delay budget of two time units, n≤10 from rate and 4n≤20 from delay, so at most five flows satisfy both. A small traffic matrix can satisfy long-run load yet fail admission on aligned bursts. Mixed deadlines need more care; one shared FIFO waiting bound must meet every participating deadline.

## 1.9 Why departure-envelope tightness takes a construction

The book’s Theorem 1.4.5 concerns whether the upper envelope from deconvolution is itself the least possible guaranteed envelope after normalization and under the stated hypotheses. Bounding one interval is not enough: a witness must preserve input conformity across *all* intervals, be causal, and serve without creating volume. The construction selects candidate windows that approach the suprema and embeds them in a single feasible trajectory; at joins, intervals crossing the seams still need the same arrival cap. Distinguish this existence argument from a claim about the one scheduler on your bench.

## 1.10 When to consult the underlying results

Use the references in the book for formal restrictions on curves (continuity, normalization, finite packet size) or when combining models from different papers. A quick sanity check for any imported formula is to try a zero-latency constant-rate server, no background traffic, and a single burst. Check dimensions before adding rates or latencies.

## 1.11 Original review problems

**Q:** A bucket (9,1) feeds a fluid rate–latency server (4,2). Give storage and delay bounds. **A:** 11 units and 4.25 time units; setting the rate to 0.5 destroys finiteness for indefinite admissible traffic.

**Q:** Why is predicting 11 units of backlog not the same as scheduling the buffer drain with 11 units available? **A:** The first is an upper bound over many inputs; a scheduler needs the actual arrival trajectory and the ordering/eligibility rules.

**Q:** A trace shows backlog 0 but contains delayed packets. Contradiction? **A:** Not necessarily: the observation could be after draining, or the packet latency may include propagation outside the measured queue.

**Run it:** [Tandem service lab](../start.md#tandem-service-lab).
