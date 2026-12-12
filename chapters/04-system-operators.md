# 4. Operators, feedback, and system equations

Curve algebra describes a pair of signals. Operator algebra describes how a device maps an entire signal to another and what happens when devices are arranged in series or feedback. Group model properties separately: a mapping may obey causality without being linear, and a shift-invariant mapping may still depend on future values.

## 4.1 Transformations acting on complete signals

In this chapter, use ordinary pointwise ≤ whenever an inequality compares two real-valued signals. Min-plus literature sometimes uses its own algebraic order; deriving a bound in one order and stating it in the opposite order is easy if the convention is left implicit.

### 4.1.1 Treat many flows as a vector of curves

Use a tuple (x₁,x₂,…,xₙ) when several ports or traffic classes interact. Compare two tuples coordinate by coordinate. A matrix of min-plus kernels acts by taking the pointwise minimum over input coordinates after convolving each input with its kernel. A +∞ kernel can represent an absent term in that minimum. This notation represents simultaneous constraints; it does not mean the link is routing a real packet along whichever path minimizes the model.

### 4.1.2 Distinguish a time-series map from a scalar formula

An operator H assigns a signal Hx to an input signal x. The expression Hx(t) is one sample of the result. Write J∘H for applying H first and J next. Two operators can agree on selected test inputs but differ in general. Derive properties on the signal space before relying on equivalent-looking input/output plots.

### 4.1.3 A small set of useful building blocks

A pointwise cap C(x)(t)=min(x(t),c(t)) models clipping to a fixed ceiling. A delay D for sampled signals with declared zero prehistory sets D(x)(t)=x(t−1). Convolution with a fixed kernel is another operator, capable of modeling a family of service constraints. A cap and a delay can fail to commute: shifting a capped signal also shifts which ceiling applied, while capping a delayed signal applies the current ceiling.

### 4.1.4 Moving an operator through an ordered limit

Check whether an operator preserves a pointwise infimum of descending approximations or a pointwise supremum of increasing ones. These are distinct continuity properties. For example, at time zero define Hx(0)=1 if x(0)>0 and 0 otherwise. For xₙ(0)=1/n, Hxₙ(0) stays 1 although H applied to the pointwise limit returns 0. Such a discontinuity can foil a proof that an iteration limit satisfies the original equation. The relevant limit condition is on the function space and direction used by the proof, not just ordinary smoothness in time.

### 4.1.5 Preserving the order of inputs

Isotonicity means x≤y implies Hx≤Hy. A fixed upper cap is isotone because min(·,c) preserves order. As a diagnostic, copy an input and increase a single coordinate where the space permits; an output decrease disproves isotonicity. When the property really holds, uncertain inputs between lower and upper envelopes can be bracketed by running just those two envelopes through the model.

### 4.1.6 Superposition in the chosen algebra

A min-plus linear map preserves pointwise minimum and min-plus scalar multiplication, that is, a common additive shift of the signal. Convolution by a fixed kernel does so on a compatible extended-valued domain. A fixed cap preserves minimum but fails the shift test: at a sample take x=2, ceiling c=3 and shift +2. C(x+2)=3 but C(x)+2=4. Avoid inferring full min-plus linearity from the choice property alone.

### 4.1.7 Prefix agreement and causality

If two inputs match through t, a causal operator gives identical outputs through t. An averaging filter using the current and preceding samples can satisfy this property, while a centered average with a future sample fails it. A convolution restricted to 0≤s≤t needs only the input prefix. Causality permits same-time dependency, so a causal operator in feedback need not yield an explicit recurrence; strict delay or another solvability argument may still be needed.

### 4.1.8 Time shifts and boundary conditions

A shift-invariant operator commutes with the chosen time shift. Applying the same lag everywhere is compatible, provided both the operator and the shift use consistent prehistory. A fixed ceiling of 4 in the morning and 9 after noon is not shift invariant: translating the arrivals across noon changes the available cap, not merely the timestamps. For finite arrays, do not infer loss of shift invariance from an artifact of inconsistent padding.

### 4.1.9 Operations that settle after one pass

Idempotence means H∘H=H. Applying the same pointwise cap twice does not tighten it. Likewise, convolution by a subadditive kernel normalized to zero at zero is idempotent because the twofold kernel convolution equals the kernel. The useful design question is whether repeated passes are needed to enforce a policy. Change the kernel, initial state, or scheduling discipline and the conclusion may change.

## 4.2 Close an operator under iteration

For a min-style closure, collect the best bound across zero, one, two, and further applications: H* a = inf over k≥0 of Hᵏa, with H⁰ the identity. The original input remains one candidate. For example, on one scalar in [0,+∞], H(x)=max(x−2,0) applied to a=5 produces 5,3,1,0,0,…, so the closure is 0. A finite iterate is only an approximation unless it stabilizes or you can bound the omitted terms. Distributing H over the infimum is an extra condition, not a consequence of monotonicity alone.

## 4.3 Solve a feedback equation in signal space

Consider x = a ∧ Hx, where ∧ is pointwise min. The signal must respect both the external ceiling and the feedback ceiling. This is useful for closed constraints such as a shared credit budget or a buffer rule that limits admissible throughput. This toy equation uses min; reversing the inequality or choosing max changes which extremum is appropriate.

### 4.3.1 A sufficient fixed-point argument

If H preserves the needed infimum, H(H*a) is the infimum of all positive iterates, so taking min with a gives H*a again. Any feasible x with x≤a and x≤Hx lies below every Hᵏa: apply isotonicity to the previous bound and use x≤Hx. It follows that H*a is the greatest feasible (and greatest fixed) signal under these assumptions. On a complete lattice, alternative methods can establish fixed points without the same continuity premise; this particular closure proof uses it.

### 4.3.2 Apply the same idea to coupled caps

Let x≤9, y≤4, x≤y+2, and y≤x+1. Start at (9,4); one parallel update using the current other coordinate yields (6,4), and a second leaves it unchanged. Both bounds are now jointly achievable as modeled: 6≤4+2 and 4≤6+1. Because each update is order-preserving and starts at coordinatewise upper bounds, any feasible pair lies below the computed pair. With more ports and cyclic dependencies, distinguish convergence of these mathematical bounds from physical settling time.

## 4.4 Resolve feedback by progressing through time

If the right side uses only earlier values of the unknown, start with declared prehistory and evaluate one time step at a time. For example, x(0)=0 and x(t)=min(a(t),x(t−1)+2) yield [0,2,4,5] for a=[0,7,8,5]. The finite example assumes a nondecreasing cap; the same recurrence could produce nonmonotone x for different inputs, which may violate a cumulative-flow model. If a feedback path uses x(t) on the right, instead solve the simultaneous constraint at t or show how to refactor it into a strict-delay model.

## 4.5 What to check before choosing a method

Use a space closure when you need a global extremal solution and can justify the infimum step. Use temporal recursion when the system has known prehistory and each step depends only on earlier values. Check whether what you computed is an actual output history, the greatest feasible bound, or a guarantee satisfied by many histories.

**Question:** Does x(t)=min(5,x(t)) select an output? **Answer:** No. Every x(t)≤5 is a fixed point. Causal dependence on present data alone does not resolve the ambiguity. An extremal convention picks 5; a physically meaningful device may need an independent state or initialization rule.

**Question:** Why check a proposed fixed point after iterating? **Answer:** Iterates may converge to a limit that the operator itself maps elsewhere, as the threshold example shows. A small residual is a diagnostic, not a substitute for the appropriate continuity or finite stabilization argument.
