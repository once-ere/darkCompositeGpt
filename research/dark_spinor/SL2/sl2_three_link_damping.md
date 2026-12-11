# Product-scale damping under repeated SL2 link subdivision

## Regulated chain and coarse density

<!-- CLAIMS: C-001 -->
Let $G=\mathrm{SL}(2,\mathbb C)$ be the complex two-by-two determinant-one group. Its proper orthochronous Lorentz representation is $L$. Write $u=(1,0,0,0)$ for the future unit timelike vector and $x\cdot y=x^{\mathsf T}\operatorname{diag}(1,-1,-1,-1)y$. Take three consecutive oriented fine links $U_1,U_2,U_3\in G$ with coarse transporter $V=U_1U_2U_3$. The fine action is the coarse action evaluated on this product. The two inserted vertices have a normalized integral over bounded coframe metric data and have no separate action term. Work in local time gauge, which aligns each coframe's unit time column with $u$. Denote the boost rapidity of a link $W$ by $r_W\ge0$, defined by $\cosh r_W=u\cdot L(W)u$. Normalize Haar measure $dH$ with radial density $\sinh^2r\,dr$ and angular measure of mass one (DS-G97f, DS-G97n, DS-G97o).

<!-- CLAIMS: C-002 -->
Damp fine link $U_i$ by $\exp[-\epsilon_i\cosh r_{U_i}]$ for positive $\epsilon_i$. For a single link, set $J_\epsilon=\int_0^\infty \sinh^2r\,e^{-\epsilon\cosh r}dr$. Integrate the fine links at fixed $V$ and divide by $J_{\epsilon_2}J_{\epsilon_3}$. Haar invariance gives the resulting factor relative to coarse Haar measure,
$$
F(V)=\mathbb E\!\left[\exp\!\left(-\epsilon_1\cosh r_{V(U_2U_3)^{-1}}\right)\right],
$$
where $U_2,U_3$ are independent with respective probability densities $e^{-\epsilon_i\cosh r_{U_i}}dH(U_i)/J_{\epsilon_i}$. The unchanged oscillatory action phase multiplies this factor. These are probability averages of the damping factors (DS-G97m, DS-G97n, DS-G97o).

## The product-scale limit

<!-- CLAIMS: C-003 -->
Put $Y_i=\epsilon_i\cosh r_{U_i}$ for $i=2,3$. Substitution in Haar radial measure gives density proportional to $\sqrt{Y_i^2-\epsilon_i^2}e^{-Y_i}$ on $Y_i\geq\epsilon_i$. Its probability density converges in integrated absolute difference to $y e^{-y}$ on $y>0$. Let $X$ be the cosine of the relative direction entering the product of the second and third boosts. Their angular Haar measures make $X$ uniform on $[-1,1]$, independent of the two boost sizes. The time component of the product normal is
$$
\cosh r_{U_2U_3}=\cosh r_{U_2}\cosh r_{U_3}+\sinh r_{U_2}\sinh r_{U_3}X.
$$
Each link can be sampled as a rotation, a boost along a fixed axis, and a second rotation, with the two rotations independently uniform. The relative cosine depends on the middle product of rotations. The rightmost rotation of the third link is independent of that product and of both boost sizes. It makes the spatial direction of the inverse product uniform even conditional on those data. If $r=r_V$, the same composition with $V$ introduces another independent polar cosine $Z$ uniform on $[-1,1]$. Thus as $\epsilon_2,\epsilon_3\to0^+$ the variable $\epsilon_2\epsilon_3\cosh r_{V(U_2U_3)^{-1}}$ converges in distribution to
$$
Y_2Y_3(1+X)(\cosh r+\sinh r\,Z),
$$
using the limiting gamma densities $y e^{-y}$ for $Y_2,Y_3$. This follows by applying the product formula to the time and spatial components after multiplying them by $\epsilon_2\epsilon_3$. The scaled spatial length of the intermediate product is the square root of the squared scaled time component minus $\epsilon_2^2\epsilon_3^2$, so it has the same limit as the scaled time component (DS-G97m, DS-G97o).

<!-- CLAIMS: C-004 -->
Let $b=\lim \epsilon_1/(\epsilon_2\epsilon_3)$ with $0\leq b<\infty$. The product $Y_2(1+X)$ has density $e^{-w/2}/2$ on $w>0$. This follows by integrating $y e^{-y}/(2y)$ over $y\geq w/2$. Averaging the exponential in $w$ first gives the limiting coarse factor
$$
F_b(r)=\frac12\int_{-1}^1 dz\int_0^\infty
 \frac{y e^{-y}\,dy}{1+2b y(\cosh r+\sinh r\,z)}.
$$
The angular integral can also be done as a logarithm, reducing this to one radial quadrature. The finite-regulator factors lie in $[0,1]$, so the limit applies inside compactly supported coarse observables with the shared action and coframe integration. When $b=0$ the density factor is one. When $b>0$, it is positive at $r=0$ and tends to zero as $r\to\infty$ by dominated convergence since $\cosh r+\sinh r\,z\to\infty$ for almost every $z$. This shape cannot be removed by a scalar (DS-G97o).

## Comparison with two-link subdivision

<!-- CLAIMS: C-005 -->
For example, take $\epsilon_2=\epsilon_3$ and $\epsilon_1=\epsilon_2\epsilon_3/2$. The first damping is negligible compared with either of the other dampings individually, but the product ratio is $b=1/2$. Its limiting coarse factors at $r=0$ and $r=2$ are approximately $0.403653$ and $0.228600$. The figure compares the limiting shape with finite damping. A first damping asymptotically negligible relative to the product of the other two recovers the undamped coarse factor in this chain. This result concerns link subdivision with the pulled-back action. Compatibility with four-dimensional cell refinement and the interacting continuum limit are NOT COMPUTED here (DS-G97n, DS-G97o).
