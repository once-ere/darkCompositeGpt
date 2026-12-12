# Local screening counterterms for a transfer-only Pauli vertex

## A specified off-shell substitution

<!-- CLAIMS: C-001 -->
Use four-dimensional Euclidean momenta and Dirac matrices satisfying $\{\gamma_\mu,\gamma_\nu\}=2\delta_{\mu\nu}I_4$. Define $\slashed P=\sum_\mu\gamma_\mu P_\mu$ and the massive free line $S(P)=(m-i\slashed P)/(P^2+m^2)$, with $m>0$. Set $s=Q^2$ for the external transfer $Q$. Let $f(s)=NF_2(-s)$ be the on-shell Pauli form factor from the prescribed positive transverse spectral exchange, normalized by the number $N$ of Dirac components. In this diagnostic, use $c(s)=f(s)/(2mN)$ in the Euclidean vertex $i\gamma_\mu+\tfrac12c(s)[\gamma_\mu,\slashed Q]$ at every internal fermion momentum. The commutator is transverse because its contraction with $Q_\mu$ is proportional to $[\slashed Q,\slashed Q]$. This choice defines a transfer-only off-shell extension for the test (DS-B86, DS-B87, DS-B99r, DS-B99u).

<!-- CLAIMS: C-002 -->
The explicit spectral formula for the prescribed $f$ is
$f(s)=\frac{m^2}{4\pi^2}\int d\mu(\nu)\int_0^1(1-u)\,du\int_0^1[\eta+s t(1-t)]^{-1}dt$,
where $\nu$ is the internal photon mass squared, $\eta=m^2+\nu(1-u)/u^2$, and $d\mu$ has an atom at zero and a positive cut above $4m^2$. It is a finite measure. Since $\eta\ge m^2$, differentiation under the integral is valid for any fixed finite derivative order. For every integer $j\ge0$, $(-1)^j f^{(j)}(s)>0$ at $s\ge0$, by differentiating the reciprocal. In particular $f$ is strictly convex and has no finite polynomial representation (DS-B99q, DS-B99r, DS-B99u).

## Screening interference and its logarithm

<!-- CLAIMS: C-003 -->
Take $Q_1=0$ and use the transverse trace of $S(P+Q)\Gamma_1(Q)S(P)\Gamma_1(-Q)$. To first order in $c(s)$, the change of the trace has numerator $-8m c(s)s$ over $(P^2+m^2)((P+Q)^2+m^2)$. The sign here is the trace convention, with the overall polarization sign left out. With $d=m^2+x(1-x)s$ for $x\in[0,1]$, combine the denominators and integrate in the shifted momentum. Use a sharp radial cutoff $\Lambda$ or subtract the denominator with $d+\Lambda^2$ in the same centered integral. Their radial factors after extracting $1/(16\pi^2)$ are $R_\Lambda(d)=\log(1+\Lambda^2/d)-\Lambda^2/(\Lambda^2+d)$ and $R_\Lambda(d)=\log(1+\Lambda^2/d)$ respectively. Multiply the first-order transverse trace change by $N/s$ to define $\mathcal H_\Lambda(s)$. It equals $-f(s)/(4\pi^2)$ times $\int_0^1R_\Lambda(d)\,dx$. At fixed $s$ the coefficient of $\log(\Lambda^2/m^2)$ is $-f(s)/(4\pi^2)$ for both regulators (DS-B87, DS-B99u).

<!-- CLAIMS: C-004 -->
Local gauge-invariant and rotationally invariant quadratic counterterms with finitely many derivatives have tensor form $(s\delta_{\mu\nu}-Q_\mu Q_\nu)p(s)$ for a polynomial $p$. They therefore add a polynomial in $s$ to the transverse trace divided by $s$. Fix a degree $d_0$ and allow its coefficients to depend on $\Lambda$. If they canceled the divergent trace at all transfers, evaluating at $d_0+1$ distinct transfers and dividing by $\log(\Lambda^2/m^2)$ would fix the limits of the coefficients by polynomial interpolation. At every other transfer that limiting polynomial would have to equal $f(s)/(4\pi^2)$. The strict nonzero derivatives of arbitrarily high order make this impossible. For a concrete matching, continue $\mathcal H_\Lambda$ smoothly to zero and replace it by $\mathcal H_\Lambda(s)-\mathcal H_\Lambda(0)-s\mathcal H_\Lambda^\prime(0)$. The remaining logarithmic coefficient is (DS-B99r, DS-B99u).

<!-- CLAIMS: C-005 -->
$$
 L(s)=-\frac{f(s)-f(0)-s f'(0)}{4\pi^2}.
$$

<!-- CLAIMS: C-006 -->
Strict convexity makes $L(s)<0$ at each $s>0$. This establishes a nonlocal divergence in the specified first-order trace calculation with the transfer-only substitution. Its proof uses the same Pauli form at all internal momenta. The off-shell exchange with separate incoming and outgoing momentum dependence and the matching self-energy insertions are separate contributions to the conserving polarization (DS-B99s, DS-B99t, DS-B99u).

## Numerical check

<!-- CLAIMS: C-007 -->
For $m^2=1/4$ and transverse inverse slope $c_T=0.01$, the spectral calculation gives $f(0)\simeq1.27922664$ and $f'(0)\simeq-0.84595062$. At $s=1,4,16$, the residual logarithmic coefficients are approximately $-0.00930886$, $-0.06390391$, and $-0.31468546$. Rust and Wolfram both evaluate the spectral derivative and compare it with the log-cutoff slopes between $\Lambda=128$ and $256$ computed after the two subtractions. The two regulator slopes agree with the limiting coefficient within $3\cdot10^{-7}$ at those three transfers (DS-B99q, DS-B99r, DS-B99u).

<!-- CLAIMS: C-008 -->
![Residual logarithmic slopes after subtracting the value and first derivative of the transverse trace coefficient (DS-B99u).](sl2_pauli_screening_counterterm_figure.pdf)
