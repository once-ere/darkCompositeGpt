# How a coupled measure gives a coframe marginal

## What is being averaged?

<!-- CLAIMS: C-001 -->
Imagine dividing spacetime into a lattice. At each site, an invertible matrix $e^a{}_\mu$ gives the components of a **coframe**. Its rows are the coefficients of four independent one-forms $e^a=\sum_\mu e^a{}_\mu dx^\mu$. It converts a coordinate displacement into components in a local Lorentz frame. The metric, which gives the squared interval, follows from $g_{\mu\nu}=\sum_{a,b}\eta_{ab}e^a{}_\mu e^b{}_\nu$, with $\eta=\operatorname{diag}(1,-1,-1,-1)$. The invariant volume element for a positively oriented coframe is $\det(e)\,d^4x$, where $d^4x$ is coordinate volume. Let $E$ stand for the entire collection of coframes (DS-G97s, DS-G97w).

<!-- CLAIMS: C-002 -->
A **link** transports spinor components between neighboring frames. In SL2 it is a matrix in $\mathrm{SL}(2,\mathbb C)$, the group of complex $2\times2$ matrices of determinant one. Let $U$ stand for the entire collection of links. The ordered product of links and inverse links around an elementary square is its **plaquette holonomy**, the result of transporting around that square. This enters the discrete curvature. The action uses both the curvature constructed from $U$ and the geometric coefficients from $E$ (DS-G97s, DS-G97w).

<!-- CLAIMS: C-003 -->
A **measure** assigns weights to sets of configurations and tells us how to average a function of them. A **coupled measure** is the measure for the complete configuration $(E,U)$. To average a function $B(E,U)$, multiply it by the corresponding weight and sum or integrate over both variables. For a probability law, the two arrays are independent when their joint measure is the product of their marginals. An action that depends jointly on coframes and links can create correlations even when the starting measure is a product (DS-G97s, DS-G97w).

## Marginalization by summing or integrating

<!-- CLAIMS: C-004 -->
Suppose there are finitely many coframe and link values, with joint probability $p(E,U)$. If we observe only the coframe, we add the probabilities of every link value that could have accompanied it. Thus $p_E(E)=\sum_U p(E,U)$. An observable $O(E)$ that uses only the coframe obeys
$$
 \sum_{E,U}O(E)p(E,U)=\sum_E O(E)p_E(E).
$$
For continuously varying fields, summation becomes integration. The measure on the retained variable is called the **marginal**. Formally, for any allowed set $A$ of coframes, the coframe marginal is $\mu_E(A)=\mu(\{(E,U):E\in A\})$. This definition also works for complex weights. The same coframe marginal can arise from different joint measures, so mixed observables involving $U$ need the joint measure itself (DS-G97w).

## Continuous example with positive weights

<!-- CLAIMS: C-005 -->
Let $X$ and $Y$ be real numbers that serve as simplified stand-ins for one geometry variable and one connection variable. Start from independent weights proportional to $\exp[-(2x^2+y^2)/2]$. Here $x$ and $y$ are possible values of $X$ and $Y$. After adding the coupling term $xy$ to the exponent's quadratic action, the joint density becomes
$$
 p(x,y)=\frac{1}{2\pi}\exp\left[-\frac{2x^2+2xy+y^2}{2}\right]
       =\frac{1}{2\pi}\exp\left[-\frac{x^2+(y+x)^2}{2}\right].
$$
Completing the square in $y$ separates the part that varies with geometry from the conditional connection distribution. The latter is a unit-variance Gaussian centered at $-x$. At each $x$, integrating the unnormalized factor $\exp[-(y+x)^2/2]$ over $y$ supplies the same factor $\sqrt{2\pi}$. The geometry marginal is therefore $p_X(x)=\exp(-x^2/2)/\sqrt{2\pi}$, a centered Gaussian with variance one. The reference geometry density was $\exp(-x^2)/\sqrt\pi$, with variance $1/2$. The coupling broadens the geometry distribution. The covariance of $X$ and $Y$, defined by $\mathbb E[XY]-\mathbb E[X]\mathbb E[Y]$, is $-1$. This mixed correlation is an additional property of the joint law (DS-G97x).

<!-- CLAIMS: C-006 -->
![A tilted joint Gaussian and the wider geometry marginal obtained by integrating over the vertical coordinate.](sl2_measure_tutorial_gaussian.pdf)

## Oscillatory example with complex weights

<!-- CLAIMS: C-007 -->
An ordinary positive-weight calculation can use the factor $\exp(-S_{\rm E})$ for a real Euclidean action $S_{\rm E}$. The Lorentzian calculation here uses the phase $\exp(iS)$ of a real action $S$, where $i^2=-1$. A phase has absolute value one. Phases can reinforce or cancel when added. For example, the two equal half-weights $\tfrac12 e^{i\pi/3}$ and $\tfrac12 e^{-i\pi/3}$ have real parts $1/4$ and opposite imaginary parts. Their sum is the real number $1/2$. The arrows in the figure show the addition in the complex plane (DS-G97w, DS-G97x).

<!-- CLAIMS: C-008 -->
![At one coframe value the two link contributions have opposite imaginary parts, reducing the total conditional weight.](sl2_measure_tutorial_phase.pdf)

<!-- CLAIMS: C-009 -->
Take two coframes with unit time scale and spatial scales $1$ and $2$. Their spatial metric components $g_{11}$ are $-1$ and $-4$. Give the coframes equal reference probability and allow two equally likely link values at either coframe. At spatial scale $1$ use zero action for both links, so their conditional phase average is $1$. At scale $2$ use opposite actions $\pm\pi/3$, so their conditional phase average is $1/2$. Multiplying by the original coframe probabilities gives unnormalized weights $1/2$ and $1/4$. Dividing by their sum $3/4$ gives the marginal weights $2/3$ and $1/3$. The average of $g_{11}$ changes from $-5/2$ under the reference law to $-2$ under the marginal. Real-time marginals can have complex weights. This example has real marginal weights because its phases come in conjugate pairs (DS-G97w, DS-G97x).

## Reading the SL2 formulas

<!-- CLAIMS: C-010 -->
At finite spacing, write $\mathbb P$ for the positive reference law on $(E,U)$ and $\mathbb P_E$ for its coframe marginal. The probability of the links at a specified coframe is $\mathbb P(dU\mid E)$. Let $F(E)$ be their conditional phase average, $F(E)=\int e^{iS(E,U)}\mathbb P(dU\mid E)$. Let $Z=\int F(E)\mathbb P_E(dE)$ be the sum or integral over the remaining coframes. When $Z\ne0$, the joint and marginal weights are
$$
 d\mu(E,U)=\frac{e^{iS(E,U)}}{Z}\,\mathbb P(dE,dU),\qquad
 d\mu_E(E)=\frac{F(E)}{Z}\,\mathbb P_E(dE).
$$
The coframe marginal is the place to inspect how the links reweight the geometry. The coupled measure is needed to inspect geometry–curvature correlations. Normalization requires the complex number $Z$, so cancellations matter for the existence and stability of both measures (DS-G97s, DS-G97w).

<!-- CLAIMS: C-011 -->
For lattice spacing $h$ and damping $\epsilon_h\to0$, consider the SL2 refinement with bare coupling $\kappa_h=\bar\kappa\epsilon_h^{-4}$ and fixed $\bar\kappa>0$. In this refinement, the coframe marginal tends to the prescribed coframe law on each lattice, uniformly in observables bounded by one in absolute value. In the same refinement, the total variation of the unscaled holonomy marginal tends to zero on every compact set. Total variation measures the size of a complex measure without cancellations. Thus one can control the geometry marginal while the link degrees of freedom still fail the compact-set control needed for a joint continuum with unscaled holonomies. At fixed bare coupling in the same damping prescription, $Z$ tends to zero and the normalized joint total variation is unbounded along the refinements where it is defined (DS-G97s, DS-G97t, DS-G97u).
