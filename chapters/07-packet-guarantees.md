# 7. Service on short windows and at packet scale

A rate measured over the whole trace can hide a long pause after a scheduler has temporarily run ahead. This chapter develops a local guarantee that resets the accounting when appropriate, then relates the fluid and packet descriptions. Section IDs follow the 2001 print order. The authors' later online revision reorganizes this material and uses different theorem numbers.

## 7.1 Choose the time scale of the contract

Suppose a control message enters a FIFO queue just after an unusually fast burst of departures. The operator wants to know how long that message can take given the current queue, not how many bits have departed since startup. A whole-trace service curve is useful for envelope-based worst-case bounds. A local guarantee is the right tool when estimating the remaining delay from a current backlog or specifying the behavior of a packet scheduler through short bursts.

## 7.2 Service measured from an arbitrary starting point

A local statement should account both for work already present at the start of an interval and for work that arrives inside it. A server cannot be faulted for doing nothing when no work is available, but an earlier scheduling windfall should not become unlimited credit against later work.

### 7.2.1 Why a global lower bound does not reset itself

An origin-based service curve compares the observed cumulative departures with a convolution of the cumulative arrivals and a lower service curve. The comparison may leave a positive gap when many units are sent early. Those early units can keep the graph above its lower bound even while no new units depart. This is enough for certain end-to-end envelope calculations, but not enough to infer that a backlog of four units now must drain within four units of time on a nominal one-unit-per-time server. Need a guarantee quantified over intervals that start at the observation time.

### 7.2.2 Two ways to justify progress on an interval

Let A and D be cumulative arrivals and departures, and take a window from s to t. An adaptive guarantee lower-bounds D(t) by the smaller of D(s) + Btilde(t−s) and the infimum of A(u) + B(t−u) for s ≤ u ≤ t. The first branch gives a service increment measured against the current departure count; the second lets a later arrival boundary explain why the increment could be lower. When both curves are the same, specify only B. A strict service curve supplies a particularly clear case: if the entire window is busy then it must give the promised increment, and otherwise a last empty boundary serves as the later reference. Use fluid units and consistent boundary limits before mapping the inequality to packets.

### 7.2.3 What survives composition and packetization

With equal branch curves, an initially empty system also has the ordinary origin-based curve: use s = 0 and note that the convolution already includes the u = 0 candidate. A FIFO adaptive rate-latency server offers a remaining delay bound of v + Q/r for traffic already in the queue at observation time, with Q measured in compatible units. One way to see it is to choose t−s = v + Q/r: the progress branch reaches at least A(s), and any later arrival anchor is already at least A(s). FIFO turns that aggregate milestone into a guarantee for the items present at s. For example, at r = 8 kbit/ms, v = 0.3 ms and Q = 12 kbit, the bound is 1.8 ms. When composing with a whole-packet output stage, a fragment of up to one maximum packet length can be hidden; on a positive-rate curve that loss can be represented by extra latency Lmax/r. Do not charge the same packet completion twice.

## 7.3 Contracts for actual packet events

A packet trace provides arrival time, departure time and packet length, not the exact continuous-time progress inside each packet. Work in this space when checking a measured or simulated scheduler and when the application's observable is completion of the whole packet.

### 7.3.1 Finish-time clock that uses early completions

Set F₀ = D₀ = 0. For arrival Aᵢ and length Lᵢ, compute Fᵢ = max(Aᵢ, min(Dᵢ₋₁, Fᵢ₋₁)) + Lᵢ/r; require Dᵢ ≤ Fᵢ + v. The previous actual departure only lowers, never raises, the reference. An ordinary guaranteed-rate clock instead carries its own previous finish-time reference without that early-departure correction.

Take two 4-kbit packets arriving at time 0, r = 2 kbit/ms and v = 1 ms. If D₁ = 1 ms, then F₁ = 2 ms and F₂ = 3 ms; the second packet must finish by 4 ms. The ordinary clock would allow 5 ms for the second packet. The contract by itself is not an ordering guarantee; use FIFO explicitly when interpreting backlog as service ahead of a particular packet.

### 7.3.2 Cases a real scheduler can certify

A strict non-preemptive priority link of capacity C can be blocking a newly active high-priority flow with at most one lower-priority packet already on the wire. If the high-priority class has an isolated FIFO queue and lower-priority packets are bounded in size by M, a conservative choice for the high class is rate C and latency M/C. For C = 20 kbit/ms and M = 12 kbit, this contribution is 0.6 ms; serialization of the high packet itself is still part of Lᵢ/r. Treat shared hardware stalls, higher priority sub-classes and any pacing gate as separate assumptions, not as proof the 0.6 ms applies in an arbitrary router.

### 7.3.3 Proof road map for the fluid–packet bridge

The print theorem links a symmetric adaptive rate-latency bound on FIFO fluid output to the packet-scale bound, and goes back by factoring a whole-packet output into a fluid stage followed by a packetizer. In the forward direction, rewrite the adaptive inequality as alternatives for a window ending near the packet completion: either departures since the start give enough bits, or a later arrival anchor is the active constraint. Evaluate at cumulative packet boundaries; FIFO tells which prefix the departed bits represent. In the reverse direction, fill in a compatible fluid evolution between the whole-packet thresholds, using the clock bounds and a minimum-rate construction. A packetizer preserves the crossing time of each full-packet threshold, while changing the departure count at intermediate times. This detail is why one must not claim that the original stepped output is itself necessarily the same fluid curve.

## 7.4 Reading map for service guarantees

Start with Chapter 1 for strict curves and packetizers and Chapter 2 for guaranteed-rate clocks. Use the 2001 outline to locate the fluid/packet theorem; the revised online edition is useful for later non-FIFO developments but does not use the same section map. For a deployment contract also check the actual scheduler specification, including which timestamp means last-bit departure and how ties are ordered.

## 7.5 Check your understanding

**Q:** Two FIFO stages at 10 and 5 kbit/ms each have a 1 ms packet-scale latency, and maximum packet length is 4 kbit. What conservative tandem contract follows with store-and-forward between them?

**A:** Use the minimum rate, 5 kbit/ms, and latency at most 1 + 1 + 4/10 = 2.4 ms under the FIFO packetization composition assumptions. Only the intermediate packetizer contributes to the extra term: the external observer already uses final packet completion. Reversing the stage order leaves the rate unchanged but changes the conservative latency term to 4/5 ms.
