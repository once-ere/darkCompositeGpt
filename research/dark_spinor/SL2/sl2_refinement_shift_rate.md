# Rate of Gaussian coframe shift removal under four-dimensional refinement

## A conditional shape integral

<!-- CLAIMS: C-001 -->
Take a periodic unit four-torus with a cubic lattice of spacing $h=1/n$ and $n^4$ sites. At each site write the spatial coframe as a positive radius times a real matrix $B$ on the unit sphere in $\mathbb R^{3\times3}$, with $\det B>0$. The norm is the square root of the sum of squared entries. Let $L(P_{0i})$ be the Lorentz matrix of the ordered time-space plaquette in direction $i$. Its rotation vector is $(R_{23},-R_{13},R_{12})$, with $R_{ab}=L(P_{0i})^a{}_b-L(P_{0i})^b{}_a$. Use the matrix $\rho$ whose three rows are these vectors. The map $M_\rho B$ has entry $j$ equal to $\sum_{i,k}\epsilon_{ijk}\rho_i\cdot B_k$, where $B_k$ is column $k$ and $\epsilon_{123}=1$. The shift contribution to the phase is $\gamma_h u\cdot M_\rho B$, with $u$ the original shift multiplied by the spatial radius and $\gamma_h=h^2/(2\kappa_h)$ for bare gravitational coefficient $\kappa_h>0$ (DS-G98h, DS-G98l, DS-G98r).

<!-- CLAIMS: C-002 -->
Insert $e^{-\tau_h |u|^2/2}$ in the Fourier integral of each shift, divided by $(2\pi)^3$. The result is the normalized Gaussian of variance $\tau_h$ evaluated at $\gamma_h M_\rho B$. Condition on the links. Integrate all positive-orientation shapes with unit test weight and omit the other oscillatory phases. This quantity is the positive shift-and-shape integral that bounds the absolute pairing when other phase factors of modulus one are present. Compare it with the same conditional integral at zero shift cutoff, taking that zero separately at each fixed lattice (DS-G98l, DS-G98o, DS-G98r).

<!-- CLAIMS: C-003 -->
For an onto linear map $M$ from $\mathbb R^9$ to $\mathbb R^3$, the pushforward of unit sphere area has density $|S^5|(1-g^{\mathsf T}(MM^{\mathsf T})^{-1}g)_+^2/\sqrt{\det(MM^{\mathsf T})}$ at $g$. Here $S^5$ is the unit sphere of the six-dimensional kernel and $v_+=\max(v,0)$. Indeed, split off the three perpendicular coordinates $x$ and write the remaining six as $\sqrt{1-|x|^2}\,\omega$, $\omega\in S^5$. The area element supplies the factor $(1-|x|^2)^2$ and the change from $x$ to $g$ divides by the normal Jacobian. For the even Gaussian the restriction $\det B>0$ divides the integral by two by the map $B\mapsto-B$. For $M=\gamma_h M_\rho$, the same half applies at $g=0$ since its kernel contains an invertible shape: an orthogonal singular value decomposition $\rho=U\Sigma V^{\mathsf T}$ gives $B$ proportional to $VU^{\mathsf T}$ with $\rho B$ symmetric. The determinant-zero set on the kernel sphere therefore has area zero (DS-G98l, DS-G98r).

## A sharp scaling benchmark

<!-- CLAIMS: C-004 -->
Set $D_h(x)=h^{-2}\rho(x)$ and $Q_h(x)=\operatorname{tr}(D_hD_h^{\mathsf T})I_3-D_hD_h^{\mathsf T}$. Contracting the two antisymmetric symbols gives $\gamma_h^2 M_\rho M_\rho^{\mathsf T}=h^8 Q_h/(4\kappa_h^2)$. Assume the $Q_h(x)$ converge uniformly to a continuous positive definite field $Q(x)$ with eigenvalues bounded above and away from zero. Write $\eta_h=4\kappa_h^2\tau_h/h^8$. The ratio of the conditional pairing at variance $\tau_h$ to the pairing at zero is the product over sites of $\mathbb E[(1-\eta_h Z^{\mathsf T}Q_h(x)^{-1}Z)_+^2]$, where $Z$ is a standard real three-dimensional normal vector. Gaussian moments give the uniform site expansion $1-2\eta_h\operatorname{tr}Q_h^{-1}+O(\eta_h^2)$. To see the remainder bound directly, for $v\ge0$ the difference between $(1-v)_+^2$ and $1-2v$ lies between zero and $v^2$. All Gaussian fourth moments of $Q_h^{-1}$ are uniformly bounded (DS-G98l, DS-G98r).

<!-- CLAIMS: C-005 -->
Define $\lambda_h=\kappa_h^2\tau_h/h^{12}$. If it tends to $\lambda<\infty$, the logarithm of the product has total remainder $O(h^{-4}\eta_h^2)=O(h^4)$, and its leading term is a Riemann sum. The limiting ratio is $\exp[-8\lambda\int_{\mathbb T^4}\operatorname{tr}Q(x)^{-1}\,d^4x]$. In particular the removal is asymptotically exact in this pairing for $\lambda_h\to0$. If $\lambda_h\to\infty$, it gives a ratio tending to zero. For the latter conclusion, each site factor decreases as $\eta_h$ increases, so for any fixed $\lambda_*>0$ the limiting upper bound is the corresponding positive exponential at $\lambda_*$, which tends to zero as $\lambda_*\to\infty$. If $\lambda_h$ stays above some $\lambda_*>0$ on a subsequence, the same monotonic comparison bounds the ratio away from one on that subsequence. Thus the cutoff can vanish in each cell while the accumulated relative normalization remains different from one (DS-G98r).

## Constant-curvature replay and scope

<!-- CLAIMS: C-006 -->
Use lifts in $\mathrm{SL}(2,\mathbb C)$ of spatial rotations by angle $h$ around $e_3$ on the time links, around $e_1$ and $e_2$ on the first two spatial directions, and identity on the third. Here $e_i$ are the Cartesian unit vectors. The plaquettes are group commutators. The limiting $D_h$ has rows $-2e_2,2e_1,0$, giving $Q=\operatorname{diag}(4,4,8)$ and limiting logarithmic ratio $-5\lambda$. Rust computes the plaquette matrices and the inverse Gram eigenvalues at each grid size. Wolfram uses independent symbolic rotations and takes their exact limit. At $n=256$, $\lambda=1$, the two replays give a logarithmic ratio of approximately $-5.0000127165$ (DS-G98r).

<!-- CLAIMS: C-007 -->
For the numerical ratios replace the positive part by the quadratic inside the Gaussian expectation. If $a=\eta_h\|Q_h^{-1}\|$, the error in the site factor is at most $15\cdot2^{7/2}a^2e^{-1/(4a)}$, using $\mathbb E[|Z|^4e^{|Z|^2/4}]=15\cdot2^{7/2}$. The Rust replay checks that the amplified error in the logarithmic ratio lies below $10^{-20}$ at all displayed meshes (DS-G98r).

<!-- CLAIMS: C-008 -->
![Logarithmic ratios for two joint cutoff and refinement paths (DS-G98r).](sl2_refinement_shift_rate_figure.pdf)

<!-- CLAIMS: C-009 -->
This gives a required rate for agreement with the independently removed shift cutoff on these uniformly regular smooth link backgrounds, with all shapes integrated in the positive conditional pairing. The hypothesis of bounded eigenvalues for the scaled curvature Gram matrix and the conditional treatment of links leave general fluctuating links, phase cancellations, and the other unbounded coframe variables outside the estimate (DS-G98r).
