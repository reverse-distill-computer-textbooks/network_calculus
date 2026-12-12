# 2. From service curves to network reservations

A queueing bound is only as strong as the scheduler promise and traffic contract behind it. This chapter connects those mathematical contracts to reservation signaling, admission decisions, and class-based forwarding. The 2001 print organization is retained; later online additions and present-day deployment choices should not be attributed to the first printing.

## 2.1 Weighted sharing and guaranteed rates

Translate a scheduler into a service lower bound before deploying it to meet deadlines. The fluid scheduler is a helpful reference; the packet implementation has finite, indivisible work.

### 2.1.1 A queue disciplines the order of work

FIFO orders by arrival time; strict priority orders by class first; weighted fairness shares service across backlogged classes. A burst in FIFO can make a small urgent packet wait behind bulk traffic. Strict priority may fix that but starve the bulk class unless high-priority traffic is bounded. Choose a discipline based on which guarantee the application actually needs.

### 2.1.2 GPS versus fair queuing at packet boundaries

Generalized Processor Sharing (GPS) divides instantaneous capacity among backlogged flows in proportion to their weights. Packetized GPS orders real packet transmissions using virtual finish tags from a fluid reference. On a 12 Mbit/s link two continuously active flows with weights 1 and 2 are promised baseline GPS shares 4 and 8. A packet scheduler can't preempt an in-flight packet, so account for a packet serialization discrepancy before turning those shares into latency guarantees.

### 2.1.3 Testing a guaranteed-rate claim

A fixed-rate virtual finish clock can be defined by F_i=max(a_i,F_{i−1})+L_i/R. A guaranteed-rate node bounds actual departures relative to this reference and a scheduler error term under its assumptions. At rate 2 with arrivals at 0 and 1 and lengths 4 and 2, virtual finishes are 2 and 3. A bound of 0.5 on scheduler error admits departures by 2.5 and 3.5. Comparing measured throughput to R does not test this per-packet timing contract.

## 2.2 Reservations per flow in Integrated Services

Integrated Services (IntServ) aims to reserve per-flow service rather than hoping that best effort meets deadlines. The model is useful when controlled-domain admission is possible and per-flow state can be maintained.

### 2.2.1 A guaranteed service is conditional

The sender describes the traffic it intends to emit and requests a service level. The network supplies a calculated delay bound if the description is respected and reservation/path assumptions hold. This is not a promise against arbitrary outages. A flow that sends twice its agreed burst can lose the very guarantee it intended to rely on.

### 2.2.2 Router duties: classify, police, and schedule

Classify packets, police traffic at trust boundaries, allocate scheduler resources, and advertise error parameters as needed. A router with enough aggregate bandwidth may still reject a new reservation on buffer or timing grounds. The setup decision must correspond to the forwarding configuration that actually runs.

### 2.2.3 RSVP and reservation state

The Resource ReSerVation Protocol (RSVP) exchanges path and reservation information, commonly with PATH traveling downstream and RESV returning upstream toward the sender. Its state is soft and periodically refreshed; forwarding path changes matter. Use RSVP as signaling, not as proof that the data plane meets the contract. An admission or configuration failure at an intermediate hop cannot be papered over by a successful message exchange elsewhere.

### 2.2.4 Setting up a flow on a candidate path

Walk the route, combine device bounds, choose service parameters, and reject if any hop cannot meet the requested contract. For fluid rate–latency examples, a burst of 8 at sustained rate 1 and two reserved links with rates 4 and 2 and latencies 1 each imply a bound of 2+8/2=6. A five-time-unit target requires changing the route, reducing the burst, or increasing the bottleneck rate rather than adding capacity only at the faster hop.

### 2.2.5 Multicast and shared reservations

Before a branch, a shared reservation can carry one copy; afterwards each branch consumes its own resources. If one receiver requests a stronger bound, the combined upstream reservation may need to cover it, depending on reservation style and common path. Do not add all leaf rates indiscriminately or assume any branch automatically inherits the tightest leaf's contract.

### 2.2.6 Mapping reservations onto ATM

An ATM path carries fixed-size cells over virtual connections. Its traffic descriptors and service controls can be mapped to flow contracts, but header overhead and cellization change bandwidth and delay accounting. Compare units explicitly: payload bytes per second are not wire bytes per second. This is historical interworking material, not a recommendation to build new infrastructure on ATM.

## 2.3 Feasibility before acceptance

Schedulability asks whether *every* conforming workload can be served on time, not whether an easy test sample runs. Separate workload demand, execution rate, deadlines, and memory limits.

### 2.3.1 Serving the earliest absolute deadline

Earliest Deadline First (EDF) chooses the job with the smallest absolute deadline among those ready. In a single preemptible server abstraction, testing demand over windows detects infeasible bursts. Two simultaneous unit jobs with individual deadline 1 cannot both fit on a unit-rate server, even if the trace thereafter stays silent. Real packets are nonpreemptible, so test blocking from a packet already in flight as well.

### 2.3.2 Deadlines built from service requirements

Service Curve Earliest Deadline (SCED) labels units of work with deadline constraints induced by each flow's desired service curve and then orders work by those labels. A rate alone would miss the startup slack encoded by a rate–latency request. Map requested service to deadlines in the same time/volume convention, and compare the aggregate demand to supply. Sums of nominal link fractions are not sufficient for arbitrary service-curve shapes.

### 2.3.3 Memory is a separate feasibility constraint

A schedule may satisfy departure deadlines and still exhibit a buffer peak beyond the router's storage. With three admitted bursts of 12 KiB and no departure during the initial instant, transit memory must hold 36 KiB regardless of later link speed. Count drop thresholds and packet storage policy consistently when translating an ideal backlog budget into real memory sizing.

## 2.4 Class-level guarantees in Differentiated Services

Aggregates scale better than per-flow state but hide detail. Reestablish edge contracts and resource bounds before claiming strict delay for all packets in a class.

### 2.4.1 What a class marking does and does not say

Different markings let routers select forwarding behavior. The mark alone neither reserves bandwidth nor constrains incoming bursts. Use policing/shaping at the edge and documented per-hop behavior inside the zone; a class can be overloaded by too much individually conforming traffic.

### 2.4.2 Bounding a shared aggregate

Combine proven envelopes for inputs sharing the class and account for queues where their routes overlap. Multiple flows can align their bursts; adding rates but forgetting summed bursts gives an optimistic result. If flow identities are discarded by aggregation, preserve a separate argument for deriving a bound on a member flow where needed.

### 2.4.3 Getting an explicit network delay bound

Derive downstream burst limits from upstream delays, then apply hop bounds using the resulting envelopes. To see the amplification, a bucket (5,2) traversing a lossless element with delays in [0,3] can present a downstream burst cap of 5+2×3=11. In a topology with dependency cycles, such inequalities may need simultaneous analysis; a finite bound requires the relevant sufficient conditions, not simply summing isolated hop estimates from the original source descriptors.

### 2.4.4 Dampers and deliberate release times

A damper holds eligible work until a specified timing condition, narrowing jitter passed to the next hop. If arrival time after a stage is in [8,13], releasing at a common feasible offset 13 can trade as many as five units of early-arrival wait for a sharper output envelope. Device clocks, metadata, and timestamp semantics matter. A damper cannot advance a late packet, so use a proven bound as its reference rather than a mean delay.

## 2.5 Original review problems

**Q:** Two flows of weights 1 and 3 share an 8-unit fluid link. Why is a 2-unit guaranteed GPS share for the first flow compatible with it receiving all 8 at times? **A:** The reservation is a lower bound when the flow is backlogged; work conservation redistributes service not used by idle flows.

**Q:** A provider advertises a priority mark and you measured ten average microseconds. Can this be used as a worst-case service curve? **A:** No. Establish admitted traffic envelopes, scheduler behavior, and cross-traffic/blocking limits; then derive and validate a bound.

**Q:** Why can a multi-hop admission decision differ from a link's single-flow capacity check? **A:** It must include how other reservations affect service, path-wide serialization and latency, downstream burst changes, and each queue's own limits.
