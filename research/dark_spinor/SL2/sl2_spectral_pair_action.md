# Realizing the three spectral Hessians in a finite-cutoff action

## Independent amplitude and phase matching with one rotation symmetry

<!-- CLAIMS: C-001 -->
Use the flat parity-even Dirac determinant with two real auxiliary fields $\phi=(\sigma,\pi)$, internal mass orientation $(\sigma,\pi)=(m,0)$, $m>0$, and unit vector current coupling. Its Dirac operator is $D=\gamma_\mu(\partial_\mu+iA_\mu)+\sigma+i\gamma_5\pi$, with the Euclidean Clifford convention. Work at finite volume with a translation and charge-conjugation invariant finite mode regulator that keeps the constant rotations and reflections of the pair fields in the parity-even action. Use the independent axial coefficient to enforce stationarity at the circle of constant fields with $|\phi|=m$. Fix the gauge and remove zero modes in the real transverse vector potential. Take zero vector background. The derivative and the Hessian below refer to the actual regulated determinant and the auxiliary gap term at this background (DS-B99n, DS-B99x, DS-B98c, DS-B98d).

<!-- CLAIMS: C-002 -->
Let $k^\circ_\sigma(s)$ and $k^\circ_\pi(s)$ be the amplitude and phase inverse covariances per component in this background before adding the matching terms, where $s$ labels transfer squared. The constant phase curvature is zero by stationarity and the pair rotation symmetry. The target inverses $k^+_\sigma(s)$, $k^+_\pi(s)$ and $k^+_T(s)$ are the reciprocals of the three prescribed positive spectral covariances. On the phase constant mode set $k^+_\pi(0)=0$. Use real self-adjoint Fourier multipliers with the actual finite-regulator Hessians evaluated mode by mode, and define $Z=k^+_\pi-k^\circ_\pi$ and $R=k^+_\sigma-k^\circ_\sigma-Z$. Write $\chi=|\phi|^2-m^2$ and project it to the retained space in $\langle\chi,R\chi\rangle$. Its linearization already belongs to that space. Let $\langle f,g\rangle$ for the finite regulator's real pairing. The per-component invariant correction is (DS-B99q, DS-B98d).

<!-- CLAIMS: C-003 -->
$$
 S_{\rm pair,match}
   =\frac12\big(\langle\sigma,Z\sigma\rangle+\langle\pi,Z\pi\rangle\big)
    +\frac{1}{8m^2}\langle\chi,R\chi\rangle .
$$

<!-- CLAIMS: C-004 -->
Both terms are invariant under a common orthogonal rotation or reflection of $(\sigma,\pi)$. Since $Z(0)=0$ and $\chi=0$ at the reference circle, their first variations vanish there. At $(m,0)$ the linear change of $\chi$ is $2m\,\delta\sigma$. Consequently the correction to the phase inverse is $Z$, and the correction to the amplitude inverse is $Z+R$. This realizes both prescribed inverse functions at every retained transfer, while keeping the gap condition supplied by the independent axial coefficient. For the vector use the bare transverse kernel that subtracts its actual finite-regulator determinant Hessian from $k_T^+$, as in the vector-only matching. Mixed pair-vector terms vanish at the background by the evenness under reversal of the vector field in the charge-conjugation invariant regulator. The phase-amplitude mixed term follows from reflection of $\pi$ (DS-B99n, DS-B98c, DS-B98d).

## Stability in real variables at fixed regulator

<!-- CLAIMS: C-005 -->
To select the quadratic target as a true saddle of the positive finite-dimensional reference, add positive stabilizers starting at degree six in deviations from the homogeneous circle. One choice is a positive coefficient times the sum of $(|\phi|^2-m^2)^6$, sixth powers of the lengths of finite differences of $\phi$, and $(F_{\mu\nu}F_{\mu\nu})^3$ on the fixed-gauge vector space. Here $F_{\mu\nu}$ is the Abelian field strength. The sum is nonnegative and vanishes precisely on the orbit of constant $\phi$ of length $m$ and $A=0$, assuming a connected regulator grid and the stated treatment of gauge zero modes. Its first five derivatives vanish about each point of that orbit. All these terms are rotation invariant in the pair fields, and the vector term uses only the field strength (DS-B98c, DS-B98d).

<!-- CLAIMS: C-006 -->
With the target Hessian positive in directions perpendicular to the vacuum circle, the effective action has a uniform local minimum transverse to that compact circle. This follows from smoothness near the gapped fermion background and Taylor expansion in a normal coordinate. Away from the circle, the negative part of the Pauli–Villars matter action grows at most logarithmically in the finite fields. Indeed, the shifted factors $\det(D^\dagger D+j\Lambda^2 I)$ with $j\ge1$ are bounded below by positive constants, the determinant with coefficient one may give positive infinity where it vanishes, and every determinant is bounded above by a polynomial in the fields. The matching terms have at most fourth-degree growth, since their kernels are finite-dimensional quadratic forms in $\phi$ and $\chi$. The stabilizers dominate these negative contributions at large amplitudes. On a compact region away from the orbit, their sum has a positive minimum and the negative part of the action is bounded. It follows that a finite sufficiently large positive coefficient makes the orbit the global minimum at fixed cutoff and the real integral normalizable. With the constant angle fixed by choosing a representative of the orbit, the large-$N$ Gaussian limit in the transverse fluctuation coordinates has the three specified covariances. The tree fermion inverse and charge-stripped vertex there are $m+i\gamma\cdot P$ and $i\gamma_\mu$ (DS-B98c, DS-B98d).

<!-- CLAIMS: C-007 -->
The kernels and stabilizing coefficient in this construction are additional input to the action. The calculation concerns leading-order covariances about the reference gap. It supplies a simultaneous finite-regulator realization and pointwise matching of the desired quadratic functions. Removal of the regulator in the full nonlinear measure and feedback from the additional interactions into the gap and vertices require further estimates (DS-B98d).

## Hessian replay

<!-- CLAIMS: C-008 -->
The three-site check uses a circulant kernel with a constant mode and a mean-zero subspace of transfer squared three. Use the flat Pauli–Villars response at $\Lambda=32$, $m=1/2$, and the reference target data $a=0.05,b=0.02,c=0.01$ before the Euclidean pole subtraction. In this test the target amplitude inverse is approximately $0.08227141$ at zero and $0.17861740$ at transfer squared three. The phase inverse at three is $0.05152382$. For a direction with amplitude entries $(0.7,-0.1,0.2)$ and phase entries $(-0.3,0.4,-0.2)$ the matched directional Hessian is $0.090669746493$. Rust extracts the second derivative from an exact quartic polynomial stencil and Wolfram differentiates the invariant terms symbolically and verifies the rotation symmetry. The finite-mode stability argument uses the Hessians of the actual chosen regulator; this benchmark samples the continuum formulas at two transfers to test the matching algebra (DS-B99q, DS-B98d).

<!-- CLAIMS: C-009 -->
![Matched positive pair inverses and the two invariant corrections for the reference spectra (DS-B98d).](sl2_spectral_pair_action_figure.pdf)
