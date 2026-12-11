# A conditional four-dimensional continuum coframe action from SL2 links

## Refinement and interacting plaquettes

<!-- CLAIMS: C-001 -->
Work on the coordinate unit box $[0,1]^4$, with time as direction zero and spatial directions indexed by $j=1,2,3$. Use fine spacing $h=1/(2N)$ for an integer $N\ge2$. At every site choose a smooth conformal coframe $s(x)I_4$, with $I_4$ the identity and $s(x)>0$, and write $c(x)=s(x)^2$. The positive profile $c$ is bounded away from zero. The coframe maps coordinate components to Lorentz components. Integrate the time links whose four anchor indices are all even and between $2$ and $2N-2$. Keep all other transporters at the identity. Omit matter and set the cosmological term to zero. No face contains two integrated links since the anchors of time links in the same elementary face differ by one spatial lattice step. Each selected link still enters the curvature terms of its six incident fine plaquettes (DS-G97f, DS-G97p, DS-G97q).

<!-- CLAIMS: C-002 -->
Let $\kappa>0$ be the gravitational coupling and let $\hat{\boldsymbol j}$ be a unit spatial coordinate vector. The backward differences of squared coframe scales are $d_j(x)=c(x)-c(x-h\hat{\boldsymbol j})$. For one selected link the norm of the coefficient vector in its oscillatory phase is $g_x=h^2|\boldsymbol d(x)|/(2\kappa)$. Its angular integral depends on this norm alone. The nonnegative boost rapidity of the link is $r$, and $\epsilon>0$ is the damping parameter. Normalize angular Haar measures to mass one, with radial density $\sinh^2r\,dr$. Divide each integrated link by the zero-phase Haar integral $J_\epsilon=\int_0^\infty \sinh^2r\,e^{-\epsilon\cosh r}\,dr$ and remove the constant damping weights of the frozen links. With $\operatorname{sinc}(z)=\sin z/z$ extended to one at zero, the remaining phase-averaged factor per link is
$$
 F_\epsilon(g)=\frac{1}{J_\epsilon}\int_0^\infty
 \sinh^2r\,e^{-\epsilon\cosh r}\operatorname{sinc}^2(g\sinh r)\,dr .
$$
The normalized integral of all selected links is $Z_h[c]=\prod_x F_\epsilon(g_x)$, with the product over their anchors. This factorization retains every incident face of each integrated link (DS-G97h, DS-G97p, DS-G97q).

## Joint limit with smooth fluctuating coframes

<!-- CLAIMS: C-003 -->
Take $\epsilon=\lambda h$ with fixed $\lambda>0$. Under the normalized radial law, $y=\epsilon\cosh r$ tends to the probability density $y e^{-y}$ on $y>0$. The scaled moments satisfy $\epsilon^2\langle\sinh^2r\rangle\to6$ and $\epsilon^4\langle\sinh^4r\rangle$ stays bounded. These follow by integrating against $\sqrt{y^2-\epsilon^2}e^{-y}$ for $y\ge\epsilon$ and using the exponential tail. Expanding $1-\operatorname{sinc}^2 z=z^2/3+O(z^4)$ gives
$$
 -\log F_\epsilon(g_x)
 =\frac{g_x^2}{3}\langle\sinh^2r\rangle
 +O\bigl((g_x/\epsilon)^4\bigr).
$$
The remainder can be bounded for all real $z$ by a constant times $z^4$, so the moment bound controls the full rapidity integral. For any uniformly bounded smooth family of coframes with bounded first and second derivatives, $g_x=O(h^3)$ uniformly. The difference between the logarithm and the linear angular deficit contributes another $O(h^8)$ per anchor. The sum of the remainders over the $O(h^{-4})$ selected links tends to zero (DS-G97m, DS-G97q).

<!-- CLAIMS: C-004 -->
The square of the difference quotient tends uniformly to $|\nabla_{\rm sp} c|^2$, where $\nabla_{\rm sp}$ is the gradient in the three spatial directions. Anchor spacing $2h$ in all four directions produces a Riemann sum with volume element $16h^4$. Therefore
$$
 \lim_{h\to0^+}-\log Z_h[c]
 =\frac{1}{32\kappa^2\lambda^2}\int_{[0,1]^4}|\nabla_{\rm sp}c(x)|^2\,d^4x .
$$
This is a continuum contribution from the selected link integrations. The choice of time links accounts for the spatial gradient, and the coefficient depends on the specified joint damping ratio. The convergence is uniform on the stated smooth family. Consequently, for any fixed finite probability measure on such a family, the normalized weight $Z_h[c]$ can be integrated over the fluctuating profiles before taking the limit (DS-G97q).

## Example and scope

<!-- CLAIMS: C-005 -->
Set $\kappa=1$ and $c(x)=1+A\sin(2\pi x_1)$, where the conformal amplitude $A$ is uniformly distributed on $[0,0.2]$. For fixed $A$ the limiting action is $\pi^2A^2/(16\lambda^2)$ by direct integration of the spatial gradient. At $\lambda=1$ and $A=0.2$ it is approximately $0.0246740$. Averaging the normalized weight over $A$ at $\lambda=1$ gives about $0.99183585$. The numerical figure compares the finite refinements at three values of $\lambda$ with their continuum contributions. This continuum limit is for the prescribed family of coframes and the subset of links whose faces do not overlap. Simultaneous integration of the remaining links and all coframe modes, and the interacting dynamical continuum limit, are NOT COMPUTED here (DS-G97q).
