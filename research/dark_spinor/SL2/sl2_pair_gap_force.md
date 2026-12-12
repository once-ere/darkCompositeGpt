# The amplitude and phase terms in the uniform Gaussian gap equation

## Effective potential and prescribed reference

<!-- CLAIMS: C-001 -->
Use a four-dimensional flat Euclidean reference with $N$ fermion components and real pair fields $\phi=(\sigma,\pi)$. For a homogeneous field use the reference ray $\phi=(r,0)$ with chosen mass $r=m>0$. Let $s$ be a squared momentum. Write $D_\sigma(s)$, $D_\pi(s)$ and $D_T(s)$ for the prescribed positive amplitude, phase and transverse vector covariances at $r=m$. Their inverses are the corresponding Hessian eigenvalues per component. The scalar fields share a common internal rotation symmetry. The amplitude variance has a positive spectral mass threshold, and the phase and vector have massless spectral atoms. Use the parity-even determinant, the separate invariant pair and vector matching terms, and an outer momentum ball of radius $L$. The finite-volume constant phase direction is excluded when taking the fluctuation determinant about a representative of the stationary circle. The infinite-volume radial integral here concerns the contribution from the nonconstant modes (DS-B99n, DS-B99q, DS-B98d, DS-B98i).

## Pair derivatives with the matching operators held fixed

<!-- CLAIMS: C-002 -->
Let $\Lambda$ be the determinant mass cutoff, $I_1(r)$ the regulated one-denominator integral, and $J(r;s)$ the regulated two-denominator integral after averaging over the momentum fraction $x\in[0,1]$. Specifically, with $t=x(1-x)$, $a=r^2+t s$, and $(c_0,c_1,c_2)=(1,-2,1)$, take
$$
\begin{aligned}
I_1(r)&=\frac{1}{16\pi^2}\sum_j c_j(r^2+j\Lambda^2)\log(r^2+j\Lambda^2),\\
J(r;s)&=\frac{1}{16\pi^2}\int_0^1
\log\frac{(a+\Lambda^2)^2}{a(a+2\Lambda^2)}\,dx .
\end{aligned}
$$

<!-- CLAIMS: C-003 -->
Their mass derivatives satisfy $I_1'(r)=-2r J(r;0)$ and $J'(r;s)=-r(8\pi^2)^{-1}\int_0^1\sum_j c_j/(a+j\Lambda^2)\,dx$. Before the matching correction, the phase and amplitude inverses are $4[I_1(m)-I_1(r)]+2sJ(r;s)$ and $4[I_1(m)-I_1(r)]+2(s+4r^2)J(r;s)$. The common contact is fixed by stationarity at $r=m$ (DS-B99n, DS-B98i).

<!-- CLAIMS: C-004 -->
Define $\delta(s)=D_\sigma(s)^{-1}-D_\pi(s)^{-1}$ and $\delta_0=\delta(0)=D_\sigma(0)^{-1}$. Let $R(s)=\delta(s)-8m^2J(m;s)$. The invariant matching term is $\langle\chi,R\chi\rangle/(8m^2)$ where $\chi=\sigma^2+\pi^2-m^2$, the brackets are the real field pairing, and $R$ acts by multiplication in momentum space. At constant $r$, its Hessian contributions are $(r^2-m^2)R(0)/(2m^2)$ in both channels and an additional $r^2R(s)/m^2$ in the amplitude channel. To obtain them, expand $\chi=(r^2-m^2)+2r\,\delta\sigma+(\delta\sigma)^2+(\delta\pi)^2$. The other matching inverse is the same in both channels and independent of $r$. The stabilizers begin at degree six in field increments about the matched circle, so they have zero third derivative there. They do not enter a first derivative of a Hessian at the reference field (DS-B98d, DS-B98i).

<!-- CLAIMS: C-005 -->
Let $h'_j(m;s)$ be the derivative in the homogeneous amplitude direction of the matched Hessian eigenvalue in channel $j$. In differentiating, keep $R$ and the other bare kernels fixed at the reference mass. The terms $J(m;0)$ cancel against $R(0)$, and $J(m;s)$ cancels against $R(s)$ in the amplitude derivative. The compact result is
$$
h'_\pi(m;s)=\frac{\delta_0}{m}+2sJ'(m;s),\qquad
h'_\sigma(m;s)=\frac{2\delta(s)+\delta_0}{m}+2(s+4m^2)J'(m;s).
$$

<!-- CLAIMS: C-006 -->
The cancellation is an exact identity at finite $\Lambda$ in the specified action. At fixed transfer the remaining $J'$ has a finite limit when $\Lambda\to\infty$ (DS-B98i).

## Full Gaussian force and its leading cutoff dependence

<!-- CLAIMS: C-007 -->
The derivative of the fluctuation contribution to the effective potential is
$$
G_{\rm G}(L,\Lambda)=\frac{1}{16\pi^2}\int_0^L k^3
  \left[D_\sigma(k^2)h'_\sigma(m;k^2)
       +D_\pi(k^2)h'_\pi(m;k^2)
       +3D_T(k^2)h'_T(m;k^2)\right]dk .
$$

<!-- CLAIMS: C-008 -->
Here $h'_T(m;k^2)$ is the fixed-bare vector derivative $-(m/\pi^2)\int_0^1 t k^2\sum_j c_j/(m^2+t k^2+j\Lambda^2)\,dx$. The factor three counts the transverse vector modes. The infrared integrals converge since the pair derivatives are bounded at zero momentum and the sole covariance singularities are simple massless poles (DS-B98h, DS-B98i).

<!-- CLAIMS: C-009 -->
Write $S_j$ for the total spectral weight in channel $j$, so $sD_j(s)\to S_j>0$ at large $s$. The ratio identities give $D_\sigma(s)\delta(s)=1-D_\sigma(s)/D_\pi(s)\to1-S_\sigma/S_\pi$. Uniformly in $\Lambda$, the common divided difference satisfies $0\le\sum_jc_j/(m^2+t s+j\Lambda^2)\le1/(m^2+t s)$. Thus $(s+4m^2)J'=O(1+\log s)$ at high $s$ and $h'_T=O(1)$. After multiplication by the covariances, these terms and the $\delta_0$ terms give at most $O(L^2(1+\log L))$ to $G_{\rm G}$. The single surviving order-$L^4$ term is the one involving $D_\sigma(s)\delta(s)$:
$$
\lim_{L\to\infty}\frac{G_{\rm G}(L,\Lambda)}{L^4}
  =\frac{1-S_\sigma/S_\pi}{32\pi^2 m}.
$$

<!-- CLAIMS: C-010 -->
The limit is uniform in $\Lambda$ for these prescribed leading spectra. It uses the exact nonlinear extension of the two matched Hessians. In the reference $S_\sigma\simeq69.39929248$, $S_\pi\simeq103.65838704$, and $m=0.5$, the coefficient is positive, about $0.002092915555$. This term dominates the vector contribution, which grows no faster than $L^2$ (DS-B99q, DS-B98h, DS-B98i).

## Retuning and scope

<!-- CLAIMS: C-011 -->
At each finite regulator, an order-one correction in $N$ to the radial potential of the form $\tfrac12 a_1(\sigma^2+\pi^2-m^2)$ imposes the same constant gap by choosing $a_1=-G_{\rm G}(L,\Lambda)/m$. Its derivative cancels the computed force at $m$ and the interaction respects the internal rotation. For the stated reference spectra the coefficient is negative at large $L$ and grows in magnitude as $L^4$. The retuning cancels the force at Gaussian order and is order one in $N$ at fixed cutoffs. The unretuned saddle expansion is therefore not uniform in the cutoff at fixed $N$. This condition concerns the constant Gaussian gap in the flat model. A retuned measure under four-dimensional refinement, the momentum-dependent fermion gap, and the complete transverse vertex require control of further derivatives and their feedback (DS-B98d, DS-B98i).

## Numerical inputs

<!-- CLAIMS: C-012 -->
For the numerical reference set $m=0.5$, so $4m^2=1$. Let $\ell=\log(\nu/(4m^2))$, $\beta=\sqrt{1-e^{-\ell}}$, $b=\beta-\beta^3/3$, $H=\ell+2\log(1+\beta)$, and $R_0=(-2+\beta H)/(8\pi^2)$. The continuous measures have densities $I_j/[\pi(R_j^2+I_j^2)]$ in $d\ell$, with
$$
\begin{aligned}
R_\sigma&=.02-.05 e^{-\ell}-\beta^2 R_0,& I_\sigma&=\beta^3/(8\pi),\\
R_\pi&=.02-R_0,& I_\pi&=\beta/(8\pi),\\
R_T&=.01-(-16/9+2\beta^2/3+bH)/(8\pi^2),& I_T&=b/(8\pi).
\end{aligned}
$$

<!-- CLAIMS: C-013 -->
The massless weights are $0$, $50$ and $100$ for amplitude, phase and vector. At $s=1.35^2$ and $\Lambda=4$, the amplitude and phase derivatives are approximately $0.540792844529$ and $0.121494175675$. Rust reproduces the exact derivative formula by centered differences of the unsimplified Hessians. Wolfram also verifies the cancellation symbolically. Rust reports finite-$L$ approximations at $\Lambda=L$ alongside the asymptotic coefficient, which both programs compute (DS-B99q, DS-B98i).
