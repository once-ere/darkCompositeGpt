# Bare-action stability for the prescribed transverse spectrum

## The sign forced by matching

<!-- CLAIMS: C-001 -->
Use the flat massive Dirac projection with mass $m>0$ and $N$ components. Write $s=Q^2>0$ for Euclidean transfer squared. The prescribed spectral vector covariance per factor $1/N$ is $P_T^+(s)>0$, obtained by removing the isolated Euclidean pole from the transverse determinant response. Put $k_*(s)=1/P_T^+(s)$. If the same quadratic response is to arise by adding the bare gauge kernel and the leading Dirac determinant, the bare transverse inverse per component at cutoff $\Lambda$ is $k_{{\rm b},\Lambda}(s)=k_*(s)-8sJ_{T,\Lambda}(s)$. Here $J_{T,\Lambda}=\int_0^1t\log[1+\Lambda^4/(d(d+2\Lambda^2))]dx/(16\pi^2)$, with $t=x(1-x)$ and $d=m^2+ts$ (DS-B99n, DS-B99q, DS-B98c).

<!-- CLAIMS: C-002 -->
For each fixed positive $s$, $8J_{T,\Lambda}(s)=\log(\Lambda^2/m^2)/(12\pi^2)+O(1)$, because $\int_0^1t\,dx=1/6$. Thus the required bare inverse is negative at sufficiently large cutoff, even though the desired Hessian of the combined action is positive. With $m^2=1/4$ and the reference spectral data $(a,b,c)=(0.05,0.02,0.01)$, at $s=4,\Lambda=512$ the target inverse is approximately $0.0347684845$ while the required bare inverse is $-0.3624750777$. Rust and Wolfram compute the target by spectral and pole-subtraction methods respectively (DS-B99q, DS-B98c).

## What a real finite-cutoff measure requires

<!-- CLAIMS: C-003 -->
Use a finite-dimensional real space of transverse gauge potentials in a periodic region, omitting zero modes, with a finite Dirac matrix $D(A)=m+iH(A)$, where $H(A)=H(0)+L(A)$ is Hermitian and $L$ is linear in the potential. This setup is a finite regulator of the flat projection. For mass squared $m_j^2=m^2+j\Lambda^2$ and weights $c_j=(1,-2,1)$, the matter action per component is $-\tfrac12\sum_j c_j\log\det(H(A)^2+m_j^2I)$. Writing this action as $S_f$, the Boltzmann weight $e^{-S_f}$ is a finite product of powers of positive polynomials. With the actual finite matrix, set $K_{\rm b}=K_*-\nabla^2 S_f(0)$ for a prescribed target Hessian $K_*$. This finite-mode matter Hessian can differ from the continuum Pauli–Villars expression above. On a cylinder along a direction with negative bare quadratic coefficient and with all other amplitudes in a fixed bounded set, this product is bounded below by a positive inverse power of $1+\|A\|$. Indeed the eigenvalues of every positive matrix are at least $m^2$ and at most a constant times $1+\|A\|^2$. Therefore the exponentially growing quadratic weight makes the real gauge integral diverge on that cylinder. Positivity of the effective Hessian at the origin supplies only a local condition (DS-B99q, DS-B98c).

<!-- CLAIMS: C-004 -->
A stabilizing finite-cutoff real measure can include a stabilizing gauge-invariant quartic $N\lambda_\Lambda\int(F_{\mu\nu}F_{\mu\nu})^2$. Assume the finite Dirac regulator has charge conjugation symmetry so the matter action is even in $A$. The origin then has no odd Taylor terms. Set $\mathcal Q(A)=\int(F_{\mu\nu}F_{\mu\nu})^2$. On the finite transverse nonzero-mode space, $\mathcal Q(A)^{1/4}$ is a norm and $\|L(A)\|_{\mathrm{op}}\le C_\Lambda\mathcal Q(A)^{1/4}$ for some finite $C_\Lambda$. The fourth derivative of the matter action per component along any real ray obeys $|d^4S_f(uA)/du^4|\le6d_\Lambda\|L(A)\|_{\mathrm{op}}^4\sum_j|c_j|m_j^{-4}$. Here $d_\Lambda$ is the Dirac matrix dimension. This follows by writing each log determinant as twice the real part of $\log\det(m_j+iH(uA))$ and bounding its inverse in operator norm by $m_j^{-1}$ (DS-B98c).

<!-- CLAIMS: C-005 -->
Taylor's theorem with fourth-order remainder therefore gives the sufficient choice $\lambda_\Lambda\ge(d_\Lambda/4) C_\Lambda^4\sum_j|c_j|m_j^{-4}$. With a positive target Hessian $K_*$, the combined effective action per component minus its vacuum value is then bounded below by the positive quadratic form $\tfrac12\langle A,K_* A\rangle$. The added quartic preserves the zero-field Hessian, starts at order $1/N$ in the action of the rescaled fluctuations $\sqrt N A$, and makes the finite-cutoff real integral normalizable. At each fixed cutoff, expanding around its unique minimum at zero and using this bound proves convergence of the rescaled large-$N$ law to the Gaussian with covariance $K_*^{-1}$. The bound does not provide a uniform continuum estimate for the new coupling or its contribution to subleading screening (DS-B98c).

## Exact two-momentum example

<!-- CLAIMS: C-006 -->
Restrict the Dirac regulator to two opposite fermion momenta of magnitude $p=1$ and a real transverse mode of amplitude $u$ coupling them. Then $H(u)=p\gamma_4\otimes\tau_3+u\gamma_1\otimes\tau_1$, with $\tau_i$ the two momentum-block Pauli matrices. The two terms commute because both their gamma and momentum factors anticommute. The eigenvalue squares are $(p+u)^2$ and $(p-u)^2$, each with multiplicity four. Taking $m=1/2,\Lambda=4$ gives a matter curvature of approximately $4.43386657$. A chosen target curvature of $0.1$ requires bare coefficient $-4.33386657$. The fourth derivative estimate gives sufficient coefficient $\lambda=32.01707089$ for the added one-mode term $\lambda u^4$. At $u=1/2$ the unmodified action relative to zero is about $-0.02159867$, and with the quartic it is about $1.97946826$. Rust uses the eigenvalue squares and Wolfram verifies the determinant directly in eight dimensions (DS-B98c).

<!-- CLAIMS: C-007 -->
![Finite-mode action before and after adding the stabilizing quartic, with the matched quadratic bound (DS-B98c).](sl2_spectral_bare_stability_figure.pdf)

<!-- CLAIMS: C-008 -->
The stabilized construction is a finite-regulator vector-sector realization of the leading Gaussian target. It introduces a new interaction and leaves its continuum matching, the pair-sector vacuum away from the homogeneous saddle, and the full coupled gap, screening and vertex beyond this construction (DS-B98c).
