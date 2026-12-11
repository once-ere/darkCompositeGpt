# Removing the cutoff in the one-loop transverse Pauli contribution

## Model and trace

<!-- CLAIMS: C-001 -->
Use the fixed flat Euclidean, zero-density, residual Abelian calculation for one Dirac component of unit probe charge. Let $m>0$ be the fermion mass. For real Euclidean momenta $P$ and $Q$, use the dot product $P\cdot Q=\sum_{\mu=0}^3P_\mu Q_\mu$ and $P^2=P\cdot P$. Write $\gamma^\mu$ for Euclidean Dirac matrices with $\gamma^\mu\gamma^\rho+\gamma^\rho\gamma^\mu=2\delta^{\mu\rho}I_4$, where $\delta^{\mu\rho}$ is the Kronecker delta and $I_4$ the identity. Put $\slashed P=\sum_\mu P_\mu\gamma^\mu$, $i^2=-1$, and $S(P)=(mI_4-i\slashed P)/(P^2+m^2)$. Let $[X,Y]=XY-YX$ and let $c$ be a real Pauli coefficient of mass dimension $-1$. The one-probe vertex is $\Gamma_c^\mu(Q)=i\gamma^\mu+(c/2)[\gamma^\mu,\slashed Q]$. Its Ward contraction is $i\slashed Q$ for every $c$ (DS-B86, DS-B87).

<!-- CLAIMS: C-002 -->
Let $U=Q^2>0$, choose $Q_1=0$, and write $P'=P+Q$. Define $B_c(P,Q)=\operatorname{tr}[S(P')\Gamma_c^1(Q)S(P)\Gamma_c^1(-Q)]$, with $\operatorname{tr}$ the matrix trace. Its change from $c=0$ has the numerator
$$
4U\left[-2mc+c^2\left(m^2+2P_1^2+
 \frac{2(P'\cdot Q)(P\cdot Q)}{U}-P'\cdot P\right)\right]
$$
over the denominator $(P^2+m^2)(P'^2+m^2)$. The numerator keeps the interference between the minimal and Pauli vertices as well as the term quadratic in $c$. The loop calculation below integrates this difference with measure $d^4P/(2\pi)^4$. Its sign convention is the trace as defined, with no additional overall fermion loop sign (DS-B87).

## Radial regulator and local subtractions

<!-- CLAIMS: C-003 -->
Combine the denominators with a Feynman parameter $x\in[0,1]$, meaning that their reciprocal product is the integral in $x$ of the reciprocal square of their weighted sum. With $K=P+xQ$, $b=x(1-x)$ and $d=m^2+bU$, the new denominator is $(K^2+d)^2$. In four dimensions, the rotational average at fixed $K^2$ replaces each squared component by $K^2/4$. The quadratic loop-momentum part proportional to $2K_1^2+2(K\cdot Q)^2/U-K^2$ averages to zero. Terms odd in $K$ also average to zero. The remaining numerator is $4U(A-c^2bU)$, with $A=m^2c^2-2mc$ (DS-B87).

<!-- CLAIMS: C-004 -->
Define the regulators on the Feynman-parameterized integral in the centered momentum $K$. Introduce the mass scale $\Lambda>0$ in that integral. Use either the sharp cutoff $|K|\leq\Lambda$ or the smooth replacement $(K^2+d)^{-2}\mapsto (K^2+d)^{-2}-(K^2+d+\Lambda^2)^{-2}$ in this scalar integral. Denote the respective radial functions by $f_\Lambda(d)$ and $g_\Lambda(d)$. Integrating over the four-dimensional angles and radius, the loop factor in each case is the corresponding function divided by $16\pi^2$, with
$$
f_\Lambda(d)=\log(1+\Lambda^2/d)-\frac{\Lambda^2}{\Lambda^2+d},
\qquad
g_\Lambda(d)=\log(1+\Lambda^2/d).
$$
Let $H_\Lambda(U)$ be the regularized loop integral divided by $U$, extended continuously to zero. Both regulators give a logarithmic term in this form factor with coefficient $(A-c^2U/6)/(4\pi^2)$ multiplying $\log(\Lambda^2/m^2)$. For $c\ne0$ the coefficient contains a term linear in $U$. The corresponding transverse trace contains both orders $U$ and $U^2$ in its local logarithmic term (DS-B87).

<!-- CLAIMS: C-005 -->
Impose the two momentum-subtraction conditions $H_{\rm R}(0)=0$ and $H'_{\rm R}(0)=0$, where the prime denotes the derivative in $U$. At finite cutoff form $H_\Lambda(U)-H_\Lambda(0)-UH'_\Lambda(0)$. Both profiles then converge to the same function at each fixed $U\geq0$,
$$
H_{\rm R}(U)=\frac{1}{4\pi^2}\int_0^1
 \left[-(A-c^2bU)\log\!\left(1+\frac{bU}{m^2}\right)
        +\frac{AbU}{m^2}\right]dx .
$$
For either radial function $R_\Lambda=f_\Lambda$ or $R_\Lambda=g_\Lambda$, the subtracted integrand before the factor $1/(4\pi^2)$ is $(A-c^2bU)[R_\Lambda(d)-R_\Lambda(m^2)]-AbU R_\Lambda^\prime(m^2)$, where this last prime is the derivative in squared mass $d$. The difference between the cutoff kernel at $d$ and the kernel at $m^2$ converges uniformly in $x$ to $-\log(d/m^2)$. The derivative at $d=m^2$ tends to $-1/m^2$ in both cases. These limits justify taking $\Lambda\to\infty$ in the finite-interval parameter integral (DS-B87).

## Numerical and physical scope

<!-- CLAIMS: C-006 -->
For $m=3$, $c=1/4$, and $U=4$, the two finite-cutoff subtracted values at $\Lambda=128$ are $1.596270\times10^{-5}$ and $1.601413\times10^{-5}$ for the sharp and smooth profiles. The common continuum value is approximately $1.606561\times10^{-5}$. At the same mass and transfer with $c=1/8$ it is approximately $-2.540617\times10^{-5}$. The figure compares the cutoff dependence and the resulting finite form factors. The subtraction conditions define the finite part of this vacuum one-loop Pauli contribution only. It has the specified probe normalization and a prescribed $c$. The microscopic values of the transverse couplings, finite-density ordered response, and closed gap, screening and transverse vertex equations are NOT COMPUTED in this calculation (DS-B87).
