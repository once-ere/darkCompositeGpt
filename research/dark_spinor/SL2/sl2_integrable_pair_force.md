# Integrable pair fluctuations in the constant Gaussian gap equation

## Prescribed leading covariances

<!-- CLAIMS: C-001 -->
Use a finite translation-invariant regulator for the flat Euclidean model and a real pair field $\phi=(\sigma,\pi)$. Let $m>0$ be its stationary radius, choose the representative $(m,0)$, and put $\chi=|\phi|^2-m^2$. A matched covariance is the inverse of a second variation per fermion component at this representative. The leading amplitude and phase covariances at squared momentum $s$ are denoted by $D_\sigma(s)$ and $D_\pi(s)$. Write $\delta_0=D_\sigma(0)^{-1}>0$. Their positive spectral measures are finite. The amplitude starts at spectral mass squared $4m^2$. The phase also has a massless atom. Take the derivative of the Gaussian trace logarithm at finite volume with the constant phase mode omitted, then pass to the radial integral (DS-B98d, DS-B98i, DS-B98j, DS-B98k).

<!-- CLAIMS: C-002 -->
After the invariant radial cubic correction, the pair Hessian derivatives in a constant amplitude direction are $2(s+4m^2)J'(m;s)$ and $\delta_0/m+2sJ'(m;s)$ for amplitude and phase. Here the prime denotes mass derivative at fixed momentum and fixed bare matching kernels. For the determinant regulator mass $\Lambda$, $t=x(1-x)$, and $(c_0,c_1,c_2)=(1,-2,1)$,
$$
J'(m;s)=-\frac{m}{8\pi^2}\int_0^1\sum_{j=0}^2 \frac{c_j}{m^2+t s+j\Lambda^2}\,dx.
$$

<!-- CLAIMS: C-003 -->
The vector force is the already identified contribution from the derivative of the transverse vector Hessian. It is left in place in this calculation (DS-B98h, DS-B98j, DS-B98k).

## A cubic interaction built from pair differences

<!-- CLAIMS: C-004 -->
Let $X$ be a real symmetric translation-invariant operator on the finite lattice with zero constant eigenvalue. Denote its matrix elements in the normalized site basis by $X_{xy}$, and put $W_{xy}=-X_{xy}$. The weights may be signed. Define $B_X(\phi)_x=\tfrac12\sum_y W_{xy}|\phi_x-\phi_y|^2$ using the usual site pairing. Since $X$ has row sum zero, summing $B_X$ gives the quadratic form $\langle\phi,X\phi\rangle$. The expression only uses field differences and is invariant under a common internal rotation. Add the per-component interaction
$$
S_X=\frac{1}{4m}\langle\chi,B_X(\phi)\rangle .
$$

<!-- CLAIMS: C-005 -->
At a constant field $(r,0)$, $B_X$ begins at second degree in the two fluctuating fields. The quadratic part of $S_X$ is $(r^2-m^2)/(4m)$ times their common $X$ quadratic form. The two Hessians thus gain the same mass derivative $X(s)$ at $r=m$. The force and Hessian at $m$ itself are preserved because the interaction starts at cubic degree there. To obtain a phase derivative that is integrable against the phase covariance choose a scale $M>0$ and set
$$
X(s)=-2sJ'(m;s)-\frac{\delta_0}{m}
 \left[1-\frac{M^4}{(M^2+s)^2}\right].
$$

<!-- CLAIMS: C-006 -->
This choice has $X(0)=0$ and leaves the phase derivative equal to $(\delta_0/m)M^4/(M^2+s)^2$. Its value at zero remains $\delta_0/m$, as required by rotation symmetry of the leading potential on the reference ray (DS-B98i, DS-B98k).

## Cancel the amplitude derivative while preserving the phase derivative

<!-- CLAIMS: C-007 -->
Let $A(s)=2(s+4m^2)J'(m;s)+X(s)$ denote the new amplitude derivative. Use the Fourier multiplier $F(s)=m[A(s)/2-A(0)/6]$ in the additional radial term $-\langle\chi^2,F\chi\rangle/(16m^4)$. Its third derivative shifts only the amplitude derivative by $-[2F(s)+F(0)]/m=-A(s)$. This follows from the cubic monomial in amplitude increments and holds at every retained momentum. The reference point and the two leading covariances therefore stay fixed. The corrections have at most sixth-degree growth in the finite fields. At each fixed regulator the degree-twelve radial stabilizer can again dominate them, with the positive normal Hessian and the same compact-orbit stability argument (DS-B98d, DS-B98j, DS-B98k).

## Cutoff-free pair term and constant gap condition

<!-- CLAIMS: C-008 -->
With these choices the amplitude force at Gaussian order is zero. The nonzero phase contribution is
$$
G_\pi^\infty=\frac{\delta_0}{16\pi^2m}
  \int_0^\infty k^3 D_\pi(k^2)\frac{M^4}{(M^2+k^2)^2}\,dk .
$$

<!-- CLAIMS: C-009 -->
For positive phase spectral weight $S_\pi$, $D_\pi(k^2)\le S_\pi/k^2$. This bound gives an integrable region at small $k$ and a large-$k$ bound proportional to $k^{-3}$. The integral contains no remaining $\Lambda$ after the specified matching. It is strictly positive. With $M=m=0.5$ and the numerical spectra below, the phase force is approximately $0.006860414515$ before dividing by fermion component count. The phase zero-transfer derivative and the finite result follow from the chosen extension of the leading quadratic action (DS-B98k).

<!-- CLAIMS: C-010 -->
At fixed regulator, let $G_T(L,\Lambda)$ be the vector contribution and $G_\pi(L)$ the phase integral up to outer momentum $L$. The order-one invariant potential term $\tfrac12 a_1(|\phi|^2-m^2)$ with $a_1=-[G_T(L,\Lambda)+G_\pi(L)]/m$ holds the constant gap at $m$ to Gaussian order. The finite phase term leaves the vector divergence in $a_1$, which is of order one in $N$ only at fixed cutoffs. The matching in this note controls the constant gap equation for the specified projected action. The same operators generate higher pair interactions. A cutoff limit of those interactions and the microscopic momentum-dependent response in the fluctuating geometry remain separate requirements (DS-B98h, DS-B98k).

## Numerical reference

<!-- CLAIMS: C-011 -->
At $4m^2=1$ put $\ell=\log \nu\ge0$, $\beta=(1-e^{-\ell})^{1/2}$, and $R_0=(-2+\beta[\ell+2\log(1+\beta)])/(8\pi^2)$. The two continuous spectral densities in $d\ell$ are $I_j/[\pi(R_j^2+I_j^2)]$, with $R_\sigma=.02-.05e^{-\ell}-\beta^2 R_0$, $R_\pi=.02-R_0$, $I_\sigma=\beta^3/(8\pi)$ and $I_\pi=\beta/(8\pi)$. The phase atom at $\nu=0$ has weight $50$. The amplitude curvature is approximately $0.082271405744$. The three-site test uses a nonconstant phase direction $(0.3,-0.1,-0.2)$ and $X$ eigenvalue $0.21$ in its mean-zero subspace. The kinetic term's Hessian derivative in this direction is $0.0294$. The independent programs also check the amplitude cancellation and the phase integral (DS-B99q, DS-B98k).
