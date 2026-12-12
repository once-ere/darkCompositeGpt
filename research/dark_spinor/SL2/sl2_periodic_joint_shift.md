# Simultaneous coframe shift removal on a finite periodic SL2 lattice

## Link variables on a periodic time direction

<!-- CLAIMS: C-001 -->
Take a finite periodic four-dimensional lattice with $T\ge2$ time layers. Write $A_t(x)$ for the forward time link at spatial site $x$ and $B_t(x,i)$ for the forward spatial link in direction $i$ on layer $t$. Both are elements of $\mathrm{SL}(2,\mathbb C)$, the determinant-one complex two-by-two matrix group. Each independent forward link carries Haar measure, the invariant measure of the group. Its left and right invariant measures agree. Define the timelike plaquette as the ordered product around the time-space face, starting with the time edge. The time index is cyclic modulo $T$ (DS-G98f, DS-G98o).

<!-- CLAIMS: C-002 -->
$$
 P_t(x,i)=A_t(x)B_{t+1}(x,i)A_t(x+\hat{\imath})^{-1}B_t(x,i)^{-1}.
$$


<!-- CLAIMS: C-003 -->
Fix all temporal links. For each spatial edge label $(x,i)$ choose any omitted layer $k$. Use the starting link $B_{k+1}(x,i)$ and the $T-1$ plaquettes $P_t(x,i)$ with $t\ne k$ as coordinates. Indeed, traversing cyclically from $k+1$ through $k-1$ gives the successive links by the recursion $B_{t+1}(x,i)=A_t(x)^{-1}P_t(x,i)B_t(x,i)A_t(x+\hat{\imath})$. Each step is a left and right translation of the newly introduced group variable, with the earlier variables held fixed. The product of the spatial link Haar measures is therefore exactly the product of the starting-link and retained-plaquette Haar measures. This works simultaneously for every spatial edge label, conditional on the same temporal links. The omitted face is a function of these coordinates by periodic closure (DS-G98o).

<!-- CLAIMS: C-004 -->
![The retained faces determine successive spatial links, with the final face supplied by closure (DS-G98o).](sl2_periodic_joint_shift_figure.pdf)

## Bounding the product of singular factors

<!-- CLAIMS: C-005 -->
Let $L(P)$ be the Lorentz matrix of a plaquette, acting on four-component real Lorentz vectors, and let $\rho(P)$ be the three-component vector $(R_{23},-R_{13},R_{12})$ for $R_{ab}=L(P)^a{}_b-L(P)^b{}_a$ and $1\le a<b\le3$. Use compact link supports on which each timelike plaquette lies in the region where the derivative of $\rho(P)$ has rank three. This means that the three entries of $\rho(P)$ can be used as part of a smooth coordinate system. The condition holds near the identity by varying the three spatial rotations. At each root $(t,x)$ let $\rho_{t,x}$ be the matrix with rows $\rho(P_t(x,i))$. The shape-to-shift Jacobian is $J_\rho=\sqrt{\det[\operatorname{tr}(\rho\rho^{\mathsf T})I_3-\rho\rho^{\mathsf T}]}$. By DS-G98l, $J_\rho^{-1}$ is locally in $L^p$ in the nine matrix entries for $1\le p<3$. This means that its $p$-th power has finite integral over compact subsets of this entry space (DS-G98l, DS-G98o).

<!-- CLAIMS: C-006 -->
Define $F_t=\prod_x J_{\rho_{t,x}}^{-1}$. On the stipulated compact link supports, any product $\prod_{t\ne k}F_t^p$ is integrable for $1\le p<3$. In the omitted-layer coordinates its factors depend on disjoint triples of the retained plaquettes. The image of the compact support is contained in a product of compact projections. Cover each plaquette projection by finitely many coordinate patches on which the pushforward density in the three rotation coordinates is bounded. The remaining link coordinates have finite measure on their compact projections. Integrating separately over each triple reduces the claim to the nine-entry estimate (DS-G98l, DS-G98o).

<!-- CLAIMS: C-007 -->
Each $F_t$ occurs in exactly $T-1$ of the omitted-layer products. On a compact support $K$ apply Hölder's inequality with exponent $T$ to the $T$ factors $(\prod_{t\ne k}F_t)^{p/(T-1)}$. This proves local $L^p$ integrability of the entire product on these supports for $1\le p<3(T-1)/T$. In particular $p=1$ works even for $T=2$, for which the exponent on the individual Jacobians in each retained family is two. This argument shares the periodic dependence between several estimates and permits all the rotation matrices to approach their singular sets together (DS-G98o).

<!-- CLAIMS: C-008 -->
$$
 \int_K \left(\prod_t F_t\right)^p \, d\mu
 \ \le\ \prod_{k=0}^{T-1}
 \left(\int_K \left(\prod_{t\ne k}F_t\right)^{pT/(T-1)}d\mu\right)^{1/T}.
$$

<!-- CLAIMS: C-009 -->
Here $d\mu$ is the product Haar measure of all link variables (DS-G98o).

## Joint limit of the shift integrals

<!-- CLAIMS: C-010 -->
At each site write the spatial coframe as a positive radius times a shape $\widehat B$ on the unit sphere of real three-by-three matrices, with positive determinant. The norm is the square root of the sum of squared entries. Use the rescaled shifts and the Gaussian normalization of DS-G98l, so their regulated integrals insert $\prod_{t,x}\delta_{\tau_{t,x}}(G_{t,x})$, with $\delta_\tau(g)=(2\pi\tau)^{-3/2}e^{-|g|^2/(2\tau)}$. Here $G_{t,x}$ is the linear shape-to-shift map at the site. Take bounded tests independent of the shifts and continuous in the shapes at fixed links and remaining scales. Smear the other scale variables over bounded sets of finite coframe measure, and retain the full pure lattice phase in those variables. For fixed links, the absolute value of the shape integral is bounded by a constant times $\prod_t F_t$, by the one-site sphere bound and the modulus one of the phase. The constant depends on the lattice and the test bounds and is independent of all $\tau_{t,x}$ (DS-G98h, DS-G98l, DS-G98o).

<!-- CLAIMS: C-011 -->
For almost every link configuration in these compact supports, every $\rho_{t,x}$ has rank at least two. Each retained family has absolutely continuous rotation coordinates, and for any particular layer one can choose an omitted layer other than it. In this full-measure set the normal shape constraints can be taken as projection coordinates. Let every $\tau_{t,x}$ tend to zero along an arbitrary joint path. The shape integrations then converge to products of sphere integrals on the corresponding zero sets, with inverse normal Jacobians, and with all the remaining test and phase factors evaluated there. This follows from the one-site density and the approximate-identity argument in the product of the perpendicular shape coordinates. The determinant-zero boundary has zero area on each constraint sphere by DS-G98l. The integrable link bound proves the joint limit for the unnormalized test pairing. Any uniformly bounded link regulator tending pointwise to one can be removed at the same time on the compact support (DS-G98l, DS-G98o).

<!-- CLAIMS: C-012 -->
The replay uses four time layers and noncommuting real determinant-one matrices, embedded in the complex link group. Omitting each layer in turn reconstructs the spatial links and the omitted face. The largest entry residual is below $8\cdot10^{-16}$ in Rust and all residuals are zero in exact Wolfram arithmetic. For the four-layer case the sufficient exponent range is $1\le p<9/4$ (DS-G98o).

<!-- CLAIMS: C-013 -->
This removes all shift cutoffs simultaneously even when the compact link support crosses the simultaneous rank defects at identity. It allows general spatial shapes with positive determinant. The estimate is at fixed lattice size, with bounded lapse and radius observations and compact link support in the stated plaquette rotation submersion region. It does not bound unrestricted rapidities or establish a uniform continuum limit under lattice refinement (DS-G98o).
