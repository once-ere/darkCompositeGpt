# Oscillatory integral over one Lorentz link

## Boundary conditions and action

<!-- CLAIMS: C-001 -->
Let `SL(2,C)` denote the group of complex two-by-two matrices of determinant one. A matrix $U$ in this group acts on a Hermitian matrix $X$ by $X\mapsto U X U^\dagger$, where $U^\dagger$ is the conjugate transpose. This gives a proper, time-orientation-preserving Lorentz matrix. Take a single timelike plaquette in the time and first spatial directions. A plaquette is the ordered product of the group transporters around the four edges of one face. Fix three transporters to the identity and the coframe to the orthonormal coordinate coframe with Lorentz metric $\eta=\operatorname{diag}(1,-1,-1,-1)$. A coframe is the invertible linear map from coordinate to Lorentz-frame components. Let $L$ be the Lorentz image of the remaining transporter, $a>0$ the lattice spacing, and $\kappa=8\pi G_N>0$ the gravitational coupling with Newton constant $G_N$. With the minus-curvature convention and both face orientations included in the coframe contraction, the one-link action is $S=\gamma(L^0{}_1-(L^{-1})^0{}_1)$ with $\gamma=a^2/(2\kappa)$. A constant action determined by the boundary data is omitted from this conditional integral (DS-G97b, DS-G97f, DS-G97h).

## Angular integration

<!-- CLAIMS: C-002 -->
Write $L$ as a boost of rapidity $r\geq0$ in the unit spatial direction $\boldsymbol n$ followed in the matrix product by a rotation $R$. Let $\boldsymbol e_1=(1,0,0)$ and use the ordinary spatial dot product. Multiplication of the boost and rotation gives
$$
L^0{}_1-(L^{-1})^0{}_1
 =\sinh r\;\boldsymbol n\cdot(R\boldsymbol e_1+\boldsymbol e_1).
$$
The Haar measure is the group-invariant integration measure. Choose the overall Haar normalization so the radial factor is exactly $\sinh^2r\,dr$ and both angular measures have mass one. Averaging the phase over $\boldsymbol n$ gives $\sin(zu)/(zu)$, where $z=\gamma\sinh r$ and $u=|R\boldsymbol e_1+\boldsymbol e_1|$. Uniform rotations give a uniform cosine on $[-1,1]$ and hence the density $u/2$ on $[0,2]$. Integration over this density gives $\sin^2z/z^2$, extended to one at $z=0$ (DS-G97d, DS-G97h).

## Positive damping and its removal

<!-- CLAIMS: C-003 -->
Let $\epsilon>0$ be the damping parameter in $e^{-\epsilon\cosh r}$. The conditional integral is
$$
I_\epsilon(\gamma)=\frac{1}{\gamma^2}\int_0^\infty
 e^{-\epsilon\cosh r}\sin^2(\gamma\sinh r)\,dr.
$$
At positive damping the integration is absolutely convergent before angular averaging. To evaluate the averaged integral, set $t=\sinh r$ and use $\sin^2z=(1-\cos(2z))/2$. Let $K_0(x)$ be the modified Bessel function of the second kind of order zero for positive real $x$. For real cosine-transform variable $k$, the identity
$$
\int_0^\infty\frac{e^{-\epsilon\sqrt{1+t^2}}\cos(kt)}{\sqrt{1+t^2}}\,dt
 = K_0\bigl(\sqrt{\epsilon^2+k^2}\bigr)
$$
follows by writing the nonoscillatory factor using an integration variable $s>0$ as
$\pi^{-1/2}\int_0^\infty s^{-1/2}e^{-s(1+t^2)-\epsilon^2/(4s)}\,ds$
and performing the cosine transform of the Gaussian. Therefore
$$
I_\epsilon(\gamma)=
\frac{K_0(\epsilon)-K_0(\sqrt{\epsilon^2+4\gamma^2})}{2\gamma^2}.
$$
Both implementations compare the exact representation with direct oscillatory integration at $\epsilon=0.5$ and $\gamma=0.7$, obtaining $I_\epsilon(\gamma)=0.721288152034$ (DS-G97h).

<!-- CLAIMS: C-004 -->
For fixed $\gamma>0$, the small-argument expansion of $K_0$ gives
$$
\lim_{\epsilon\to0^+}
\left[I_\epsilon(\gamma)-\frac{\log(1/\epsilon)}{2\gamma^2}\right]
 =\frac{\log 2-\gamma_{\rm E}-K_0(2\gamma)}{2\gamma^2},
$$
where $\gamma_{\rm E}$ is the Euler–Mascheroni constant. The finite part at $\gamma=0.7$ is $-0.130330148493$. The original conditional integral grows without bound as damping is removed. If $\gamma/\epsilon\to b$ with $0<b<\infty$, the leading logarithms combine differently and
$$
\lim_{\epsilon\to0^+}\epsilon^2 I_\epsilon(\gamma)
 =\frac{\log(1+4b^2)}{4b^2}.
$$
Since $\gamma=a^2/(2\kappa)$, this is a joint spacing and damping path at fixed $\kappa$. The limit of this scaled observable depends on $b$, as verified for $b=1/2,1,2$. Construction of a renormalized joint measure on a fluctuating lattice and an interacting quantum continuum limit is NOT COMPUTED (DS-G97h).
