# Removing all coframe radial cutoffs on regular SL2 lattice patches

## Scale and shape of a general spatial coframe

<!-- CLAIMS: C-001 -->
Take a finite periodic four-dimensional lattice with spacing $h$ and $V=N^4$ sites, for $N$ sites per direction. A time-gauge coframe maps coordinate components into Lorentz components and has block matrix $E=(s,\boldsymbol\beta^{\mathsf T};0,B)$, where the lapse $s>0$, the shift $\boldsymbol\beta\in\mathbb R^3$, and the spatial block $B$ has positive determinant. Use Lebesgue coframe density with the local boost volume factored out, so the density in time gauge is $s^3\,ds\,d^3\beta\,d^9B$. Write $B=r\,\widehat B$ where $r=(\sum_{a,k=1}^3 B_{ak}^2)^{1/2}$ is its Euclidean matrix norm, and $\widehat B$ lies in the part of the unit sphere of real $3\times3$ matrices with positive determinant. Surface area on this sphere is denoted by $d\sigma$. The change to radius and shape gives $d^9B=r^8dr\,d\sigma(\widehat B)$ (DS-G97f, DS-G98h).

<!-- CLAIMS: C-002 -->
Replace the scale variables by $u=r\boldsymbol\beta$, $v=rs$ and $w=r^2$. They range independently over $\mathbb R^3$, the positive half-line, and the positive half-line, respectively. This parametrizes every time-gauge coframe in the stated domain. The Jacobian determinant for the inverse change from $(u,v,w)$ to $(\boldsymbol\beta,s,r)$ is $1/(2r^5)$. After multiplying by $s^3r^8$, the density is $v^3\,d^3u\,dv\,dw\,d\sigma(\widehat B)/2$. Thus the radial powers from the original coframe volume cancel in these variables. This cancellation holds for general $\widehat B$, including off-diagonal shapes (DS-G98h).

## The two linear curvature coefficients and the radial one

<!-- CLAIMS: C-003 -->
Each link takes values in $\mathrm{SL}(2,\mathbb C)$, the group of complex two-by-two matrices of determinant one, with its invariant Haar density. For a face $\mu<\nu$, let $P_{\mu\nu}$ be the ordered plaquette transporter and let $L(P_{\mu\nu})$ be its Lorentz matrix. Define the boost vector $X_{\mu\nu,a}=L(P_{\mu\nu})^0{}_a+L(P_{\mu\nu})^a{}_0$ for spatial frame indices $a=1,2,3$. Define the rotation vector $\rho_{\mu\nu}=(R_{23},-R_{13},R_{12})$, where $R_{ab}=L(P_{\mu\nu})^a{}_b-L(P_{\mu\nu})^b{}_a$. Let $\epsilon_{ijk}$ be fully antisymmetric with $\epsilon_{123}=1$. Use the pure Einstein–Cartan phase, with gravitational coupling $\kappa>0$ and $\gamma=h^2/(2\kappa)$. Expanding the signed complementary minors of $E$ gives the coefficients

<!-- CLAIMS: C-004 -->
$$
 G_j=\sum_{i,k=1}^3\epsilon_{ijk}\rho_{0i}\cdot\widehat B_k,\quad
 H=\sum_{i<j,k}\epsilon_{ijk}\rho_{ij}\cdot\widehat B_k,\quad
 A=\sum_{i=1}^3(\operatorname{cof}\widehat B)_i\cdot X_{0i}.
$$

<!-- CLAIMS: C-005 -->
Here $\widehat B_k$ is column $k$, and $\operatorname{cof}\widehat B=(\det\widehat B)\widehat B^{-\mathsf T}$ is the matrix of signed cofactors. The coefficient $A$ comes from the pair with one time frame index on time-space faces. On a purely spatial face that index pair would leave the time column of the spatial block, whose entries are zero. The coefficients of shift and lapse are linear in $B$, while the boost coefficient is quadratic. With a finite real cosmological constant $\Lambda$, the total action in the new variables is

<!-- CLAIMS: C-006 -->
$$
 S=\gamma\sum_x\left[u_x\cdot G_x+v_x H_x+w_x A_x
        -2h^2\Lambda\,v_xw_x\det\widehat B_x\right].
$$

<!-- CLAIMS: C-007 -->
The $v w$ factor follows from $\det E=s r^3\det\widehat B=v w\det\widehat B$. The lapse and radius are consequently coupled by the cosmological term (DS-G97f, DS-G98f, DS-G98g, DS-G98h).

## Joint removal on regular patches

<!-- CLAIMS: C-008 -->
Choose a smooth test density in coframe shapes and links, independent of $(u,v,w)$, with compact support inside patches where the link derivative of $(G,H,A)$ has rank $5V$. The first $5V$ coordinates can be taken as the scaled curvature coefficients $\gamma(G,H,A)$, while leaving the shape coordinates fixed. In each chart use a smooth partition of unity and integrate over these curvature coordinates first. The transform of the smooth compactly supported density decays faster than every power in the dual variables $(u,v,w)$, uniformly in the other coordinates. This follows by integrating by parts in the curvature coordinates any number of times. The cosmological factor is a phase of modulus one depending on $(v,w,\widehat B)$, and it stays outside that Fourier transform. The remaining integral is therefore absolutely convergent after this ordering, with measure $\prod_x v_x^3\,d^3u_x\,dv_x\,dw_x/2$. Uniformly bounded cutoff multipliers in these variables, or in the original scale variables, may be removed jointly by dominated convergence as the multipliers tend pointwise to one. On the compact link support, the rapidity damping parameter can also tend to zero. On that support the multiplier tends to one with bounded derivatives of every fixed order (DS-G98h).

<!-- CLAIMS: C-009 -->
At identity links the linearization of $(G,H)$ uses only spatial link rotations, and the linearization of $A$ uses only boosts. In units absorbing the common boost generator factor, the latter is $\sum_i(\operatorname{cof}\widehat B)_i\cdot(D_0 b_i-D_i b_0)$, where $b_\mu$ is the infinitesimal boost vector on a link and $D_\mu$ is its forward lattice difference. A scalar array $\lambda(x)$ annihilating the derivative with respect to all $b_i$ must satisfy that $\lambda(x)\operatorname{cof}\widehat B(x)$ is constant in time at each spatial site, by discrete summation by parts. Two nonproportional cofactor matrices on the same temporal column force that constant to vanish. Since $\widehat B$ is invertible, this also forces every $\lambda(x)$ on that column to vanish (DS-G98h).

<!-- CLAIMS: C-010 -->
For the deterministic diagonal witness in the Rust and Wolfram sources, the rotation rank is $4V$, and each temporal column has two nonproportional cofactors, at $N=2,3,4$. Scaling each positive diagonal block to unit norm leaves the rotation rank and the cofactor nonproportionality unchanged. The full derivative ranks are $80$, $405$, and $1280$. Thus the regular patches exist at the indicated sizes, and at their identity-link configurations the curvature coefficients equal zero (DS-G98h).

## Example of the cosmological coupling

<!-- CLAIMS: C-011 -->
In one pair of lapse and radial Fourier coordinates, take a Gaussian test so its transform in $v,w$ is proportional to $e^{-(v^2+w^2)/2}$. For a dimensionless cosmological phase coefficient $c$ the corresponding normalized integral is

<!-- CLAIMS: C-012 -->
$$
 \frac{\int_0^\infty\!\!\int_0^\infty v^3 e^{-(v^2+w^2)/2-icvw}\,dw\,dv}
      {\int_0^\infty\!\!\int_0^\infty v^3 e^{-(v^2+w^2)/2}\,dw\,dv}
 =\frac{1}{(1+c^2)^2}-i\frac{3c+c^3}{2(1+c^2)^2}.
$$

<!-- CLAIMS: C-013 -->
Integrating over $w$ gives a Gaussian Fourier cosine term and a sine term containing $\operatorname{erfi}$, the imaginary error function. Writing $e^{-z^2}\operatorname{erfi}(z)=(2z/\sqrt\pi)\int_0^1 e^{-z^2(1-t^2)}dt$ reduces the sine term to a one-dimensional integral after the $v$ Gaussian moment. Rust and Wolfram use these two representations separately. At $c=1$ the result is $1/4-i/2$ (DS-G98h).

<!-- CLAIMS: C-014 -->
![Normalized lapse and spatial-radius transform as the cosmological phase coefficient varies (DS-G98h).](sl2_coframe_radial_limit_figure.pdf)

<!-- CLAIMS: C-015 -->
This result treats arbitrary coframe shapes on the regular open patches and integrates every coframe radial direction there. The full link integral still needs estimates at large rapidity and near the rank-deficient set, and the support can approach degenerate coframe shapes only if that additional control is proved (DS-G98h).
