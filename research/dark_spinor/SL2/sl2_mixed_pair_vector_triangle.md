# The amplitude–vector–vector triangle in the SL2 flat reference

## Fields and conventions

<!-- CLAIMS: C-001 -->
Use four-dimensional Euclidean space in natural units. The dot denotes the Euclidean inner product. The Hermitian Dirac matrices satisfy $\gamma_\mu\gamma_\nu+\gamma_\nu\gamma_\mu=2\delta_{\mu\nu}I$. Put $\gamma_5=\gamma_1\gamma_2\gamma_3\gamma_4$, $L_A=\gamma_\mu(\partial_\mu+iA_\mu)$ for real vector potential $A$, and $D=L_A+\sigma+i\gamma_5\pi$ for real fields $\sigma,\pi$. The amplitude and phase fields are the increments in $\sigma$ and $\pi$ about $\sigma=m>0$, $\pi=0$. The parity-even matter action per component is $-\frac12\sum_{j=0}^2 c_j\log\det(D^\dagger D+j\Lambda^2 I)$ with $(c_0,c_1,c_2)=(1,-2,1)$ and Pauli–Villars mass scale $\Lambda$ (DS-B98d, DS-B98e).

## Which triangle contributes

<!-- CLAIMS: C-002 -->
A triangle is the third derivative of the matter action in three field directions, each inserted into a closed fermion loop. Let $T_{\mu\nu}(Q,K)$ denote the derivative with respect to two vector variations carrying momenta $Q,K$ and indices $\mu,\nu$, and one amplitude variation carrying $-Q-K$. The overall momentum delta function is implicit. The corresponding derivative with a phase insertion vanishes exactly. Indeed $\gamma_5 D(\sigma,\pi,A)^\dagger\gamma_5=D(\sigma,-\pi,A)$, and $D^\dagger D$ and $DD^\dagger$ have the same finite-matrix spectrum. The prescribed regulated action is thus even in $\pi$ for every real $A$ and $\sigma$ (DS-B98e).

## Common regulator and cutoff removal

<!-- CLAIMS: C-003 -->
At $\pi=0$, $\sigma=m$, write $H_j=-L_A^2+m^2+j\Lambda^2 I$. The derivative of $D^\dagger D+j\Lambda^2 I$ in amplitude direction $u$ is $2mu+[u,L_A]$, where $[u,L_A]=uL_A-L_Au$. Conjugation by $\gamma_5$ fixes $H_j^{-1}$ and reverses the commutator, so its contribution to the trace is zero. A Dirac operator with mass $M_j=\sqrt{m^2+j\Lambda^2}$ and scalar insertion $(m/M_j)u$ gives the same trace $2m\operatorname{Tr}(H_j^{-1}u)$ for every vector background. Differentiating twice in $A$ gives precisely the original triangle (DS-B98e).

<!-- CLAIMS: C-004 -->
For one cyclic order the three fermion momenta are $P$, $P-Q-K$, and $P-K$. Combine the denominators with simplex weights $x,y,z\ge0$, $x+y+z=1$, called Feynman parameters. Define the three shifts of the centered loop variable by $a=yQ+(1-x)K$, $b=-(1-y)Q-xK$, $c=yQ-xK$. Define $h=xy|Q+K|^2+xz|K|^2+yz|Q|^2$ and
$$
U_{\mu\nu}=(a\cdot b-a\cdot c-b\cdot c+h)\delta_{\mu\nu}
-a_\mu b_\nu+a_\nu b_\mu+(a+b)_\mu c_\nu+(a+b)_\nu c_\mu .
$$

<!-- CLAIMS: C-005 -->
With $i\gamma_\mu$ at the vector vertices, the sign of the effective action gives
$$
T^{(1)}_{\mu\nu}(Q,K)
=-\frac{m}{4\pi^2}\int_0^1 dx\int_0^{1-x}dy\,\frac{U_{\mu\nu}}{m^2+h},
\qquad
T_{\mu\nu}(Q,K)=T^{(1)}_{\mu\nu}(Q,K)+T^{(1)}_{\nu\mu}(K,Q).
$$

<!-- CLAIMS: C-006 -->
Before centering, the Dirac trace including the scalar coupling is $4m$ times the expression for $U$ at the three unshifted momenta with $h$ replaced by $-M_j^2$. The centered loop variable $\ell$ has odd terms and the quadratic term $-\ell^2\delta_{\mu\nu}+4\ell_\mu\ell_\nu$, whose spherical mean is zero in four dimensions. Translation of the loop variable is permitted in the common Pauli–Villars sum. After radial integration the shifted numerator is $U_{\mu\nu}-(M_j^2+h)\delta_{\mu\nu}$. The resulting constant cancels by $\sum_j c_j=0$. At fixed $Q,K$ the two heavy terms involving $U_{\mu\nu}/(M_j^2+h)$ vanish uniformly on the simplex. This proves the formula at every finite transfer pair, including zero and collinear transfers. Gauge invariance of the common covariant Pauli–Villars prescription before the limit gives $Q_\mu T_{\mu\nu}=0$ and $T_{\mu\nu}K_\nu=0$. These identities express vanishing along each pure gauge variation (DS-B98e).

## Transverse component and numerical checks

<!-- CLAIMS: C-007 -->
Take a constant scalar insertion, so $K=-Q$, and a unit vector in direction $\mu$ perpendicular to $Q$. Write $s=|Q|^2$ and $t=x(1-x)$. The transverse entry is the mass derivative of the one-loop vector kernel with mass-independent subtractions held fixed:
$$
T_{\mu\mu}(Q,-Q)=-\frac{ms}{\pi^2}\int_0^1\frac{t}{m^2+ts}\,dx .
$$

<!-- CLAIMS: C-008 -->
The entry is strictly negative for $s>0$. At $m=1$, $Q=(0,0,0,1)$ and $K=(0.4,-0.2,0.5,-0.75)$, the entries $T_{11}$ and $T_{14}$ are about $-0.010286037927$ and $-0.005517358942$. At $K=-Q$ the transverse entry is about $-0.014102096945$, also given by the one-dimensional mass derivative. Both codes check both Ward contractions. Wolfram also checks the Dirac trace at arbitrary momenta and the phase reversal for a finite spinor matrix (DS-B98e).

## Consequence for screening

<!-- CLAIMS: C-009 -->
Let $\mathcal H(A)$ be the matrix of second variations of the leading action in the amplitude, phase and transverse vector fields, in a background vector potential $A$. The Gaussian fluctuation action is $\frac12\operatorname{Tr}\log\mathcal H(A)$. Its second vector derivative includes $-\frac12\operatorname{Tr}(\mathcal H^{-1}\delta\mathcal H\,\mathcal H^{-1}\delta\mathcal H)$ for equal variations. In the action with separate pair and vector matching terms and separate stabilizers, the amplitude and vector blocks couple in $\delta\mathcal H$ through $T$. The two possible block orders cancel the factor of one half. The nonzero transverse entry at $K=-Q$ and continuity imply a nonzero integrand in a neighborhood for every $Q\ne0$ when the two prescribed covariances are positive. This diagram has two fermion loops and is of order one before division by the component count. This is the order of the one-fermion-loop correction with one internal exchange. The phase–vector pair of blocks vanishes. The remaining momentum integral and feedback into the coupled system are separate calculations (DS-B98b, DS-B98d, DS-B98e).
