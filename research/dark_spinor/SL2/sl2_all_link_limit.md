# All-link SL2 plaquette phase under four-dimensional refinement

## Measure and action

<!-- CLAIMS: C-001 -->
Take a periodic unit box in four dimensions, spacing $h=1/N$ for integer $N\ge4$. Integrate every positive-oriented link $U$ in $\mathrm{SL}(2,\mathbb C)$ against the probability with density proportional to $e^{-\epsilon\cosh r}$ with respect to Haar measure, where $r\ge0$ is the boost rapidity and the two compact rotation integrals have mass one. Draw every coframe independently from the compactly supported time-gauge law
$$
 E=\begin{pmatrix}1+u_0&\boldsymbol\beta^{\mathsf T}\\0&I_3+C\end{pmatrix}.
$$
All thirteen coordinates in $u_0$, the three-component shift $\boldsymbol\beta$, and the $3\times3$ matrix $C$ are independent uniform random variables on $[-1/10,1/10]$. This law has a density in all thirteen time-gauge coordinates. Its coframes are invertible since the operator norm of $C$ is at most $3/10$. The construction prescribes a probability for coframes and uses the positive link normalization.

<!-- CLAIMS: C-002 -->
For a face $(x,\mu,\nu)$ with $\mu<\nu$, let $P=U_{x\mu}U_{x+h\hat\mu,\nu}U_{x+h\hat\nu,\mu}^{-1}U_{x\nu}^{-1}$, with $\hat\mu$ the coordinate unit vector in direction $\mu$. Write $L(P)$ for its Lorentz matrix, $F=E^{-1}$ for the inverse coframe, and $c_{\mu\nu,ab}=\det E(F^\mu_a F^\nu_b-F^\mu_b F^\nu_a)$ for the signed complementary minor of $E$. The vector $a_{\mu\nu}$ consists of the three components $c_{\mu\nu,0i}$ and $b_{\mu\nu}$ consists of the three components $c_{\mu\nu,ij}$ with $1\le i<j\le3$. The vectors $X(P)$ and $R(P)$ consist respectively of $L(P)^0_i+L(P)^i_0$ and $L(P)^i_j-L(P)^j_i$ in the same order. Use the Einstein–Cartan curvature phase in the DS-G97f convention, with matter and the cosmological term omitted. Its action is $S_h=h^2\sum_x Y_x/(2\kappa_h)$, where $Y_x$ is the sum over the six faces rooted at $x$ of $a_{\mu\nu}\cdot X(P)+b_{\mu\nu}\cdot R(P)$. The coupling $\kappa_h$ enters the action through its reciprocal, $1/\kappa_h$ (DS-G97f, DS-G97s).

## Shared links and the variance

<!-- CLAIMS: C-003 -->
Let $m=\mathbb E\cosh r$ and $M=\mathbb E\sinh^2r$ under the one-link probability. For two independent products with radial cosines $c,d$, the cosine of their product is $cd+\sqrt{c^2-1}\sqrt{d^2-1}\,u$, with $u$ uniform on $[-1,1]$. Averaging $(4\cosh^2r-1)/3$ over $u$ factorizes. The four-link face therefore has radial second moment $M_4=\tfrac34[(1+4M/3)^4-1]$. Rotational averaging gives component variances $2M_4/3$ and $2/3+2M_4/9$ respectively for $X$ and $R$ (DS-G97r, DS-G97s).

<!-- CLAIMS: C-004 -->
Let $P_0$ be the projector onto the time direction. Each omitted link has mean Lorentz matrix $mP_0$ in either orientation. Conditional on the first link, the mean boost vector is $m^3 L(U_{x\mu})^i_0$ in component $i$. Conditional on the last positive-oriented link, it is $-m^3L(U_{x\nu})^i_0$ because the face uses its inverse. With a middle link held fixed, the projector appears on both sides. Only the time–time matrix entry survives and it contributes zero to $X$ and $R$. The rotational conditional mean is also zero for either endpoint. Subtract these one-link conditional means from each face variable. Distinct face residuals are uncorrelated because distinct plaquettes share at most one link, and their remaining links are independent after conditioning on that link. The endpoint projections of any shared link occur only at the same root. Consequently distinct roots are uncorrelated conditional on the coframes (DS-G97s).

<!-- CLAIMS: C-005 -->
Define $A=\sum_{\mu<\nu}|a_{\mu\nu}|^2$, $B=\sum_{\mu<\nu}|b_{\mu\nu}|^2$, and $D=\sum_\mu |\sum_{\nu>\mu}a_{\mu\nu}-\sum_{\rho<\mu}a_{\rho\mu}|^2$. The sum of the face variances minus their endpoint projection variances gives the residual contribution. Adding the variance of the combined endpoint projections yields the exact conditional site variance
$$
 v_\epsilon(E)=\left(\frac{2M_4}{3}-\frac{2m^6M}{3}\right)A+\left(\frac23+\frac{2M_4}{9}\right)B+\frac{m^6M}{3}D.
$$
The scaled radial moments converge to $\epsilon m\to2$ and $\epsilon^2M\to6$. Thus $\epsilon^8v_\epsilon\to1792A+(2048/3)B+128D$. This calculation retains all shared-edge covariances (DS-G97m, DS-G97s).

## Joint limit

<!-- CLAIMS: C-006 -->
Set $\kappa_h=\bar\kappa\epsilon_h^{-4}$ with fixed $\bar\kappa>0$ and any positive $\epsilon_h\to0$. Each random variable $\epsilon_h^4Y_x$ depends on the coframe at its root and the links of its six faces. Two sets of roots are independent when they use disjoint random inputs. This gives a graph on the roots of uniformly bounded degree, joining roots with a common input. The scaled Lorentz matrix entries of one link have uniformly bounded moments of every fixed order, by the exponential tail of $\epsilon_h\cosh r$. The bounded coframe coefficients then give the same moment bound for the scaled $Y_x$. Joint cumulants, the coefficients of the logarithm of the formal moment-generating series, vanish when the inputs split into independent sets. There are only $O(h^{-4})$ connected ordered root tuples of each fixed length $k$. The cumulant of order $k\ge3$ of $S_h$ is therefore $O(h^{2k-4})$. Its mean is zero, and the variance tends to $\sigma^2=\mathbb E[1792A+(2048/3)B+128D]/(4\bar\kappa^2)$. The method of moments gives a centered Gaussian limit since the Gaussian is determined by its moments. The bounded continuous function $s\mapsto e^{is}$ then gives $\lim_{h\to0}\mathbb E e^{iS_h}=e^{-\sigma^2/2}$ (DS-G97m, DS-G97s).

<!-- CLAIMS: C-007 -->
For the specified uniform coframe law, $\mathbb E(A,B,D)=(15201/5000,30603/10000,15201/2500)$. With $\bar\kappa=32$, the limiting variance is $40603/20000$ and the normalized phase integral is $0.36237525066948$ (DS-G97s). The graph shows radial quadrature evaluations of the exact finite-spacing variance formula for $\epsilon_h=h$.

<!-- CLAIMS: C-008 -->
![Variance of the phase along the scaled-coupling refinement.](sl2_all_link_limit_figure.pdf)

<!-- CLAIMS: C-009 -->
The interacting continuum at fixed physical coupling and the continuum of normalized metric or matter correlation functions remain open. The expectation evaluated here is normalized by the positive product measure before insertion of the oscillatory phase. The proof allows all fine links and a density in every time-gauge coframe coordinate for the specified probability.
