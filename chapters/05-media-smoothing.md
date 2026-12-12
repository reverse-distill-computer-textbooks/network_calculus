# 5. Smoothing media without dropping data

A media player needs the right bytes by their decoding deadlines, not just a sufficiently high average throughput. This chapter turns sender pacing, network service, and playback buffering into a feasibility problem. It applies most directly when the encoder has a known finite trace and the transport offers deterministic guarantees.

## 5.1 Specify the stream and the clocks

Let $R(t)$ count the bytes the decoder would consume by media time $t$. At wall time $t$ the decoder consumes $R(t-D)$, where $D$ is startup delay. The encoder can see at most $R(t+d)$ bytes, where $d$ is look-ahead or the head start available by reading a recording. Let $X$ and $Y$ be the cumulative bytes sent and received. The playback buffer holds $Y(t)-R(t-D)$. Specify that all counters start empty and that $R(t)=0$ before the media starts. Use a single endpoint convention for jumps: comparing an arrival after a tick with playback before that tick can accidentally grant an extra full tick of slack.

## 5.2 Turn no loss into inequalities

For every $t$, impose $X(t)\le R(t+d)$ and $X(t)\le R(t-D)+B$, with $B$ the client buffer size. The latter is a robust overflow check: absent an upper delivery-time constraint, the network could deliver as soon as the sender transmits. Conversely, requiring $(X\otimes\beta)(t)\ge R(t-D)$ protects against underflow even at the guaranteed lower service $\beta$. A shaping curve $\sigma$ imposes $X(t)-X(s)\le\sigma(t-s)$ for $s\le t$. Each condition protects against a different failure; a network upgrade can address underflow without preventing overflow. For example, if 7 kB have arrived and the consumer has read 2 kB, a 4 kB receiver is already 1 kB short even with zero transmission delay.

## 5.3 Size startup, look-ahead and buffering

Let $G=\sigma\otimes\beta$ and $E=R\oslash R$, the worst increments of the media trace by interval length. In the chapter's lossless model, startup $D$, total timing freedom $D+d$, and buffer $B$ have respective lower requirements $h(R,G)$, $h(E,G)$ and $v(E,G)$, where $h$ and $v$ are the worst horizontal and vertical gaps. The known trace starts at a particular time, but its worst burst can occur anywhere. This is why a burst late in the recording can increase look-ahead needs without increasing the initial startup minimum. The feasibility proof compares the greatest pacing-compatible upper bound on sends with the least needed for deadlines.

For instance, take ideal transport and a 2-unit/tick shaper. A cumulative trace with a jump of 8 units at tick 10 satisfies the absolute capacity-from-start constraint at tick 10, but its 8-unit instantaneous burst still requires 4 ticks' worth of shaping time and a robust buffer budget. Test both the absolute trace and interval increments; looking only at a clip's average rate misses the distinction.

## 5.4 Choose an optimal send schedule

At feasible budgets the design is generally not unique. “Optimal” here means meeting the minimal playback, timing and memory requirements allowed by the model; it need not minimize encoder energy, peak occupancy on a particular run, or send-rate changes.

### 5.4.1 Earliest feasible schedule

First cap the sends by availability, client room, and the common start condition. Convolve this ceiling with $\sigma$ to enforce the increment limit. The result is the pointwise greatest admissible schedule, provided it clears the service-derived deadline floor. Use it when the encoder should prepare as much as allowed and cannot examine the entire future trace at runtime. Precomputed sizing from the complete trace and runtime availability of only $d$ look-ahead are compatible.

### 5.4.2 Latest feasible schedule

First compute the least amount that must have been sent to meet network deadlines. Close that lower bound under the shaping constraint using deconvolution by $\sigma$: an imminent deadline may force sends early because future capacity is limited. This schedule sends as little as possible at each time. Use it for a file whose future deadlines are known or precomputed; a live stream with no advance knowledge cannot generally evaluate the future supremum exactly. The time-reversal relation from Chapter 3 is a tool for computing that supremum using a convolution routine on finite arrays with explicitly chosen boundaries.

### 5.4.3 What else can meet the same budgets?

A candidate must remain between the extreme schedules **and** satisfy the increment constraint. Merely being between them does not control the slope: a sequence can switch from the lower to the upper curve in one tick and overshoot its rate budget. Use the feasible set to optimize a second objective like fewer bitrate changes. A constant weighted average of two feasible schedules is feasible in the fluid model, since all the defining increment and pointwise inequalities are linear. Whole-packet scheduling requires its own rounding and deadline check.

## 5.5 Provision a constant-rate sender

With pacing $\sigma(t)=rt$ and service $\beta(t)=C[t-L]^+$, composition gives $G(t)=\min(r,C)[t-L]^+$: no fluid is promised during latency $L$, then the slower rate dominates. At $r=5$, $C=8$ units/tick and $L=2$ ticks, a prerecorded batch of 15 units available at startup cannot be guaranteed to be received before tick 5, even if the receiver has ample capacity. Conversely, for a proposed deadline and memory budget, search for the smallest reservation rate that passes all trace checks; increasing $r$ past $C$ cannot improve this composed service. A pacing ceiling limits how fast one may send, not a requirement to send padding during gaps.

## 5.6 Compare greedy pacing with trace-aware planning

A greedy shaper starts from material that has become available and emits as soon as its pacing contract permits. It enforces the contract, but it does not explicitly coordinate an upcoming decoder burst with playback or optimize a receiver buffer. With a prerecorded clip, a trace-aware scheduler can start spreading a future burst before the nominal media timestamp. With live content and no look-ahead, use greedy pacing as a practical baseline and compute what startup and buffer capacity it actually requires rather than inheriting the optimum from an offline model.

## 5.7 Compare against separately equalizing delay

A staged design can allocate one margin to sender pacing and another to network variability. This is easier to build and debug, but a general sum of worst-case margins can cover extremes that cannot happen at the same time. There are special cases where the split loses nothing: for a constant-rate-paced flow with $r\le C$ over a rate-latency network, the composed service is exactly the original pacing line delayed by $L$. Integrated planning is most useful when the two worst-case terms do not align or the memory cap couples the stages.

## 5.8 Change the schedule between two network segments

An intermediate cache makes the backbone transmission $X_1$ a separate control from access transmission $X_2$. With $Y_1$ the backbone delivery, the cache must always satisfy $0\le Y_1-X_2\le M$. Client occupancy must separately stay in $[0,B]$. Moving data earlier into that cache can reduce pressure on the receiver only when the later segment and its pacing allow the cache to release it by the required deadline. Simply convolving the two service curves yields an end-to-end lower guarantee for passive forwarding, but it does not allocate storage between stages.

### 5.8.1 Joint delay and memory budgets

Check the access service and downstream shaping first: they alone can force a minimum buffer at the receiver. Then check whether the combined system has enough timing freedom and total memory across cache and client. There is no general trade of one byte of client space for one byte of cache. For example, if the access service guarantees nothing for the next three ticks and playback consumes two units per tick throughout that interval, at least six units must already be at the receiver if none can be guaranteed to arrive during the blackout. Extra upstream cache memory cannot substitute for those six units.

## 5.9 Where the smoothing model stops

The print chapter's closing references connect trace-driven video smoothing, buffer sizing and service guarantees. Use the chapter's deterministic model for deadline-sensitive provisioning, but treat adaptive bitrate, retransmissions, and the frame decoder's ability to skip data as distinct choices with different objective functions. See the [authors' revised web edition](https://leboudec.github.io/netcal/) for the corrected presentation; the headings here follow the 2001 print accession outline.

**Q:** Is $D=0$ possible if the first frame is empty? **A:** Maybe. Later bursts might satisfy the absolute startup condition but still violate the interval demand or client buffer constraints. Test all three budgets.

**Q:** Can I calculate a strict bound from a short trace with its last sample repeated? **A:** Only for the finite replay model that ends there. A future unmodeled burst invalidates the bound.
