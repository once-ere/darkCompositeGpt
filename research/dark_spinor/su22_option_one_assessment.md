# Outcome of the SU(2,2) completion attempt

## Gaussian regularization when the quadratic coefficient vanishes

<!-- CLAIMS: C-001 -->
Use $G=\mathrm{SU}(2,2)=\{S\in\mathrm{SL}(4,\mathbb C):S^\dagger J S=J\}$ where $\mathrm{SL}(4,\mathbb C)$ is the group of complex determinant-one four-by-four matrices and $J=\operatorname{diag}(1,1,-1,-1)$. The symbol $S^\dagger$ denotes the conjugate transpose. In the real integral over the auxiliary matrix write $F=\begin{pmatrix}B&u\\v^{\mathsf T}&t\end{pmatrix}$ with $B$ a real three-by-three matrix, $u,v$ real three-vectors, and $t$ a real scalar. At fixed coframe, a basis of one-forms, and fixed isotropic curvature, the action is $\alpha[2A((\operatorname{tr}F)^2-\operatorname{tr}(F^2))+24\det F]$ for $\alpha>0$ and real mixed coefficient $A$. With positive damping $\epsilon$ and the Frobenius norm $\|\cdot\|$, the square root of the sum of the squared entries, use the Gaussian regulator $e^{-\epsilon\|F\|^2}$. Integrating $u,v,t$ gives the marginal in $B$, which is evaluated against a smooth function of compact support. For $A>0$ the resulting pairing has a finite limit after subtracting the logarithmic coefficient times $\log[\alpha/(2\epsilon)]$. Here $\log$ is the natural logarithm, and the coefficient is the limit of the regulated pairing divided by that logarithm. The matrix coupling the two integrated vectors is $C=4AI_3+24\operatorname{adj}B$, where $I_3$ is the identity and $\operatorname{adj}B$ is the transposed cofactor matrix. Let $M\in\mathbb R^{3\times3}$, and let $M^{\mathsf T}$ denote its transpose. Define the singular values of $M$ to be the nonnegative square roots of the eigenvalues of $M^{\mathsf T}M$, counted with multiplicity. Define the kernel by $\ker M=\{x\in\mathbb R^3:Mx=0\}$ and the rank by $\operatorname{rank}M=\dim\{Mx:x\in\mathbb R^3\}$. Since $x^{\mathsf T}M^{\mathsf T}Mx=\|Mx\|_2^2$, where $\|\cdot\|_2$ is the Euclidean norm, $\ker(M^{\mathsf T}M)=\ker M$. Therefore exactly $\dim\ker M$ singular values are zero and exactly $\operatorname{rank}M$ are positive. The proof separates the cases by the rank of $C$ on the scalar constraint $d=4A\operatorname{tr}B+24\det B=0$ (DS-G99y, DS-G99z).

<!-- CLAIMS: C-002 -->
Write the background two-form before the auxiliary term as $\chi e^a\wedge e^b$ with coframe one-forms $e^a$ and real isotropic offset $\chi$. The mixed coefficient is $A=\beta+2\kappa\chi$ from the cross term with the auxiliary sign $\kappa=\pm1$ and explicit mixed coefficient $\beta$. If the curvature domain includes $\chi=-\beta/(2\kappa)$, the mixed coefficient cancels (DS-G99t). Set $A=0$ before taking $\epsilon\to0^+$. With $\alpha=1$, $d=24\det B$ and $C=24\operatorname{adj}B$. In particular $\det C=24^3(\det B)^2=24d^2$. At a rank-two point of $B$, one singular value of $B$ is zero and $d$ is a regular coordinate near that point. On $d=0$ in that neighborhood, $C$ has rank one. If $b_1,b_2$ are the two singular values of $B$ bounded away from zero, the singular value of $C$ bounded away from zero is $24 b_1 b_2$ and the other two singular values are $|d|/b_1$ and $|d|/b_2$. For a real coordinate $z$, the diagonal family $B=\operatorname{diag}(1,1,z)$ gives $d=24z$ and $C=\operatorname{diag}(24z,24z,24)$. On this family the two factors corresponding to the singular values that vanish at $d=0$ have product $(d^2+4\epsilon^2)^{-1}$. Since $b_1,b_2$ stay bounded above and away from zero, the product is comparable to this expression in the full space of matrices $B$ near $\operatorname{diag}(1,1,0)$. (DS-G97a).

<!-- CLAIMS: C-003 -->
After the $t,u,v$ Gaussian integrations, divide the original marginal by $(2\pi)^4$. Use the mass-one Gaussian $\rho_\epsilon(d)=e^{-d^2/(4\epsilon)}/(2\sqrt{\pi\epsilon})$. The resulting density is
$$
\frac{\rho_\epsilon(d)e^{-\epsilon\|B\|^2}}
{\sqrt{\det(C^{\mathsf T}C+4\epsilon^2 I_3)}} .
$$
The remaining oscillatory phase factor is one at $A=0$. Separate the factor corresponding to the isolated positive singular value at the diagonal example. Each of the two zero singular values gives a factor $1/(2\epsilon)$ at $d=0$. Let $\operatorname{erfc}$ denote the complementary error function. Then
$$
\epsilon^{3/2}\int_{\mathbb R}
   \frac{\rho_\epsilon(d)}{d^2+4\epsilon^2}\,dd
   =\frac{\sqrt\pi}{4} e^\epsilon\operatorname{erfc}(\sqrt{\epsilon})
   \longrightarrow \frac{\sqrt\pi}{4}.
$$
The change $d=2\epsilon\tan\theta$ reduces this to a bounded angular integral, and dominated convergence gives the limit. The same power follows for nonnegative compact tests positive at the diagonal example by scaling $d=\epsilon x$ while the two singular values of $B$ bounded away from zero stay between positive constants. The $A>0$ logarithmic subtraction therefore fails at this background. An enlarged renormalization prescription that works jointly for arbitrary gauge curvature and dynamical coframes is NOT COMPUTED (DS-G97a).

## Frequency cutoff and transverse vertex

<!-- CLAIMS: C-004 -->
Let $Q=(\nu_m,0,0,q)$ be the Euclidean momentum transfer, with boson frequency $\nu_m=2\pi m T$, temperature $T>0$, and $q>0$. A longitudinal Ward relation fixes $Q_\mu\Gamma^\mu$ for a specified propagator and charge matrix. Adding $\delta\Gamma^\mu=(0,\lambda e^{-(\nu_m/\Lambda_T)^2},0,0)$ times a fixed matrix leaves that contraction invariant for any real $\lambda$ and positive $\Lambda_T$. This is tested by exact contraction. The general transverse freedom in a Ward-constrained vertex is also present in the Abelian Ward analysis of Ball and Chiu, Phys. Rev. D 22 (1980), p. 2542 (DS-B77). [Ball and Chiu](https://doi.org/10.1103/PhysRevD.22.2542).

<!-- CLAIMS: C-005 -->
To separate this freedom from a frequency regulator, use a dimensionless scalar benchmark with energy $E>0$, fermionic Matsubara frequencies $\omega_n=(2n+1)\pi T$ for $n\in\mathbb Z$, and $g_n=1/(\omega_n^2+E^2)$. Its current correlation is $K(m)=T\sum_{n\in\mathbb Z}g_n g_{n+m}$. Partial fractions at the two poles $\pm E$ and the fermionic occupation identity give, for $m\ne0$,
$$
K(m)=\frac{\tanh[E/(2T)]}{E(\nu_m^2+4E^2)}.
$$
For the symmetric window $-N\le n<N$ with $N\ge 2|m|$, the omitted sum is bounded by $8T/[3(2\pi T)^4(N-1/2)^3]$. This uses $|\omega_{n+m}|\ge|\omega_n|/2$ on the omitted terms and the integral bound on the fourth-power series (DS-B77).

<!-- CLAIMS: C-006 -->
For the displayed transverse component take the multiplicative factor in the transverse current vertex $1+\lambda e^{-(\nu_m/\Lambda_T)^2}$. With inverse bare screening set to one, the two-insertion screened response is $[1+K(m)(1+\lambda e^{-(\nu_m/\Lambda_T)^2})^2]^{-1}$. At $m=1$, $E=0.18$, $T=0.006$ and $\Lambda_T=0.15$, changing $\lambda$ from $0$ to $1/4$ changes this response from about $0.02304044$ to $0.01523443$ even with the sum taken over all fermionic Matsubara frequencies. The benchmark is a direct demonstration of dependence on transverse input. Fixing it requires independent microscopic transverse input consistent with the renormalized interaction and gauge identities (DS-B77).

## Decision

<!-- CLAIMS: C-007 -->
Option 1 reached a finite distribution on smooth functions of compact support for the positive isotropic fixed background and an exact frequency sum in the transverse benchmark (DS-G99y, DS-G97a, DS-B77).

<!-- CLAIMS: C-008 -->
The requested global interacting measure, its continuum limit, and the coupled microscopic gap, screening and vertex were NOT COMPUTED. The selected common-log subtraction fails on the determinant-only background, and the frequency benchmark leaves the microscopic transverse dynamics undetermined (DS-G97a, DS-B77).

<!-- CLAIMS: C-009 -->
The change of gauge group proceeds as the separate revision SL2 under the owner's fallback instruction.
