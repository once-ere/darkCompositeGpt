# Continuum distributions of centered volume and curvature in the tuned phase limit

## Lattice observables and scaling

<!-- CLAIMS: C-001 -->
Take a four-dimensional unit torus with spacing $h=1/n$. Each time-gauge coframe is $E=\bigl(\begin{smallmatrix}s&\beta^{\mathsf T}\\0&B\end{smallmatrix}\bigr)$, with $s>0$ and $\det B>0$. Use the independent positive probability at each site proportional to $s^3e^{-\delta_h\|E\|^2/2}$ in its thirteen entries, with $\delta_h\downarrow0$ and Euclidean norm $\|\cdot\|$. Sample all links independently of one another and of the coframes, with positive probability proportional to $e^{-\epsilon_h\cosh r}$ times Haar measure on $\mathrm{SL}(2,\mathbb C)$, with $\epsilon_h\downarrow0$ and boost rapidity $r$. Write $E_*=\sqrt{\delta_h}E$. Let $Y_x$ be the curvature contraction at root $x$ for $E_*$, obtained by summing the six face contractions of the signed complementary coframe minors with the Lorentz plaquette boost and rotation coefficients. Put $V_x=\det E_{*,x}$. Its mean is $3$ and its variance is $15$ for this Gaussian coframe law (DS-G97s, DS-G98t, DS-G98u).

<!-- CLAIMS: C-002 -->
For a real smooth test function $f$ on the torus, define lattice distributions $C_h(f)=h^2\sum_x f(x)\epsilon_h^4Y_x$ and $W_h(f)=h^2\sum_x f(x)(V_x-3)$. These are, respectively, the scaled curvature contraction and the centered volume fluctuation. The action uses $\kappa_h=\bar\kappa/(\delta_h\epsilon_h^4)$, with $\bar\kappa>0$ fixed. If $\Lambda_h$ is its cosmological parameter, define $z_h=h^2\Lambda_h\epsilon_h^4/\delta_h$ and assume $z_h\to z$ finite. After subtracting the deterministic cosmological mean, the action is $a C_h(1)-b_h W_h(1)$ for $a=1/(2\bar\kappa)$ and $b_h=z_h/\bar\kappa$. Subtracting a deterministic phase does not affect the normalized complex measure (DS-G98t, DS-G98u).

## Convergence of the random distributions

<!-- CLAIMS: C-003 -->
Under the positive reference, each scaled curvature contraction has mean zero conditional on the coframes. Distinct roots are uncorrelated: different faces share at most one link for $n\ge4$, and the one-link conditional projections of a face boost term belong only to its two endpoint links at the root. Its rotation projections vanish. The cross covariance between curvature and volume also vanishes by the conditional mean. The single-site variances converge to $\sigma_C^2=73728$ and equal $\sigma_W^2=15$, respectively. The curvature constant is $1792\cdot18+(2048/3)\cdot54+128\cdot36$ from the boost, rotation and shared-link variances. Each order of moments is bounded uniformly in $h$, from the fixed Gaussian law of $E_*$ and the exponential tail of each scaled link radius. The inputs at different roots have a dependency graph of uniformly bounded degree (DS-G97s, DS-G98t, DS-G98u).

<!-- CLAIMS: C-004 -->
Consequently weighted sums with bounded smooth tests have joint cumulants of each order $j\ge3$ bounded by a constant times $h^{2j-4}$. A cumulant is the coefficient of the corresponding term in the formal logarithm of the moment series. It vanishes for any group of inputs that splits into independent parts. There are only $O(h^{-4})$ connected tuples of each fixed order in this graph. For order two the covariance is a Riemann sum and tends to $\sigma_C^2\int f g$ for curvature tests $f,g$, and $\sigma_W^2\int f g$ for volume tests. The mixed covariance is zero. Therefore every finite family of such pairings converges by the method of moments to pairings of two independent Gaussian white noises $C,W$. Here a white noise of variance $\sigma^2$ is a centered Gaussian linear functional on real tests with covariance $\sigma^2\int f g$ (DS-G98t, DS-G98u).

<!-- CLAIMS: C-005 -->
This convergence holds in the negative Sobolev space $H^{-p}(\mathbb T^4)$ for every $p>2$. The squared norm there is the sum of squared Fourier coefficients weighted by $(1+4\pi^2|k|^2)^{-p}$, with $k\in\mathbb Z^4$. For each Fourier mode, the second moments of $C_h,W_h$ are bounded independently of $h,k$, since discrete plane waves have modulus one and different roots are uncorrelated. Fix $p_0\in(2,p)$. The summability of $(1+|k|^2)^{-p_0}$ gives a uniform second moment in $H^{-p_0}$. Bounded balls in that norm are relatively compact in $H^{-p}$ because Fourier truncation leaves a uniformly small weighted tail. Hence the reference laws are tight in $H^{-p}$, and the limiting finite sets of Fourier pairings determine the unique limiting law. The white noises themselves have finite second moments in this norm by the same mode sum (DS-G98t, DS-G98u).

## The normalized oscillatory limit

<!-- CLAIMS: C-006 -->
For $b=z/\bar\kappa$, weight the limiting independent noises by $e^{i[a C(1)-b W(1)]}$ and divide by its mean. This is the weak limit of the normalized complex laws of $(C_h,W_h)$. The exponential depends on continuous zero-mode functionals in $H^{-p}$, has absolute value one, and the convergent $b_h$ gives uniform convergence of these weights on compact subsets. Weak convergence of the reference laws and tightness thus allow insertion of the phase against any bounded continuous test. The normalizing mean tends to the strictly positive value $\exp[-(\sigma_C^2 a^2+\sigma_W^2 b^2)/2]$ (DS-G98t, DS-G98u).

<!-- CLAIMS: C-007 -->
For real probes $f$ of curvature and $g$ of volume the limiting characteristic functional, meaning the complex expectation of $e^{i(C(f)+W(g))}$, is (DS-G98u).

<!-- CLAIMS: C-008 -->
$$
 \exp\!\left[-\frac{\sigma_C^2}{2}\|f\|_2^2-\frac{\sigma_W^2}{2}\|g\|_2^2
             -\sigma_C^2a\int f+\sigma_W^2 b\int g\right].
$$

<!-- CLAIMS: C-009 -->
Thus the covariance of the centered fluctuations stays Gaussian white, and the means of the two distributions are the constant imaginary densities $i\sigma_C^2 a$ and $-i\sigma_W^2 b$. The law is complex: at $f=-a,\ g=b$ constant its characteristic modulus is $\exp[(\sigma_C^2 a^2+\sigma_W^2 b^2)/2]>1$, whereas under any probability the modulus would be at most one (DS-G98u).

## Replay and scope

<!-- CLAIMS: C-010 -->
For the volume test $1+\cos(2\pi x_1)$ the reference variance is $45/2$ at every mesh with $n\ge4$. The third cumulant is $495/n^2$. The site third cumulant is $198$, from the first three raw moments $3,24,360$ of the product of the four independent chi lengths having dimensions $1,2,3,4$. With $\bar\kappa=32$, $z=16$, the real probes $f=t[-1/64+\cos(2\pi x_1)/64]$ and $g=t[1/2+\sin(2\pi x_2)/4]$ give log characteristic $3(464-333t)t/64$. Rust checks discrete moments and evaluates the source dependence, and Wolfram computes the chi moments and trigonometric integrals exactly (DS-G98t, DS-G98u).

<!-- CLAIMS: C-011 -->
![Real logarithm of the complex expectation for the selected real probes (DS-G98u).](sl2_volume_curvature_field_limit_figure.pdf)

<!-- CLAIMS: C-012 -->
This gives a continuum complex measure for two rescaled fluctuation fields at the specified running coupling. The unscaled one-site coframe and one-link marginals have variation tending to zero on compact sets. A continuum law for those variables, or additional interacting degrees of freedom such as fermions, remains unresolved (DS-G98t, DS-G98u).
