# Rapidities near angular degeneracy with two fluctuating spectator rotations

## Incident faces and shape bounds

<!-- CLAIMS: C-001 -->
Use a periodic four-dimensional lattice with at least three time layers. The links lie in $\mathrm{SL}(2,\mathbb C)$, the group of complex two-by-two matrices with determinant one, with Haar measure. Write $A_t(x)$ for a forward time link and $B_t(x,i)$ for a forward spatial link. The timelike plaquette is $P_t(x,i)=A_t(x)B_{t+1}(x,i)A_t(x+\hat{\imath})^{-1}B_t(x,i)^{-1}$. An unbounded spatial link $U=B_t(x,i)$ enters exactly two timelike plaquettes, once as $U$ and once as $U^{-1}$. The other link variables have compact support. Keep the pure Einstein–Cartan phase at all roots, with bounded lapse and spatial-scale observations and full positive-orientation shape spheres (DS-G98h, DS-G98p, DS-G98s).

<!-- CLAIMS: C-002 -->
At a root write $\rho$ for the matrix of three timelike rotation vectors, obtained from the antisymmetric part of the spatial blocks of their Lorentz matrices. The coframe shape is a real three-by-three matrix $B$ of unit Frobenius norm, and the shift map has component $G_j=\sum_{i,k}\epsilon_{ijk}\rho_i\cdot B_k$. Here $B_k$ is column $k$ and $\epsilon_{123}=1$. Its normal Jacobian is $J_\rho=\sqrt{\det[\operatorname{tr}(\rho\rho^{\mathsf T})I_3-\rho\rho^{\mathsf T}]}$. For an onto shift map the sphere integral against a normalized Gaussian of variance $\tau$ in $G$ is bounded by $\pi^3/J_\rho$ for every $\tau>0$, by projecting the sphere onto the three normal coordinates. Other shape factors and tests are bounded and the remaining oscillatory phases have modulus one (DS-G98l, DS-G98p, DS-G98s).

<!-- CLAIMS: C-003 -->
At each incident root assume that the two rows of $\rho$ belonging to the spectator timelike faces are linearly independent with their smaller singular value bounded below by $\delta>0$. Singular values are the square roots of the eigenvalues of the matrix multiplied by its transpose. Let $\rho_*$ be the active row. If the ordered singular values of $\rho$ are $s_1\ge s_2\ge s_3$, then $s_2\ge\delta$ since adding the active row adds a positive semidefinite term to the three-by-three column Gram matrix. Also $s_1\ge|\rho_*|$. It follows that $J_\rho^2=(s_2^2+s_3^2)(s_1^2+s_3^2)(s_1^2+s_2^2)\ge\delta^2 s_1^4$. In particular $J_\rho^{-1}\le K/(1+|\rho_*|^2)$ for a finite constant $K$ uniform on the support. Assume the shape Jacobians at all other roots have positive lower bounds (DS-G98l, DS-G98s).

## Independent angular integrations

<!-- CLAIMS: C-004 -->
Hold all the time links fixed. Use a left polar decomposition $B_{t-1}(x,i)=R_-V_-$ and a left polar decomposition $A_t(x)B_{t+1}(x,i)=R_+V_+$ with rotations $R_\pm$ and positive Hermitian determinant-one factors $V_\pm$. The left translation by $A_t(x)$ and the polar change preserve Haar integration in the following sense: conditional on each positive factor, the rotation has normalized Haar measure on the compact subgroup $\mathrm{SU}(2)$. This follows from left invariance and the transitive free action on the rotation coordinate. The two rotations enter the incident plaquettes as right multiplication by $R_-^{-1}$ at the earlier root and left multiplication by $R_+$ at the later root. Their positive factors stay compact. The third or later roots may depend on these rotations, but their Jacobian bounds have already been taken uniformly. Dropping the support indicators in the two rotation variables for the upper bound allows the full compact-group integrations independently (DS-G98p, DS-G98s).

<!-- CLAIMS: C-005 -->
Let a Lorentz plaquette matrix be a boost in unit direction $n$ and radial cosine $C_*=\cosh r_*$ followed in matrix multiplication by a rotation $R$. Put $m=R^{\mathsf T}n$ and $a=n\times m$. Multiplication of the spatial blocks gives $\rho_*=\rho(R)+(C_*-1)a$. The uniformly bounded remainder implies $1+|\rho_*|^2\ge k_0(1+C_*^2|a|^2)$ for a fixed $k_0>0$. Left multiplication rotates $n$ while fixing $m$, and right multiplication rotates $m$ while fixing $n$. In either angular integral the dot product of the resulting pair is uniform on $[-1,1]$. The radial cosine is unchanged by either compact multiplication. It is comparable to the active link's $C=\cosh r$ because all other noncompact factors are bounded with bounded inverses. For example the Euclidean operator norm of a Lorentz matrix in boost and rotation coordinates is $e^r$, so compact factors change $r$ by a uniformly bounded amount (DS-G98m, DS-G98p, DS-G98s).

<!-- CLAIMS: C-006 -->
The rotational average of the majorant is therefore bounded by a constant times $I(C)$, where $I(C)=\int_0^1[1+C^2(1-t^2)]^{-1}dt=\operatorname{arsinh}(C)/(C\sqrt{1+C^2})$. This retains the neighborhoods of $a=0$ where each Jacobian estimate by itself loses radial decay. With both rotations averaged, the radial Haar density gives a bound proportional to $\sqrt{C^2-1}I(C)^2\,dC$. Its tail is $O(C^{-3}(1+\log C)^2)\,dC$, which is integrable on $[1,\infty)$ (DS-G98s).

## Joint limit and comparison

<!-- CLAIMS: C-007 -->
With bounded tests continuous in shapes and independent of shifts, at fixed links the projected sphere slices converge to the zero-shift slices as all Gaussian variances tend to zero. Their determinant-zero boundaries have area zero: if $\rho=U_0\Sigma V_0^{\mathsf T}$ is a singular value decomposition, the kernel contains the invertible shape proportional to $V_0U_0^{\mathsf T}$ since $\rho B$ is symmetric. The averaged majorant is independent of the variances. It proves simultaneous removal of all shift cutoffs and any uniformly bounded link damping tending pointwise to one, as an unnormalized test pairing. The proof also works at any fixed lattice size for several active spatial links if their two incident-root sets are disjoint, the rotating spectator links used in the polar changes are distinct and disjoint from the active links, and the same uniform bounds hold. The angular integrations then give one factor $I(C)^2$ per active link (DS-G98l, DS-G98p, DS-G98s).

<!-- CLAIMS: C-008 -->
For a comparison of the angular estimates, when both incident factors in the majorant use the same dot product $t$, the average is $I_2(C)=\int_0^1[1+C^2(1-t^2)]^{-2}dt=(1+I(C))/(2(1+C^2))$. Thus its radial density behaves as $dC/(2C)$. This is a locked-angle proxy, with no inference about the sign or convergence of the full locked-angle action. The independent-angle proxy integral from one to infinity is about $0.622401326113$ in the normalization above. Rust integrates in $\log C$ and Wolfram in $C$, checking both angular primitives (DS-G98s).

<!-- CLAIMS: C-009 -->
![Per-unit-\(\log C\) density of the independent and locked angular majorants (DS-G98s).](sl2_angular_shift_average_figure.pdf)

<!-- CLAIMS: C-010 -->
The conditions on spectator rows still exclude simultaneous degenerations of those rows and overlap of the active-root sets. The resulting estimates have constants at fixed lattice size and do not supply uniform bounds for unrestricted four-dimensional refinement (DS-G98s).
