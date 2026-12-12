# 6. Delay and stability when queues combine flows

A router that keeps one shared FIFO avoids per-flow scheduling state, but a short aggregate queue today does not prove bounded delay for each flow tomorrow. Use flow envelopes, a precise server model and route structure together. This chapter retains the **2001 print** numbering. The [authors' web-edition revision history](https://leboudec.github.io/netcal/latex/netCalBook.pdf) says Chapter 6 was reorganized after the print conjecture on stability was refuted; later results below are marked accordingly.

## 6.1 What aggregation changes

An aggregate contains microflows that may join or leave at different output links. The aggregate can have a guaranteed service curve even when there is no explicit reservation or scheduler state for each microflow. A single FIFO makes service order inferable from the arrival order; blind multiplexing does not permit that inference. Before choosing a theorem, identify the guarantee you can actually enforce: queue order, minimum service over backlogged periods, per-hop fixed latency, or guaranteed per-flow rate.

## 6.2 Obtain a useful network-wide bound

At an isolated aggregate queue, sum the local input envelopes (not necessarily the original ingress envelopes). An aggregate arrival curve $b+rt$ against service $C[t-L]^+$, $C\ge r$, yields a fluid backlog bound $b+rL$ and delay bound $L+b/C$. For a tagged microflow whose data can be delayed by at most $w$, the volume leaving in any interval of length $t$ is no greater than what entered during an interval of length $t+w$. Thus $b_i+\rho_i t$ becomes $(b_i+\rho_iw)+\rho_i t$ as an output envelope. In a feed-forward network, calculate these updates in topological order. At a merge, blindly adding envelopes may be safe but pessimistic; it ignores dependencies between upstream bursts.

**Example.** Flows with local burst sizes 5 and 7 units and rates 1 and 2 units/tick meet a 6-unit/tick FIFO with $L=1$ tick. The aggregate bounds are 15 units and 3 ticks; the first flow leaves with a safe burst parameter of $5+1\times3=8$ units. Sending the original burst parameter 5 to a downstream analysis is not justified unless the flow has been reshaped or a sharper proof applies.

## 6.3 When local loads predict too little

A service dependency cycle exists when the burst bound needed at one node depends transitively on the bound it is supposed to prove. It can exist with fixed routes on which no individual packet revisits a node. Reuse the envelope analysis by collecting those dependencies instead of iterating them without an exit rule. A toy two-node comparison $x\le a+ky$, $y\le c+\ell x$ closes when $k\ell<1$: substitution gives $x\le(a+kc)/(1-k\ell)$. This illustrates the algebra only; every local inequality must be justified by the network model before the bound is usable.

### 6.3.1 A historical stability question and its resolution

Underload on every node is necessary for the usual bounded-backlog guarantees, with the equality case requiring care. It does not establish stability for all fixed-route FIFO networks with burst-constrained sources. The 2001 printing posed a conjecture here that was subsequently refuted; see [Andrews, *Instability of FIFO in Session-Oriented Networks*](https://www.nokia.com/bell-labs/publications-and-media/publications/instability-of-fifo-in-session-oriented-networks/) and the authors' revision history. An unstable network is one for which the admissible traffic can defeat a uniform backlog bound, not just one that occasionally queues packets. Also, failing to close a sufficient bound such as the toy inequality above is not evidence of instability.

### 6.3.2 The result for a directed ring

The directed-ring result exploits a single direction and bounded nonrevisiting routes, not FIFO in arbitrary cyclic topologies. The revised proof uses positive spare rate at every node, bounded ingress bursts, rate-latency guarantees and the finite link-rate assumptions stated there. Trace the work destined for a particular downstream node backwards through predecessor busy periods; a contribution not yet served must come from the unique predecessor or a local source. Positive spare rate limits how long that chain can support a large outstanding value. In engineering terms, check that every flow exits within one circuit and that the offered aggregate rates actually include all transit traffic. Adding a chord changes the dependency structure and invalidates a black-box use of the ring result.

## 6.4 Use FIFO order to infer tagged service

A bit of a tagged flow is not overtaken by cross traffic arriving later to a FIFO. This allows a family of per-flow service guarantees using a time offset $\theta$. In standard min-plus notation with $\delta_\theta$ the pure delay operator kernel, a FIFO candidate is $[\beta-\alpha_{\rm cross}\otimes\delta_\theta]^+\wedge\delta_\theta$, with the FIFO theorem's curve and offset admissibility conditions. In words: start with aggregate service, deduct the cross traffic that could be ahead of the tagged data, and promise no progress before the chosen offset. Do not apply this to a switch that can reorder within an aggregate. If the service guarantee is strict and arbitration is unknown, blind subtraction $[\beta-\alpha_{\rm cross}]^+$ gives a fallback when it is nondecreasing. For a strict 10-unit/tick server and a cross-flow cap of $4+2t$ units for $t>0$, the fallback is $8[t-0.5]^+$; for an ordinary (not strict) aggregate curve, the blind fallback is not generally justified.

## 6.5 Homogeneous constant-rate cell networks

Fixed-size cells, equal-rate links, integer transmission/propagation times, and FIFO give more structure than a generic collection of service curves. At a merge, one input link delivering at one cell/tick cannot alone account for more than one cell/tick of the outgoing work; queuing is caused by competing inputs. Count actual route intersections at different incoming links rather than charging a new burst for every hop of a common path.

### 6.5.1 Bounds from explicit cell spacing

Let a flow's route-interference number $I$ count merges with other flows that arrive on different links onto a common outgoing link, counting separated re-merges again. Under the theorem's source-spacing condition of at least $I+1$ ticks between a flow's cells, its total **queuing** delay is bounded by $I$ ticks. Under the same homogeneous model the queue-backlog bound at a merge is $N-\max_i N_i$, where $N_i$ flows enter on input $i$ and $N=\sum_iN_i$. The physical transmission and propagation times are separate from the queuing delay. Example: with input flow counts 2 and 3, the merge bound is 2 queued cells. A tagged route with two interference units needs a spacing of at least 3 ticks to invoke the result. A rate cap expressed only as a long-run average does not enforce that spacing.

### 6.5.2 Why the interference charge stays finite

At a merge, exclude the tagged cell's own incoming link from the charge for queue growth during a busy period, using its matched one-cell-per-tick rate. Chain preceding cells through common route segments to account for waiting upstream; two cells that share a segment cannot reverse order on it. Use that order and disjointness of the charged intervals to avoid counting the same cell/common-segment interference twice. Induction on chain finishing time, together with the strong ingress spacing, rules out two separately charged cells of the same flow for one interference unit. The resulting per-route count covers the waiting; reusable upstream burst allowances are not charged at every hop. A different cell size, variable-rate links or priority reordering breaks one of these arguments, not just a numerical coefficient.

## 6.6 Follow the results by assumption

Read the [revised authors' text](https://leboudec.github.io/netcal/) to see the separation among generic aggregate scheduling, a special stable topology, and the strong homogeneous cell result. For a new network, start with how each guarantee is enforced and what a route can share. Only then compare which theorem can be used; take neither a large conservative bound nor an empirical low queue depth as proof of how all traces behave.

## 6.7 Check your reasoning

**Q:** The same two flows merge once and remain together across four links. Is that four charged interference units in the cell theorem? **A:** No, one unit for that pair on the common segment. If they split and rejoin from different inputs, count another.

**Q:** A work-conserving FIFO's measured utilization is 40%. Does that confirm a finite worst-case delay? **A:** No. You need a source burst contract, a service bound, a fixed routing/interaction model, and a proof that closes for it; measurement alone does not provide any of those contracts.

**Q:** Why is a finite bound for some switch graphs still valuable if FIFO is not universally stable? **A:** Designs choose topology, routing, policing and link rates. A restricted theorem tells you exactly which choices make the claim defensible.
