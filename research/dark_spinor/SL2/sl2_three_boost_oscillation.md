# Oscillatory cutoff removal for three comparable spatial boosts

## Geometry of the large-link sector

<!-- CLAIMS: C-001 -->
Use the pure Einstein–Cartan action on a finite periodic four-dimensional lattice with at least three time layers. At one site and time layer select the three forward spatial links, one per spatial direction. Each link is a determinant-one complex two-by-two matrix. Each belongs to time-space plaquettes based at the selected site on the current and preceding time layers. These are the two incident roots. The active links are unbounded and the other links have compact support. Their Lorentz matrices have boost rapidities $r_i$ with $C_i=\cosh r_i$. Put $R=C_1$, and let the ratios $y_2=C_2/R$ and $y_3=C_3/R$ vary in compact intervals near one. Use compact angular supports specified below (DS-G98h, DS-G98p, DS-G98q).

<!-- CLAIMS: C-002 -->
At either incident root form the real three-by-three matrix $\rho$ with rows given by the rotation vectors of the three timelike plaquettes. These vectors are formed by taking the antisymmetric spatial entries of the Lorentz matrices, as in DS-G98l. Assume the rows of $\rho/R$ have a uniformly invertible limit as $R\to\infty$, and assume the shape Jacobians at other roots are bounded below. Write $B$ for the coframe shape, a real matrix of unit Frobenius norm and positive determinant. Its columns are $B_k$. The linear shift map $M_\rho$ sends $B$ to the vector with entries $\sum_{i,k}\epsilon_{ijk}\rho_i\cdot B_k$ for each $j$. Here $\epsilon_{123}=1$ and $\epsilon$ is antisymmetric. The normal Jacobian $J_\rho$ is the positive square root of $\det(M_\rho M_\rho^{\mathsf T})$. By the Gram formula of DS-G98l its order is $R^3$ at both incident roots and its three normal directions have linear scales of order $R$ (DS-G98l, DS-G98q).

<!-- CLAIMS: C-003 -->
With $y_2,y_3$ fixed, the radial change of variables contributes the Jacobian $R^2$ to $dC_1\,dC_2\,dC_3$. Each link has radial Haar density $\sqrt{C_i^2-1}\,dC_i$. Thus the product radial density in $R,y_2,y_3$ is of order $R^5$. After removing the shifts, the absolute shape bound before using any oscillation only gives order $dR/R$, from two factors $J_\rho^{-1}$ of order $R^{-3}$. With the phases omitted and the unweighted positive-orientation shape spheres, this order is attained uniformly on the indicated supports since each sphere weight is $\pi^3/(2J_\rho)$. Such a pairing diverges logarithmically as the large-rapidity cutoff is lifted (DS-G98l, DS-G98p, DS-G98q).

## A nonzero phase on the shape constraint

<!-- CLAIMS: C-004 -->
At one incident root use the rescaled spatial scale $w>0$ and lapse variable $v>0$ from DS-G98h. The part of the phase depending on $w$ is $\gamma w(A-c(B)v)$, where $\gamma>0$ is fixed, $c(B)$ is a fixed cosmological constant multiplier times $\det B$, and $A=\sum_i(\operatorname{cof}B)_i\cdot X_i$. Here $\operatorname{cof}B$ is the matrix of signed cofactors, its column $i$ is the cyclic cross product of the other two columns, and $X_i$ has entries $L(P_{0i})^0{}_a+L(P_{0i})^a{}_0$ for spatial $a$. The remainders of the full phase are independent of this $w$. On the unit sphere in $\ker M_\rho$, define the quadratic function $q_R(B)=A(B)/R$ (DS-G98h, DS-G98q).

<!-- CLAIMS: C-005 -->
There is a nonempty open sector where $q_R$ has coefficient matrix of operator norm bounded away from zero on this kernel. For an explicit direction, choose the boost for face $i$ along $e_j$ and use the quarter-turn fixing $e_i$ and sending $e_k$ to $e_j$, where $(i,j,k)$ is a cyclic permutation of $(1,2,3)$. Here $e_i$ are the standard spatial basis vectors. With spectator multipliers at the incident plaquettes equal to identity, their active Lorentz matrices are those of the chosen links at one root and their inverses at the other. The direct rotation vectors are $(C_i+1)e_i$ and the inverse ones are their negatives. At equal ratios the direct-root shift kernel consists of symmetric matrices and the limiting normalized boost vectors are $e_j+e_k$. On $B=(I+d(E_{12}+E_{21}))/\sqrt{3+2d^2}$, with $E_{ab}$ the matrix unit, the limiting $q_R$ is $-2d/(3+2d^2)$. The choice $d=1/2$ gives $-2/7$ with positive determinant (DS-G98m, DS-G98p, DS-G98q).

<!-- CLAIMS: C-006 -->
The coframes defining the kernels can be compared using their orthogonal projections, which vary continuously where the ranks are constant. The witness therefore persists for sufficiently small changes in angles, ratios and spectator links at all sufficiently large $R$. The positive Jacobian conditions at the other roots can be imposed within that neighborhood. All three timelike faces at any such root avoid the three active links. Its distinct future spatial links can be varied independently, showing that some rotation minor is not identically zero. The finite intersection of these dense open conditions in the remaining links is nonempty (DS-G98l, DS-G98p, DS-G98q).

## Uniform decay after integrating a spatial scale

<!-- CLAIMS: C-007 -->
Use smooth tests independent of the shifts and compactly supported in the remaining scale variables, with a uniform bound on their first derivative in $w$. Integrating $w$ first bounds the smeared test by a constant times $\min(1,|A-c(B)v|^{-1})$, using integration by parts with no boundary term. This includes the coframe measure in these variables, proportional to $v^3\,dv\,dw$ after shift integration. The other phases have modulus one. The number $|c(B)v|$ is bounded uniformly on the support (DS-G98h, DS-G98q).

<!-- CLAIMS: C-008 -->
For each fixed value $g$ of the three shift constraints at that root, write the shape slice as $B=B_{\mathrm n}+\sqrt{1-|B_{\mathrm n}|^2}\,\omega$, with $\omega$ on the unit sphere in $\ker M_\rho$ and $B_{\mathrm n}=M_\rho^{\mathsf T}(M_\rho M_\rho^{\mathsf T})^{-1}g$. The Gram eigenvalue bounds give $|B_{\mathrm n}|=O(|g|/R)$. The coefficients $X_i/R$ are bounded. Thus for $|g|\le R^{1/2}$, the difference $A(B)/R-q_R(\omega)$ is $O(R^{-1/2})$, uniformly by the quadratic cofactor formula. Values $|g|>R^{1/2}$ have probability $O(e^{-c_1 R})$ for a constant $c_1>0$ under the normalized Gaussian shift approximations of variance at most one. In estimating their contribution the spherical slice density is bounded by $|S^5|/J_\rho$ (DS-G98l, DS-G98q).

<!-- CLAIMS: C-009 -->
A real quadratic form $q$ on the six-dimensional kernel with an eigenvalue of magnitude bounded below has a uniform sublevel estimate. This means that the sphere area where $|q(\omega)|\le\delta$ is bounded by a constant times $\sqrt\delta$ for $0<\delta<1$. To prove it let $X$ be a standard normal vector in the kernel. Its direction is uniform on the sphere and independent of its radius. On the event $|X|\le 3$, the directional sublevel event implies $|q(X)|\le9\delta$. Diagonalize the form and condition on the other five coordinates. In the remaining coordinate $x$ this inequality restricts $\lambda x^2+b$ to an interval of length $18\delta$, for $|\lambda|$ bounded below. The solution intervals have total length $O(\sqrt\delta)$ and the one-dimensional normal density is bounded. Dividing by the fixed positive probability of $|X|\le3$ gives the estimate (DS-G98q).

<!-- CLAIMS: C-010 -->
On the part where $|A-c(B)v|\le R^{1/2}$, the previous slice estimate and the bounded cosmological term force $|q_R(\omega)|\le K R^{-1/2}$ for a fixed constant $K$. That part has relative shape mass $O(R^{-1/4})$ by the sublevel estimate. On its complement the integrated $w$ test is bounded by $O(R^{-1/2})$. The full shape pairing after integrating $w$ therefore has the extra factor $O(R^{-1/4})$ compared with the product of inverse Jacobians, uniformly in the shift variances at most one. The resulting radial bound is $O(R^{-5/4})\,dR$. At fixed links and bounded remaining scales the Gaussian approximations converge by continuity of the shape slices and the zero-area determinant boundary on the limiting spheres. Dominated convergence now removes all shift cutoffs and any uniformly bounded link damping tending pointwise to one, simultaneously on the stated large-rapidity sector, with the $w$ integration performed before the radial limit. The limit is for the unnormalized paired action with its lapse and size tests (DS-G98l, DS-G98q).

## Benchmarks and scope

<!-- CLAIMS: C-011 -->
In the equal-ratio frozen-angle example with the phases omitted, the two Jacobians both equal $2\sqrt2(R+1)^3$. The radial density multiplied by $R$, per unit $dy_2\,dy_3$, tends to $\pi^6/32\simeq30.04341230$. Rust evaluates the signed cofactor witness and the scaled density. Wolfram independently constructs the Lorentz matrices, checks the witness on the symmetric shape, and computes the radial limit symbolically (DS-G98q).

<!-- CLAIMS: C-012 -->
![Equal-ratio density after multiplying by the radial variable, before the spatial-scale oscillation is used (DS-G98q).](sl2_three_boost_oscillation_figure.pdf)

<!-- CLAIMS: C-013 -->
The proof treats comparable large boosts at one site and a neighborhood of the indicated angles. It uses smooth spatial-scale smearing at one root. Sectors with noncomparable rapidities or vanishing normalized phase, and bounds uniform under four-dimensional refinement, remain open (DS-G98q).
