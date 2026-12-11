# Outcome of the SU(2,2) completion attempt

## Cutoff at the determinant-only background

<!-- CLAIMS: C-001 -->
Use $G=\mathrm{SU}(2,2)=\{S\in\mathrm{SL}(4,\mathbb C):S^\dagger J S=J\}$ for $J=\operatorname{diag}(1,1,-1,-1)$. This is a real Lie group of complex matrices. On the real auxiliary cycle of the Cartan cell write $F=\begin{pmatrix}B&u\\v^{\mathsf T}&t\end{pmatrix}$. At fixed coframe and isotropic curvature the action is $\alpha[2A((\operatorname{tr}F)^2-\operatorname{tr}(F^2))+24\det F]$ for $\alpha>0$ and real mixed coefficient $A$. For $A>0$ the positive Gaussian regulator $e^{-\epsilon\|F\|^2}$ gives a compact-test marginal in $B$ after subtracting its logarithmic residue times $\ln[\alpha/(2\epsilon)]$. The residue is the limit of the regulated pairing divided by that logarithm. The proof uses the rank strata of $C=4AI_3+24\operatorname{adj}B$ subject to $d=4A\operatorname{tr}B+24\det B=0$ (DS-G99y, DS-G99z).

<!-- CLAIMS: C-002 -->
Write the background two-form before the auxiliary term as $\chi e^a\wedge e^b$ with coframe one-forms $e^a$ and real isotropic offset $\chi$. The mixed coefficient is $A=\beta+2\kappa\chi$ from the cross term with the auxiliary sign $\kappa=\pm1$ and explicit mixed coefficient $\beta$. If the curvature domain includes $\chi=-\beta/(2\kappa)$, the mixed coefficient cancels (DS-G99t). Set $A=0$ before taking $\epsilon\to0^+$. With $\alpha=1$, $d=24\det B$ and $C=24\operatorname{adj}B$. Near a rank-two $B$ the scalar coordinate $d$ is regular. If $b_1,b_2$ are its positive hard singular values, the hard singular value of $C$ is $24 b_1 b_2$ and the two soft values are $|d|/b_1$ and $|d|/b_2$. The diagonal witness $B=\operatorname{diag}(1,1,z)$ has $d=24 z$ and $C=\operatorname{diag}(24z,24z,24)$. The two soft denominators collapse along the same constraint, giving an inverse quadratic factor in the one normal direction (DS-G97a).

<!-- CLAIMS: C-003 -->
After the $t,u,v$ Gaussian integrations, divide the original marginal by $(2\pi)^4$. The resulting density is
$$
\frac{\rho_\epsilon(d)e^{-\epsilon\|B\|^2}}
{\sqrt{\det(C^{\mathsf T}C+4\epsilon^2 I)}} .
$$ The phase of the remaining block is zero because its quadratic term is proportional to $A$. Divide out the bounded hard factor at the witness and use the mass-one Gaussian $\rho_\epsilon(d)=e^{-d^2/(4\epsilon)}/(2\sqrt{\pi\epsilon})$. Then
$$
\epsilon^{3/2}\int_{\mathbb R}
   \frac{\rho_\epsilon(d)}{d^2+4\epsilon^2}\,dd
   =\frac{\sqrt\pi}{4} e^\epsilon\operatorname{erfc}(\sqrt{\epsilon})
   \longrightarrow \frac{\sqrt\pi}{4}.
$$
The change $d=2\epsilon\tan\theta$ reduces this to a bounded angular integral, and dominated convergence gives the limit. The same power follows for nonnegative compact tests positive at the witness by scaling $d=\epsilon x$ while the two hard singular values of $B$ stay between positive constants. The $A>0$ logarithmic subtraction therefore fails at this background. An enlarged renormalization prescription that works jointly for arbitrary gauge curvature and dynamical coframes is NOT COMPUTED (DS-G97a).

## Frequency cutoff and transverse vertex

<!-- CLAIMS: C-004 -->
Let $Q=(\nu_m,0,0,q)$ be the Euclidean momentum transfer, with boson frequency $\nu_m=2\pi m T$, temperature $T>0$, and $q>0$. A longitudinal Ward relation fixes $Q_\mu\Gamma^\mu$ for a specified propagator and charge matrix. Adding $\delta\Gamma^\mu=(0,\lambda e^{-(\nu_m/\Lambda_T)^2},0,0)$ times a fixed matrix leaves that contraction invariant for any real $\lambda$ and positive $\Lambda_T$. This is tested by exact contraction. The general transverse freedom in a Ward-constrained vertex is also present in the Abelian Ward analysis of Ball and Chiu, Phys. Rev. D 22 (1980), p. 2542 (DS-B77). [Ball and Chiu](https://doi.org/10.1103/PhysRevD.22.2542).

<!-- CLAIMS: C-005 -->
To separate this freedom from a frequency regulator, use a dimensionless scalar benchmark with energy $E>0$, fermionic frequencies $\omega_n=(2n+1)\pi T$, and $g_n=1/(\omega_n^2+E^2)$. Its ring is $K(m)=T\sum_{n\in\mathbb Z}g_n g_{n+m}$. Partial fractions at the two poles $\pm E$ and the fermionic occupation identity give, for $m\ne0$,
$$
K(m)=\frac{\tanh[E/(2T)]}{E(\nu_m^2+4E^2)}.
$$
For the symmetric window $-N\le n<N$ with $N\ge 2|m|$, the omitted sum is bounded by $8T/[3(2\pi T)^4(N-1/2)^3]$. This uses $|\omega_{n+m}|\ge|\omega_n|/2$ on the omitted terms and the integral bound on the fourth-power series (DS-B77).

<!-- CLAIMS: C-006 -->
For the displayed transverse component take the multiplicative vertex factor $1+\lambda e^{-(\nu_m/\Lambda_T)^2}$. With inverse bare screening set to one, the two-insertion screened response is $[1+K(m)(1+\lambda e^{-(\nu_m/\Lambda_T)^2})^2]^{-1}$. At $m=1$, $E=0.18$, $T=0.006$ and $\Lambda_T=0.15$, changing $\lambda$ from $0$ to $1/4$ changes this response from about $0.02304044$ to $0.01523443$ even with all frequencies included. The benchmark is a direct demonstration of dependence on transverse input. Fixing it requires independent microscopic transverse input consistent with the renormalized interaction and gauge identities (DS-B77).

## Decision

<!-- CLAIMS: C-007 -->
Option 1 reached a finite conditional compact-test marginal for the positive isotropic fixed background and an exact frequency sum in the transverse benchmark (DS-G99y, DS-G97a, DS-B77).

<!-- CLAIMS: C-008 -->
The requested global interacting measure, its continuum limit, and the coupled microscopic gap, screening and vertex were NOT COMPUTED. The selected common-log subtraction fails on the determinant-only background, and the frequency benchmark leaves the microscopic transverse dynamics undetermined (DS-G97a, DS-B77).

<!-- CLAIMS: C-009 -->
The change of gauge group proceeds as the separate revision SL2 under the owner's fallback instruction.
