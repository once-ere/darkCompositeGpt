# The regulated SL2 Lorentz measure in spanning-tree variables

## Lattice variables and gauge fixing

<!-- CLAIMS: C-001 -->
Use a finite connected oriented lattice graph with vertex set $\mathscr V$ and one orientation per link in the set $\mathscr E$. Let $G=\mathrm{SL}(2,\mathbb C)$, the complex two-by-two determinant-one group, and let $L:G\to\mathrm{SO}^+(1,3)$ be its action on Minkowski vectors via Hermitian matrix congruence. The target group consists of the proper time-orientation-preserving Lorentz transformations. Let $\eta=\operatorname{diag}(1,-1,-1,-1)$. An oriented link $x\to y$ carries $V_{xy}\in G$ with inverse on the reversed orientation. At site $x$ the coframe $e_x$ is an invertible matrix with positive determinant and future timelike time column. Write $n_x$ for that column divided by its positive Lorentz length. Let $g_{x,\mu\nu}=e_{x,\mu}^{\mathsf T}\eta e_{x,\nu}$ be the coordinate metric entries, where $e_{x,\mu}$ is column $\mu$ for $\mu=0,1,2,3$. Take them in a compact domain with the coframe determinant and time-column length bounded away from zero. Under a local frame transformation $s_x\in G$, a link becomes $s_xV_{xy}s_y^{-1}$ and the coframe becomes $L(s_x)e_x$ (DS-G97f).

<!-- CLAIMS: C-002 -->
A spanning tree $\mathcal T$ connects all the vertices and has no cycles. Choose a root $o$ and define $G_x$ as the ordered product of link matrices along the tree path from $o$ to $x$, using inverses on reversed edges and $G_o=I_2$, the identity. For each edge define $H_{xy}=G_xV_{xy}G_y^{-1}$ and set $\widetilde e_x=L(G_x)e_x$. Then $H_{xy}=I_2$ on the tree, and links outside the tree supply $\lvert\mathscr E\rvert-\lvert\mathscr V\rvert+1$ independent group variables. The transformed coframes and the remaining link variables transform only under the frame transformation at the root. In particular, each non-tree link transforms by conjugation with $s_o$ (DS-G97k).

<!-- CLAIMS: C-003 -->
The product Haar measure, meaning the product of the left- and right-invariant group measures, becomes the product in the tree path variables $G_x$ for $x\ne o$ and the independent $H_{xy}$. This follows by processing tree edges from parent to child, then multiplying each off-tree link at its two ends by the known tree path matrices. Inversion preserves Haar measure on $G$ as well. The change to $\widetilde e_x$ preserves coframe Lebesgue measure because $\det L(G_x)=1$. Divide out the product of the non-root frame volumes by working directly with $\widetilde e_x$ and the non-tree links. The remaining common root boost can be fixed by setting the root unit timelike column to $(1,0,0,0)$, and the rotations at the root have compact normalized Haar measure (DS-G97f, DS-G97k).

## Absolute convergence at positive damping

<!-- CLAIMS: C-004 -->
Use the real Lorentz lattice action of the previous regulated study, evaluated on the tree variables, and denote it by $S$. Let $\epsilon>0$. For normals $\widetilde n_x=L(G_x)n_x$, retain the damping factor
$$
\prod_{(x,y)\in\mathscr E}
  \exp[-\epsilon\,\widetilde n_x^{\mathsf T}\eta L(H_{xy})\widetilde n_y].
$$
The integral uses the complex phase $e^{iS}$. A tree link still damps the relative normal between its two endpoints, because $H_{xy}=I_2$ leaves the Lorentz inner product of the two normals in the exponent. This is the original coframe-dependent link damping expressed in the new variables (DS-G97f, DS-G97k).

<!-- CLAIMS: C-005 -->
For both link Haar measure and invariant unit-timelike-vector measure, choose radial density exactly $\sinh^2r\,dr$ and angular measures of mass one. Let $J_\epsilon=\int_0^\infty \sinh^2r\,e^{-\epsilon\cosh r}\,dr$, where $r$ is the boost rapidity. Write $u_0=(1,0,0,0)$. At a non-tree link, choose lifts $B_x,B_y$ in $G$ taking $u_0$ to the respective normals through $L$. The change $H_{xy}\mapsto B_x^{-1}H_{xy}B_y$ preserves Haar measure and shows that the link damping integrates to $J_\epsilon$ independently of the two normals. For a coframe time column of positive length $\tau$, the decomposition $e_0=\tau n$ has Lebesgue density proportional to $\tau^3d\tau$ times the invariant unit-normal measure. In the rest frame of $n$, column $j$ for $j=1,2,3$ has time component $g_{0j}/\tau$ and squared spatial length $(g_{0j}/\tau)^2-g_{jj}$, with the site subscript omitted. The other columns transform to this rest frame with unit Jacobian. Their bounded domain gives finite measure. The root normal is already fixed. Integrate the tree normals starting from the leaves. Each leaf normal has just one tree damping factor involving its parent and integrates to $J_\epsilon$. This leaves the fixed root normal. Since $\lvert e^{iS}\rvert=1$, the absolute mass of the regulated density is $C J_\epsilon^{\lvert\mathscr E\rvert}$ for a finite $C$ given by the bounded coframe integral with the chosen normalization. This proves finite mass for fixed graph and $\epsilon>0$. An expectation obtained by dividing two oscillatory integrals also requires a nonzero denominator (DS-G97f, DS-G97k).

## Two adjacent faces with the coframes held fixed

<!-- CLAIMS: C-006 -->
Use two timelike square faces sharing a vertical edge, with the two lower horizontal edges and the three vertical edges making the tree. Root at the lower left corner. Call the two top edge matrices $H_1,H_2$ in left-to-right order. The two counterclockwise face products are $H_1^{-1},H_2^{-1}$ in tree gauge. The counterclockwise outer boundary based at the root is the ordered product $H_2^{-1}H_1^{-1}$. The two factors need not commute. The exact matrix example checks the order, the identities on the tree, and preservation of the link damping scalars (DS-G97k).

<!-- CLAIMS: C-007 -->
Now prescribe every tree-fixed coframe to be the same orthonormal coordinate coframe and use the sum of the previous one-face actions for the two faces. Let $a>0$ be the spacing, $\kappa>0$ the gravitational coupling, and $\gamma=a^2/(2\kappa)$. Each tree link has unit Lorentz inner product of its endpoint normals, giving a factor $e^{-5\epsilon}$. The independent top link integrations have the same angular average as the single-face calculation. Inverting a top link leaves Haar measure and the radial damping invariant. With $K_0$ the modified Bessel function of the second kind of order zero, the conditional partition integral is
$$
 Z_\epsilon=e^{-5\epsilon}I_\epsilon(\gamma)^2,\qquad
 I_\epsilon(\gamma)=
 \frac{K_0(\epsilon)-K_0(\sqrt{\epsilon^2+4\gamma^2})}{2\gamma^2}.
$$
At fixed $\gamma>0$ the ratio $Z_\epsilon/\log^2(1/\epsilon)$ tends to $1/(4\gamma^4)$. For $\gamma=0.7$ that coefficient is approximately $1.041232819658$. The accompanying figure shows its approach. Thus this two-face conditioned integral diverges as damping vanishes, even after the tree gauge choice (DS-G97h, DS-G97k).

<!-- CLAIMS: C-008 -->
Integrating over fluctuating coframes changes the problem because the plaquette weights and damping factors depend on the integrated coframes. Removal of the common damping after that integration, the infinite-volume limit, and the interacting quantum continuum limit remain NOT COMPUTED here.
