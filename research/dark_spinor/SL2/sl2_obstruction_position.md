# SL2 obstruction recalculation II. Position-space heat kernel

## A different regulator on the amplitude covariance

<!-- CLAIMS: C-001 -->
Take the flat amplitude covariance specified by the positive SL2 measure $\mu$ in squared spectral mass $\nu\ge4m^2$ with total weight $S>0$ and Gaussian component count $N$. Use the heat regulator $e^{-\epsilon |p|^2}$ on the covariance, where $\epsilon>0$ has units of length squared. This corresponds to half that heat time on each field. Put $W(u)=\int e^{-u\nu}\,d\mu(\nu)$ for $u\ge0$. It is nonnegative, bounded by $S$, and $W(u)\to S$ as $u\downarrow0$ (DS-B99q, DS-B98q).

<!-- CLAIMS: C-002 -->
At separation of length $r=|z|$, insert $1/(|p|^2+\nu)=\int_0^\infty e^{-u(|p|^2+\nu)}\,du$ and carry out the four Fourier Gaussian integrals. With Fourier inverse normalized by $(2\pi)^{-4}$, the covariance is
$$
C_\epsilon(r)=\frac1{16\pi^2N}\int_\epsilon^\infty
 \frac{W(u-\epsilon)}{u^2}\exp\!\left(-\frac{r^2}{4u}\right)\,du .
$$

<!-- CLAIMS: C-003 -->
Replacing $W$ by the constant $S$ yields $S(1-e^{-r^2/(4\epsilon)})/(4\pi^2 N r^2)$. This is an upper bound. For any $\eta\in(0,S)$, choose $T>0$ with $W(v)\ge S-\eta$ for $0\le v\le T$. Keeping only that heat-time interval gives the same expression with $S-\eta$, minus a remainder uniformly bounded by $(S-\eta)/(16\pi^2NT)$. This comparison derives the leading position-space singularity from the local heat kernel (DS-B98q).

## The contact divergence from short separations

<!-- CLAIMS: C-004 -->
For a nonzero real Schwartz test $f$, put $h(z)=\int f(x)f(x-z)\,d^4x$. This autocorrelation is continuous, with $h(0)=\|f\|_2^2>0$. Wick contraction of centered squares gives the variance $2\int h(z) C_\epsilon(|z|)^2\,d^4z$. Its contribution outside any fixed ball about the origin stays bounded by the upper bound $C_\epsilon(r)\le S/(4\pi^2 N r^2)$ and the rapid decay of $h$. Within a small ball sandwich $h$ between $h(0)$ plus or minus an arbitrarily small constant. In the same ball the bounded remainder in the covariance comparison contributes a uniformly bounded error to the integral of the square, since $r^{-2}$ is locally integrable in four dimensions (DS-B98q).

<!-- CLAIMS: C-005 -->
The remaining radial integral is proportional to
$$
\int_0^\delta (1-e^{-r^2/(4\epsilon)})^2\,\frac{dr}{r}
=\log(\delta/\sqrt\epsilon)+O(1)
$$
for any fixed $\delta>0$. The difference from the sharp inner radius $\sqrt\epsilon$ has bounded integral after the substitution $r=\sqrt\epsilon\,y$. Sending the comparison errors to zero yields
$$
\lim_{\epsilon\downarrow0}
 \frac{\operatorname{Var}Z_\epsilon(f)}{\log(1/(m\sqrt\epsilon))}
=\frac{S^2}{4\pi^2N^2}\|f\|_2^2.
$$

<!-- CLAIMS: C-006 -->
Here $Z_\epsilon(f)$ is the smeared heat-regulated square minus its mean. This proof uses the position-space contact singularity and does not assume a sharp momentum-cutoff estimate (DS-B98q).

## Characteristic-function test for tightness

<!-- CLAIMS: C-007 -->
Use real Gaussian white noise to represent $Z_\epsilon$ as the centered quadratic form of $C_\epsilon^{1/2}M_f C_\epsilon^{1/2}$, where $M_f$ multiplies by $f$ and $C_\epsilon$ acts by its Fourier covariance. If $\lambda_{\epsilon,i}$ are its eigenvalues, their absolute values are uniformly bounded by $D(0)\|f\|_\infty/N$, with $D(0)=\int\nu^{-1}d\mu(\nu)$. The variance equals $2\sum_i\lambda_{\epsilon,i}^2$. For real argument $t$, the logarithm of the characteristic-function modulus is $-\tfrac14\sum_i\log(1+4t^2\lambda_{\epsilon,i}^2)$. This follows from the elementary Gaussian integral of a single centered square and extends to the mean-square sum by convergence of finite products. For any $t\ne0$, if $|\lambda_{\epsilon,i}|\le B_0$, then $\log(1+4t^2\lambda^2)\ge4t^2\lambda^2/(1+4t^2 B_0^2)$. The divergent sum of squares forces the logarithm of the modulus to tend to minus infinity. Deterministic shifts multiply the characteristic function by a phase. A subsequential probability law would have a characteristic function continuous at zero, whereas the moduli tend to zero at every nonzero argument and are one at zero. The heat-regulated squared field therefore has no limiting law after deterministic centering in this Gaussian model (DS-B98q).

## Numerical position-space replay

<!-- CLAIMS: C-008 -->
For the unit-normalized test $f(x)=\pi^{-1}e^{-|x|^2/2}$, its autocorrelation is $e^{-|z|^2/4}$. The spatial Gaussian integral leaves
$$
\operatorname{Var} Z_\epsilon(f)=\frac1{8\pi^2N^2}
  \int_\epsilon^\infty du\int_\epsilon^\infty dv\,
  \frac{W(u-\epsilon)W(v-\epsilon)}{(uv+u+v)^2}.
$$

<!-- CLAIMS: C-009 -->
Use $m=0.5$, $N=3$ and the project density $I/[\pi(R^2+I^2)]$ in $d\ell$ where $\ell=\log(\nu/(4m^2))$, $\beta=\sqrt{1-e^{-\ell}}$, $I=\beta^3/(8\pi)$ and $R=.02-.05e^{-\ell}-\beta^2[-2+\beta(\ell+2\log(1+\beta))]/(8\pi^2)$. The test variance is approximately $0.135742495$ at $\epsilon=0.25$ and $2.256408641$ at $\epsilon=1/64$. The coefficient of the logarithm for this test is about $13.55525961$ (DS-B99q, DS-B98q).
