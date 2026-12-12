# Local stabilization and reflection positivity of the torsion saddle

## A four-derivative adjustment

<!-- CLAIMS: C-001 -->
Use the flat Euclidean projected torsion determinant at the nonzero gap $m$ from DS-B99o. For Euclidean transfer $Q$, write $s=Q^2$. The matched inverse phase, amplitude, and transverse vector responses are the second variations of the determinant plus local terms with respect to $\pi$, $\sigma$, and the transverse part of the Abelian field $A_\mu$. Denote them by $K_\pi,K_\sigma,K_T$, including the common factor $N$ for $N$ Dirac components. The prescribed data at zero are the amplitude curvature $a>0$ and the phase and vector slopes $b,c>0$. Write $t=x(1-x)$ and let $D(s)$ and $D_T(s)$ be the integrals of $\log(1+t s/m^2)$ on $0\le x\le1$ with respective weights $1/(8\pi^2)$ and $t/(2\pi^2)$ (DS-B99o).

<!-- CLAIMS: C-002 -->
Add $N d_\phi[(\partial^2\sigma)^2+(\partial^2\pi)^2]/2$ and $N d_T F_{\mu\nu}(-\partial^2)F_{\mu\nu}/4$. Here $\partial^2$ is the Euclidean Laplacian and $F_{\mu\nu}=\partial_\mu A_\nu-\partial_\nu A_\mu$. These terms contribute $N d_\phi s^2$ to each pair inverse and $N d_T s^2$ to the vector inverse. They preserve the constant saddle and the three data at zero transfer. For $s>0$ define $H_j(s)=-K_j(s)/(N s)$ with $K_j$ evaluated before this adjustment (DS-B99o, DS-B99p).

<!-- CLAIMS: C-003 -->
$$
 H_\sigma(s)=(1+4m^2/s)D(s)-b-a/s,\quad
 H_\pi(s)=D(s)-b,\quad H_T(s)=D_T(s)-c .
$$


<!-- CLAIMS: C-004 -->
The adjusted inverse divided by $Ns^2$ is $d_j-H_j(s)/s$, where $d_\sigma=d_\pi=d_\phi$ and $d_j=d_T$ in the vector channel. Define $d_{j,*}=\sup_{s>0}H_j(s)/s$. For each channel the supremum is attained at exactly one transfer, and is positive. Thus $d_\phi>\max(d_{\sigma,*},d_{\pi,*})$ and $d_T>d_{T,*}$ give strict pointwise positivity at every $s>0$. Equality gives a zero at a maximizing transfer in each channel whose coefficient attains its bound (DS-B99p).

## Computing the three thresholds

<!-- CLAIMS: C-005 -->
Both logarithmic integrals increase and are strictly concave. For the amplitude use $y=s/m^2$ and write $(1+4/y)\log(1+t y)=\int_0^t(y+4)/(1+u y)\,du$. Each integrand has first derivative $(1-4u)/(1+u y)^2$ and second derivative $-2u(1-4u)/(1+u y)^3$ in $y$. Thus the integrated term increases and is strictly concave. The additional term $-a/s$ shares these properties. In every channel $sH_j'(s)-H_j(s)$ strictly decreases because its derivative is $sH_j''(s)<0$. Its limit at zero is $b$ or $c$ for the phase or vector, and it tends to positive infinity in the amplitude. At large $s$, $H_j(s)$ grows without bound and $sH_j'(s)$ stays bounded, using $st/(m^2+st)\le1$ in the loop derivatives. This gives the unique maximum of $H_j(s)/s$ and proves its positivity (DS-B99p).

<!-- CLAIMS: C-006 -->
For $m^2=1/4$, $a=0.05$, $b=0.02$, and $c=0.01$ in the reference units of DS-B99o, the amplitude, phase, and vector thresholds are $0.000553384138$, $0.000593653433$, and $0.000826419414$. The corresponding maximizing values of $s$ are approximately $22.88028627$, $18.94510560$, and $8.81658857$. Rust brackets the unique roots of $sH_j'-H_j$ using Gaussian quadrature at two orders. Wolfram maximizes the ratios using a closed scalar integral and adaptive vector quadrature (DS-B99p).

<!-- CLAIMS: C-007 -->
![The four-derivative thresholds are the peaks of the three displayed curves (DS-B99p).](sl2_torsion_local_stability_figure.pdf)

## A negative two-time determinant

<!-- CLAIMS: C-008 -->
With the scalar time reflection, which sends the field at time $v$ to the field at $-v$ with sign $+1$, reflection positivity of a real covariance requires the matrix with entries $W(t_i+t_j)$ to be positive semidefinite for all positive times $t_i$ at a fixed spatial momentum. Here $W(v)$ is the spatial Fourier component of the covariance at time separation $v$. This condition follows by testing the Euclidean two-point function on a linear combination of fields at the positive times and reflecting one field across time zero. Translation invariance permits fixing the spatial momentum by taking the limit of wave packets supported near it (DS-B99p).

<!-- CLAIMS: C-009 -->
Take the phase covariance in the preceding adjusted quadratic action at fixed nonzero spatial momentum $\mathbf k$. Normalize it by multiplying by $N$ and define $P(q)=N/[K_\pi(q^2+|\mathbf k|^2)+N d_\phi(q^2+|\mathbf k|^2)^2]$ for Euclidean frequency $q$. If $d_\phi>d_{\pi,*}$ then $P(q)>0$ and $P(q)=O(q^{-4})$. Consequently $W(v)=\int_{\mathbb R}e^{iqv}P(q)\,dq/(2\pi)$ is real, even, and twice continuously differentiable. Direct differentiation gives $W(0)>0$ and $W''(0)=-\int q^2P(q)\,dq/(2\pi)<0$. At $t_1=h/2$, $t_2=3h/2$, the determinant is $W(h)W(3h)-W(2h)^2=h^2W(0)W''(0)+o(h^2)$, which is negative for sufficiently small $h>0$ (DS-B99p).

<!-- CLAIMS: C-010 -->
For $|\mathbf k|=1$ and $d_\phi=2\max(d_{\sigma,*},d_{\pi,*})$, the frequency integrals give $W(0)\simeq38.84463493$ and $W''(0)\simeq-193.54370653$, so the determinant coefficient is about $-7518.13462228$. Rust maps the frequency half-line onto the unit interval. Wolfram integrates the same covariance over the frequency half-line directly (DS-B99p).

<!-- CLAIMS: C-011 -->
The phase test also rules out restoring both properties by a finite local polynomial in $s$ that preserves $K_\pi(0)=0$ and $K_\pi^\prime(0)=Nb$. Such a polynomial starts at $s^2$. With no polynomial the inverse changes sign. A polynomial with negative leading coefficient leaves a negative inverse at large $s$. With a positive leading coefficient and a strictly positive inverse for all $s>0$, the covariance has $O(q^{-4})$ or faster decay and the same two-time determinant is negative. This conclusion concerns the diagonal phase covariance of the projected saddle and finite polynomial additions. It leaves open the effect of nonlocal terms and the full microscopic feedback into the determinant (DS-B99o, DS-B99p).
