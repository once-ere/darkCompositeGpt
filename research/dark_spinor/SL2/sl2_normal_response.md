# SL2 compact-sector pair exchange and normal-state screening

## Pair-exchange matrix

<!-- CLAIMS: C-001 -->
Use a fixed flat coframe, units $\hbar=c=1$, and two equal-mass Dirac species with opposite intrinsic parities. The compact internal gauge group is $\mathrm{SU}(2)_d$, the group of unitary two-by-two matrices of determinant one. Align the expectation value of its adjoint scalar with the third internal direction. The associated Hermitian generator $T^3$ defines the residual Abelian charge weight. The adjoint states $|+\rangle,|0\rangle,|-\rangle$ have weights $+1,0,-1$. The two vector bosons for the first and second generators have a common mass $m_Z>0$. Let $g_d$ be the internal gauge coupling and $q>0$ the magnitude of the spatial momentum transfer (DS-G97c, DS-B83).

<!-- CLAIMS: C-002 -->
At tree level, meaning one gauge-boson exchange without loop corrections, the static interaction in the sector of total weight zero is
$$
V(q)=a(q)(T^1\otimes T^1+T^2\otimes T^2)+b(q)T^3\otimes T^3,
\quad a(q)=\frac{g_d^2}{q^2+m_Z^2},\qquad b(q)=\frac{g_d^2}{q^2}.
$$
Here $T^j$ for $j=1,2,3$ are the spin-one representation generators. In the ordered basis
$((|+-\rangle+|-+\rangle)/\sqrt2,|00\rangle,(|+-\rangle-|-+\rangle)/\sqrt2)$, with each ket listing the two individual weights, its matrix is
$$
\begin{pmatrix}-b&\sqrt2a&0\\\sqrt2a&0&0\\0&0&-b\end{pmatrix}.
$$
The symmetric block has eigenvalues $(-b\pm\sqrt{b^2+8a^2})/2$ and the antisymmetric eigenvalue is $-b$. A negative potential eigenvalue gives attraction in that internal direction. At $q=0.8$, $g_d=0.4$, and $m_Z=0.8$, the symmetric eigenvalues are $-0.341506350946$ and $0.091506350946$, and the antisymmetric eigenvalue is $-0.25$ (DS-B83).

## Leading density and current response

<!-- CLAIMS: C-003 -->
Use a nonrelativistic, unpaired gas at zero temperature. Let $m_f=3$ be the fermion mass and $k_F=2$ the common Fermi momentum. The dispersion relative to the chemical potential is $\xi_p=(p^2-k_F^2)/(2m_f)$, with $p$ the magnitude of internal momentum. There are $N_{\rm ch}=4$ charged species components, each with spin degeneracy two. The number density carried by these components is $n=N_{\rm ch}k_F^3/(3\pi^2)$. For a positive Euclidean frequency $\nu$, choose the spatial transfer along the third axis and let $x$ be the cosine of its angle with the internal momentum. Set $A=q^2/(2m_f)$, $B=pq/m_f$ and $z=A+Bx$. Define the angular integrals
$$
J_0(p,q,\nu)=\int_{-1}^1\frac{z}{z^2+\nu^2}\,dx,
\qquad
J_2(p,q,\nu)=\int_{-1}^1(1-x^2)\frac{z}{z^2+\nu^2}\,dx.
$$
These follow by translating the second occupied Fermi sphere in the density-current loop and reflecting its polar angle. The factor $1-x^2$ comes from averaging the square of one transverse velocity over the azimuthal angle (DS-B84).

<!-- CLAIMS: C-004 -->
The density polarization $\chi$ and one transverse spatial component $K_T$, including the quadratic coupling to the vector potential, are
$$
\begin{aligned}
\chi(q,\nu)&=\frac{g_d^2 N_{\rm ch}}{\pi^2}\int_0^{k_F}p^2 J_0(p,q,\nu)\,dp,\\
K_T(q,\nu)&=\frac{g_d^2 n}{m_f}
 -\frac{g_d^2 N_{\rm ch}}{2\pi^2 m_f^2}\int_0^{k_F}p^4 J_2(p,q,\nu)\,dp.
\end{aligned}
$$
The longitudinal component $K_L$ uses the longitudinal velocity $z/q$ in the corresponding loop. The identity $z^3/(z^2+\nu^2)=z-\nu^2 z/(z^2+\nu^2)$ then cancels its first integrated term against $g_d^2n/m_f$, yielding $K_L=\nu^2\chi/q^2$. In the ordered Euclidean basis $(0,1,2,3)$ let $Q=(\nu,0,0,q)$. Assemble the Euclidean polarization tensor $\Pi$ with diagonal entries $(\chi,K_T,K_T,K_L)$, mixed time–longitudinal entries $-\nu\chi/q$, and other entries zero. The mixed entry is fixed by the Ward relation in this check. The independent loop calculation tests $K_L=\nu^2\chi/q^2$. Consequently $Q_\mu \Pi_{\mu\alpha}=0$ for each column index $\alpha$, with a sum over $\mu=0,1,2,3$. This is the two-point Ward identity at this order. The screened density and transverse propagators in Coulomb gauge are $D_{00}=1/(q^2+\chi)$ and $D_T=1/(\nu^2+q^2+K_T)$ (DS-B84).

<!-- CLAIMS: C-005 -->
In the static calculation at $0<q<2k_F$, the angular pole is interior for $p>q/2$. Its Cauchy principal value is the limit obtained by symmetrically deleting a shrinking interval about the pole. At $p=q/2$ the pole reaches the angular endpoint. After angular integration the radial integral has an integrable logarithm at that point and is evaluated on the two radial subintervals. At $q=0.8$, Wolfram evaluates $(\chi,K_T)=(0.383843471755,0.002287068034)$ at zero frequency. At the same transfer and $\nu=0.3$ it gives $(\chi,K_T)=(0.154451806014,0.040920609200)$ and $(D_{00},D_T)=(1.258729594961,1.297150430364)$. The two languages evaluate the Ward residual independently and Wolfram also contracts the analytic tensor exactly (DS-B84).

<!-- CLAIMS: C-006 -->
These inputs describe a normal-state approximation with bare current insertions and a fixed flat geometry. The dressed microscopic vertex, the response of the ordered state, and a solution of the coupled gap, screening, and transverse vertex equations are NOT COMPUTED in this calculation (DS-B83, DS-B84).
