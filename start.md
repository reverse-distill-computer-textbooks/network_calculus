# Start here

An average rate tells you what was typical, not what can fill a buffer. Network calculus addresses a different question: **given an arrival constraint and a service guarantee, what cannot go worse even on the least convenient trace?**

## A picture worth keeping

![Arrival and service curves; vertical separation at the service latency gives five units of worst-case backlog](images/arrival-service.svg)

For the continuous fluid curves in this sketch, `α(t)=3+t` for `t>0` and `β(t)=2 max(0,t−2)`. Before service starts, the gap grows; once service starts, it shrinks. The maximum vertical separation is `3+1×2=5` units. Read the horizontal deviation instead for delay (here `2+3/2=3.5` time units). Neither deviation comes from subtracting two average rates. The diagram intentionally uses continuous time; the runnable lab below uses integer slots and rounds the burst term upward.

## How to use the guide

1. Measure cumulative arrivals and departures in [Chapter 1](chapters/01-traffic-and-service.md); then derive a bound before discussing deployment.
2. If the service contract comes from a scheduler, use [Chapter 2](chapters/02-internet-guarantees.md) to identify what the scheduler actually guarantees.
3. Work through the algebra and operators in [Chapters 3](chapters/03-min-plus-algebra.md) and [4](chapters/04-system-operators.md). Check finite horizons before interpreting numeric results.
4. Put the result under stress: playback, FIFO multiplexing, packet scale, changing shapers and finite storage are distinct problems in Chapters 5–9. A basic per-flow guarantee does not become an aggregate, packet-scale or loss guarantee without additional assumptions.

## Finite residual lab

Run [Python](examples/python/minplus.py), try [Rust](examples/rust/minplus.rs), or inspect [the Python oracle tests](tests/test_minplus.py). The demo prints a least finite candidate `[3,5,7,9]` and its min-plus convolution with the chosen kernel. To make convolution lie **above** a target, all eligible splits must lie above it; each candidate coordinate is therefore a maximum of lower bounds. The reconstructed `[3,5,7,9]` majorizes target `[0,5,6,9]`; this is not subtraction, an exact inverse, or a claim beyond the sampled horizon.

## Tandem service lab

Arrivals become eligible before a slot's service. Each greedy stage has an integer throughput limit followed by its own pure slot delay. For an arrival envelope `α(n)=b+rn` at positive durations and a rate-latency service curve, the tandem has `R=min(R₁,R₂)` and `T=T₁+T₂`. With `r≤R`, compare measured trace backlog and delay against `b+rT` and `T+ceil(b/R)`; the CLI demo observes **6 units** of backlog and **4 slots** of delay against bounds of **6 units** and **5 slots**. Arrival constraints are verified on every interval of each test trace, not just from time zero.

**Try it:** increase the burst without changing the long-term rate. Predict which constraint changes the buffer requirement. Then try a sustained offered rate greater than the slower stage's capacity. No finite universal bound follows from these curves when `r>R`.
