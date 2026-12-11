# Coupled measure and coframe marginal in SL2

## What the coupled measure measures

<!-- CLAIMS: C-001 -->
A **coframe** is a basis of one-forms $e^a=e^a{}_\mu\,dx^\mu$ mapping coordinate components to a local Lorentz frame. Its metric is $g_{\mu\nu}=\sum_{a,b}\eta_{ab}e^a{}_\mu e^b{}_\nu$ with $\eta=\operatorname{diag}(1,-1,-1,-1)$. Let $E$ denote the whole lattice array of coframes, and $U$ the whole array of links, the matrices that transport between adjacent frames. A **coupled measure** is a measure on the joint configurations $(E,U)$. It specifies the weights needed to compute expectations of functions of both arrays (DS-G97s, DS-G97w).

<!-- CLAIMS: C-002 -->
For the positively damped SL2 lattice, take a reference probability $\mathbb P(dE,dU)=\mathbb P_E(dE)\mathbb P(dU\mid E)$. The conditional factor is the probability for the links at a specified coframe array. It can be independent of $E$, as it is in the time-gauge product law used for the all-link refinement. Let $S(E,U)$ be the real lattice action, and $Z=\int e^{iS(E,U)}\,\mathbb P(dE,dU)$ the complex normalizing integral. When $Z\ne0$, the normalized coupled measure is
$$
 d\mu(E,U)=\frac{e^{iS(E,U)}}{Z}\,\mathbb P(dE,dU).
$$
Its total mass is one, and its weights can be complex. The plaquette curvature in $S$ is a function of the links and its contractions depend on the coframes. The joint weight can therefore induce geometry–connection correlations even when the reference law factorizes. For example, a correlation between a local volume and a loop transport observable is evaluated against this joint weight (DS-G97s, DS-G97w).

## The coframe marginal

<!-- CLAIMS: C-003 -->
The **coframe marginal** is the measure obtained by retaining the coframe array and integrating out the entire link array. For a set $A$ of coframe arrays, its value is $\mu_E(A)=\mu(\{(E,U):E\in A\})$. Consequently a geometric observable $O(E)$ has the same expectation under $\mu_E$ as under the coupled measure. Define the conditional phase integral $F(E)=\int e^{iS(E,U)}\mathbb P(dU\mid E)$. Then
$$
 d\mu_E(E)=\frac{F(E)}{Z}\,\mathbb P_E(dE),\qquad
 Z=\int F(E)\,\mathbb P_E(dE).
$$
The ratio $F(E)/Z$ is the link-induced change of weight for a coframe array. This is how integration over the connection can change the distribution of metric, volume, and other geometric observables. The marginal describes coframe observables, and the full coupled measure is required for mixed observables involving the links (DS-G97s, DS-G97t, DS-G97w).

## An example with two coframes and two link values

<!-- CLAIMS: C-004 -->
Let the two coframes have spatial scales $1$ and $2$ and unit time scale, so the corresponding metric entries $g_{11}$ are $-1$ and $-4$. Give the two coframes equal reference probability. Independently choose the link label $L=+1$ or $L=-1$ with equal probability. Take action zero for either link with the first coframe, and $L\pi/3$ with the second coframe. Then the two conditional phase integrals are $1$ and $1/2$, and $Z=3/4$. The coframe marginal assigns weights $2/3$ and $1/3$. The expected spatial metric entry becomes $-2$, compared with $-5/2$ under the reference law. This example isolates how integrating out the links changes a geometric expectation (DS-G97w).

<!-- CLAIMS: C-005 -->
Let $I_B$ indicate the second coframe. The connected mixed expectation, defined by $\langle I_BL\rangle-\langle I_B\rangle\langle L\rangle$ under $\mu$, is $2i\sqrt{3}/9$. Reversing the sign of the action exchanges the two link weights in the second sector. It leaves the coframe marginal unchanged and reverses this connected expectation. The coupled measure therefore records information that has been integrated out of the marginal (DS-G97w).

## Why the distinction matters in the SL2 continuum

<!-- CLAIMS: C-006 -->
In the scaled all-link limit, the coframe marginal approaches its reference law in total variation. Here total variation comparison means that the absolute difference between the complex and reference expectations tends to zero uniformly over geometric observables of absolute value at most one, even if an observable depends on the whole array. At each lattice spacing this comparison uses the reference law on that same lattice. Thus the phase limit in that prescription leaves the distribution of geometry prescribed by the input coframe law, while the real action under the reference law converges to a Gaussian random variable. The normalized phase integral converges to that Gaussian characteristic function at argument one. The total variation of the unscaled plaquette holonomy marginal tends to zero on every compact set. Control of the coframe marginal alone cannot establish a continuum coupled measure (DS-G97s, DS-G97t).

<!-- CLAIMS: C-007 -->
In the auxiliary contorsion contour, the Gaussian is normalized separately at each coframe before averaging over the coframe law. This fixes the coframe marginal to the prescribed law at zero source. With a real source present, integration of contorsion supplies a coframe-dependent phase functional. This is a precise example of a normalization choice determining which coframe weights are retained in the joint construction (DS-G97v).
