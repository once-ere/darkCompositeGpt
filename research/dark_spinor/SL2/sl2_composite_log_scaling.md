# The logarithmically rescaled amplitude square

## Gaussian reference and limit statement

<!-- CLAIMS: C-001 -->
Let $a_L$ be the real centered Gaussian amplitude with Fourier covariance $C_L(p)=N^{-1}\mathbf1_{\{|p|\le L\}}D_\sigma(|p|^2)$ in four Euclidean dimensions. The fermion component count $N$ is fixed. The amplitude covariance is $D_\sigma(s)=\int_{4m^2}^\infty d\mu_\sigma(\nu)/(s+\nu)$, for positive spectral measure of finite total weight $S_\sigma>0$ and mass $m>0$. For a real smooth compactly supported test function $f$, let $Z_L(f)=\int f(x)[a_L(x)^2-\mathbb E a_L(x)^2]\,d^4x$. For $f\ne0$, the unscaled centered square has no tight law. Its variance satisfies $\operatorname{Var}Z_L(f)/\log(L/m)\to c_\sigma\|f\|_2^2$ with $c_\sigma=S_\sigma^2/(4\pi^2N^2)$ (DS-B99q, DS-B98l, DS-B98m).

<!-- CLAIMS: C-002 -->
Define $\tau_L=\sqrt{\log(L/m)}$ for $L>m$. For every finite collection of test functions, $Z_L/\tau_L$ converges jointly in law to a centered Gaussian family with covariance $c_\sigma\int f(x)h(x)\,d^4x$ on tests $f,h$. Such a Gaussian family is called white noise of intensity $c_\sigma$, since its covariance is a constant times the ordinary $L^2$ pairing. This convergence is joint with the original amplitude field on any finite set of test functions, and the two limiting Gaussian families are independent (DS-B98m).

## Proof by characteristic functions

<!-- CLAIMS: C-003 -->
Write $a_L=C_L^{1/2}W$ where $W$ is a real white noise of unit intensity. Let $M_f$ denote multiplication by $f$. The real symmetric Hilbert–Schmidt operator $C_L^{1/2}M_f C_L^{1/2}$ has real eigenvalues $\lambda_{i,L}$ and its centered quadratic form is $Z_L(f)=\sum_i\lambda_{i,L}(g_i^2-1)$ with independent normal coordinates $g_i$ of mean zero and variance one. In this expression the sum converges in mean square at each cutoff. Its operator norm is at most $\|f\|_\infty D_\sigma(0)/N$, uniformly in $L$. Hence, for $u_i=\lambda_{i,L}/\tau_L$, $\sup_i|u_i|\to0$ and $2\sum_i u_i^2\to c_\sigma\|f\|_2^2$ (DS-B98l, DS-B98m).

<!-- CLAIMS: C-004 -->
For scalar argument $t$ in the characteristic function, direct integration of one normal coordinate gives
$$
\log \mathbb E \exp[it\,u_i(g_i^2-1)]
  =-it\,u_i-\tfrac12\log(1-2it\,u_i)
  =-t^2 u_i^2+O_t(|u_i|^3).
$$

<!-- CLAIMS: C-005 -->
Use the continuous logarithm on the right half-plane. The scalar logarithms after cancellation of the linear terms are $O_t(u_i^2)$, so their sum is absolutely convergent for sufficiently large $L$. Mean-square convergence of the quadratic form justifies passage from finite characteristic products. The sum of remainders is bounded by an argument-dependent constant times $\sup_i|u_i|\sum_i u_i^2$, which tends to zero. Thus the characteristic function tends to that of a Gaussian with the stated variance. Replacing $f$ by any real linear combination of test functions proves the finite-collection statement and identifies the covariance by polarization (DS-B98m).

<!-- CLAIMS: C-006 -->
For a real test $g$, expand the linear field $a_L(g)$ in the same Gaussian coordinates, say $\sum_i v_i g_i$, including a basis in the kernel of the quadratic operator. The sum $\sum_i v_i^2$ is the variance $\langle g,C_Lg\rangle$ and converges by Fourier dominated convergence. For the joint characteristic function at arguments $t$ and $1$, direct Gaussian integration adds $-v_i^2/[2(1-2it u_i)]$ to each logarithm above. Its difference from $-v_i^2/2$ is bounded by $|t|\sup_j|u_j|\,v_i^2$. The extra logarithms are bounded by a constant times $v_i^2$. The linear series converges in mean square, and summing the displayed error gives zero in the limit. Real linear combinations on both families then give the stated joint convergence and independence (DS-B98m).

## Finite Fourier benchmark and consequence for matching

<!-- CLAIMS: C-007 -->
Check the exact finite characteristic functions on a periodic box of side $2\pi$, volume $\mathcal V=(2\pi)^4$, for the constant test $1/\sqrt{\mathcal V}$. With a spherical cutoff $|n|\le L$ on the integer modes, each real Fourier coordinate has coefficient $D_\sigma(|n|^2)/(N\sqrt{\mathcal V})$. A nonzero opposite-momentum pair gives two independent real modes. The zero mode has one. The replays use the reference $m=0.5$, $N=3$. Its spectral density in $d\ell$, with $\ell=\log(\nu/(4m^2))$, is $I/[\pi(R^2+I^2)]$, where $\beta=(1-e^{-\ell})^{1/2}$, $I=\beta^3/(8\pi)$ and $R=.02-.05 e^{-\ell}-\beta^2[-2+\beta(\ell+2\log(1+\beta))]/(8\pi^2)$. At radius $16$ the variance is approximately $8.324987666759$. At argument one and after dividing by the exact finite standard deviation, the logarithm of the characteristic function is approximately $-0.499960432461-0.002651767637i$. This uses the exact finite standard deviation for the check. The limit theorem uses $\tau_L$ and follows from the continuum variance estimate (DS-B99q, DS-B98l, DS-B98m).

<!-- CLAIMS: C-008 -->
The rescaled amplitude square has a limit in this tested sense, as a new field statistically independent of the original Gaussian amplitude. It does not provide the unscaled product needed by $\chi=\sigma^2+\pi^2-m^2$ in the existing invariant matching action. Rescaling that entire polynomial by $\tau_L^{-1}$ multiplies its linearization $2m(\sigma-m)$ at the reference by the same vanishing factor. The quadratic effect of an existing term proportional to $\langle\chi,R\chi\rangle$ would then be reduced by $\tau_L^{-2}$ if its matching operator $R$ were held fixed. This quantifies why the rescaling alone cannot carry over the existing gap and Hessian conditions into an interacting continuum (DS-B98d, DS-B98k, DS-B98m).
