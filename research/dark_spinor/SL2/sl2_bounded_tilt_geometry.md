# What a bounded matter weight can change in raw SL2 geometry refinement

## Product reference and compact cylinder

<!-- CLAIMS: C-001 -->
Let $h$ denote the lattice spacing. At each site take a time-gauge coframe $E=\bigl(\begin{smallmatrix}s&\beta^\mathsf T\\0&B\end{smallmatrix}\bigr)$ with positive lapse $s$, three-component shift $\beta$, and a real $3$ by $3$ block $B$ of positive determinant. Use the positive product reference with one-site density proportional to $s^3e^{-\delta_h\|E\|^2/2}$, where $\|E\|$ is the Frobenius norm and $\delta_h>0$. At each link take $\mathrm{SL}(2,\mathbb C)$ with an independent normalized Haar-damped probability using $e^{-\epsilon_h\cosh r}$, $\epsilon_h>0$. Here $r$ is its Cartan radial rapidity and the angular factors are compact. The radial Haar factor is proportional to $\sinh^2 r\,dr$ in the stated convention. Both damping parameters approach zero. Fix finitely many tracked raw coframe and link coordinates as the mesh is refined (DS-G98t, DS-B98x).

<!-- CLAIMS: C-002 -->
The scaled squared coframe norm $\delta_h\|E\|^2$ has the chi-square law with sixteen degrees of freedom. After scaling, the lapse is distributed as the length of four standard normal coordinates, and the remaining entries supply twelve squares. Conditioning the spatial determinant to be positive preserves the norm law, since a column reflection interchanges the determinant signs without changing the norm. For every fixed radius $R>0$ this gives
$$
\mathbb P_{\mathrm{ref}}(\|E\|\le R)
   \sim \frac{(R^2/2)^8}{8!}\,\delta_h^8 .
$$

<!-- CLAIMS: C-003 -->
For a link, put $y=\epsilon_h\cosh r$ in its normalizer. The scaled denominator is $\int_{\epsilon_h}^\infty e^{-y}\sqrt{y^2-\epsilon_h^2}\,dy\to1$ by dominated convergence, since the integrand is bounded by $y e^{-y}$. The numerator for a compact rapidity bound $r\le L$ tends to $\int_0^L\sinh^2 r\,dr=\sinh(2L)/4-L/2$. Hence
$$
\mathbb P_{\mathrm{ref}}(r\le L)\sim
  \epsilon_h^2\bigl(\sinh(2L)/4-L/2\bigr)
$$
for fixed $L>0$. A compact set of raw coframe and link coordinates is contained in some set with bounded $\|E\|$ and $r$. Independence in the reference therefore gives an upper bound $O(\delta_h^{8p}\epsilon_h^{2q})$ for a compact cylinder of $p$ distinct coframes and $q$ distinct links (DS-G98t, DS-B98x).

## Necessary normalization for a bounded matter tilt

<!-- CLAIMS: C-004 -->
Write the normalized complex weight as $e^{iS_h}W_h/Z_h$, where $S_h$ is a real geometry phase, $Z_h\ne0$ is the normalizer obtained by integrating this weight against the positive reference, and $|W_h|\le1$. For instance, if a conditional pair probability law is chosen at each geometry and its added matter action is a nonnegative smoothed quartic, integrating its Boltzmann factor produces such a $W_h$. The conditional probability must already be normalized at each geometry for this bound. This condition is an assumption on the coupled weight. The argument does not bound an unnormalized fermion determinant by one (DS-B98t, DS-B98x).

<!-- CLAIMS: C-005 -->
For the normalized marginal $\mathcal P_h$ on the tracked coordinates and any measurable cylinder $A$, its total variation satisfies
$$
|\mathcal P_h|(A)\le \frac{\mathbb P_{\rm ref}(A)}{|Z_h|}.
$$

<!-- CLAIMS: C-006 -->
Suppose these total variations were uniformly tight as the mesh is refined. Take a fixed compact subset of the tracked-coordinate space with variation at most one half outside it. Since $\mathcal P_h$ has total mass one, the variation on the compact subset is at least one half. Its preimage is the required cylinder. Applying the bound to that compact cylinder yields the necessary condition
$$
|Z_h|=O(\delta_h^{8p}\epsilon_h^{2q})
$$
for any such $p,q$ tracked coordinates that remain tight. In particular any bounded conditioned matter weight with a normalizer bounded away from zero leaves the unscaled raw marginals escaping every fixed compact. The condition does not determine whether a correlated matter weight realizes a sufficiently small nonzero normalizer, or whether a rescaled distributional geometry has a limit (DS-B98x).

## Application and numerical check

<!-- CLAIMS: C-007 -->
In the previously calculated normalized pure-geometry phase limit the normalizer has a nonzero modulus. A decoupled positive spatially smoothed pair factor of the type whose continuum normalization stays positive multiplies this normalizer by its own positive normalization. The positive scalar matter normalization cancels from the normalized raw geometry marginal at every finite mesh. The raw coordinates of the decoupled extension still escape compact sets. A coupled construction would have to resolve the normalization condition above or give a precise alternative to raw-coordinate tightness (DS-G98t, DS-B98t, DS-B98x).

<!-- CLAIMS: C-008 -->
For one coframe and one link with unit bounds $R=L=1$, the coefficient of the reference compact probability divided by $\delta_h^8\epsilon_h^2$ tends to approximately $3.940304729757\times10^{-8}$. At $\delta_h=\epsilon_h=10^{-3}$ the ratio is approximately $3.933333033175\times10^{-8}$. Rust and Wolfram verify the two finite probabilities and the limiting coefficient. The result identifies a separate geometry requirement for four-dimensional refinement. It concerns the raw coframe and link variables and bounded matter factors in the specified damped product law (DS-B98x).
