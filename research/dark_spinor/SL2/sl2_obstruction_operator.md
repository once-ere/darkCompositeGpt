# SL2 obstruction recalculation IV. Dirichlet covariance bracketing

## Localized covariance operator

<!-- CLAIMS: C-001 -->
Use the amplitude covariance operator $C=D(-\Delta)/N$ on flat Euclidean $\mathbb R^4$, or on a flat four-torus for the finite-volume version. Its symbol is $D(|p|^2)/N$ where $D(s)=\int_{4m^2}^\infty(s+\nu)^{-1}d\mu(\nu)$, $\mu$ is the prescribed positive spectral measure of finite total weight $S$, and $N$ is fixed. Choose a finite $\nu_*>4m^2$ with partial weight $S_*=\mu([4m^2,\nu_*])>0$. Directly from the positive integral,
$$
C\ \ge\ \frac{S_*}{N}(-\Delta+\nu_*)^{-1}.
$$

<!-- CLAIMS: C-002 -->
The inequality means that the quadratic form of the difference is nonnegative. Take a real nonnegative smooth test $f$ of compact support that is at least one on a cube $U$ of side $d$. Any nonzero nonnegative smooth compactly supported test can be rescaled by a constant to meet this condition on some cube. Let $M_{\sqrt f}$ be multiplication by $\sqrt f$ and $K=M_{\sqrt f} C M_{\sqrt f}$ (DS-B99q, DS-B98s).

<!-- CLAIMS: C-003 -->
Pick a sharp Fourier cutoff or a heat cutoff and let $C_L$ denote the corresponding covariance. The localized cutoff $K_L=M_{\sqrt f}C_L M_{\sqrt f}$ is compact since the cutoff covariance kernel is square-integrable in the separation and the localization has finite volume. Also $K_L\to K$ in operator norm. For a sharp cutoff the outer symbol is bounded by $S/(NL^2)$. For the heat covariance $C_\epsilon=e^{\epsilon\Delta}C$, the symbol difference is bounded by $\epsilon S/N$ using $1-e^{-\epsilon s}\le\epsilon s$. Thus $K$ is a positive compact operator (DS-B98s).

## Lower bound on every localized eigenvalue

<!-- CLAIMS: C-004 -->
Let $R_U=(-\Delta_U^{\rm D}+\nu_*)^{-1}$ be the Dirichlet resolvent on $U$, with functions zero on its boundary. For $v$ supported in $U$, compare the resolvents by their quadratic variational formula. The full-space expression is the supremum over $w$ of $2\operatorname{Re}\langle v,w\rangle-\int(|\nabla w|^2+\nu_*|w|^2)$. Restricting the admissible $w$ to the zero extensions of functions in $H^1_0(U)$ gives the Dirichlet expression. This proves $\langle v,(-\Delta+\nu_*)^{-1}v\rangle\ge\langle v,R_Uv\rangle$ (DS-B98s).

<!-- CLAIMS: C-005 -->
Take $E_j$ to be the span of the first $j$ Dirichlet eigenfunctions ordered by increasing eigenvalue, and use the subspace of zero-extended $v/\sqrt f$ for $v\in E_j$ in the variational characterization of the eigenvalues of $K$. The latter vectors have norm at most $\|v\|_2$ because $f\ge1$ on $U$. The Dirichlet lower bound therefore gives
$$
\lambda_j(K)\ \ge\
\frac{S_*}{N(\nu_*+\lambda_j^{\rm D})}.
$$

<!-- CLAIMS: C-006 -->
The eigenvalues of the four-dimensional cube Laplacian are $\lambda^{\rm D}=\pi^2(n_1^2+n_2^2+n_3^2+n_4^2)/d^2$ with positive integers $n_i$. For example, group the tuples with $2^r\le n_i<2^{r+1}$ for all four coordinates. Their count is $2^{4r}$ and every summand $(\nu_*+\lambda^{\rm D})^{-2}$ is bounded below by a fixed constant times $2^{-4r}$. Thus $\sum_j\lambda_j(K)^2=\infty$. The argument uses a local Dirichlet comparison and does not use a Fourier convolution for the square or a position-space estimate at the diagonal (DS-B98s).

## Failure of the cutoff square

<!-- CLAIMS: C-007 -->
The nonzero eigenvalues of $K_L$ are those of $C_L^{1/2}M_f C_L^{1/2}$, since the two operators have the form $AA^\dagger$ and $A^\dagger A$. These are the weights of independent centered normal squares in the Gaussian random variable obtained by smearing $a_L^2-\mathbb E a_L^2$ with $f$. At each cutoff its variance is $2\sum_j\lambda_j(K_L)^2$. Norm convergence and the eigenvalue variational formula imply convergence of each fixed eigenvalue. Since the uncut squared eigenvalues are nonsummable, the cutoff sums of squares diverge. The logarithm of the characteristic modulus at argument $t\ne0$ is $-\tfrac14\sum_j\log(1+4t^2\lambda_j(K_L)^2)$. Uniform boundedness of the operator norms bounds this above by a negative constant times the sum of squares. The modulus therefore tends to zero for every nonzero $t$, including after a deterministic shift. No subsequence can converge to a probability law, whose characteristic function must be continuous at zero (DS-B98s).

## Numerical bracket on the torus

<!-- CLAIMS: C-008 -->
Take a torus of side $2\pi$, a cube of side $\pi$, and the normalized Dirichlet ground state $\prod_i\sqrt{2/\pi}\cos x_i$ on the cube centered at the origin, extended by zero outside. Choose the localization $f=\mathbf1_U$ for this finite calculation. The underlying inequality only needs $f\ge1$ on $U$ and also holds for a smooth test with that property. Use $m=0.5$, $N=3$, $\nu_*=4$ and the amplitude density $I/[\pi(R^2+I^2)]$ in $d\ell$ with $\ell=\log[\nu/(4m^2)]$, $\beta=\sqrt{1-e^{-\ell}}$, $I=\beta^3/(8\pi)$ and $R=.02-.05e^{-\ell}-\beta^2[-2+\beta(\ell+2\log(1+\beta))]/(8\pi^2)$. The partial spectral weight is about $20.17659617$. The Dirichlet lower bound for the first Rayleigh quotient of the uncut localized covariance is about $0.8406915070$. Evaluating the cutoff Rayleigh quotient directly with Fourier coordinates $|k_i|\le8$ gives about $1.9255269059$. Summing the first four-dimensional Dirichlet box with $1\le n_i\le8$ gives about $37.61824435$ for the contribution of those Dirichlet terms to the lower bound on the uncut squared-eigenvalue sum. The analytical bracketing supplies divergence as more eigenvalues are retained. It is a statement about the prescribed Gaussian model at fixed $N$ (DS-B99q, DS-B98s).
