# A sufficient condition for static zeugon binding

## The two-particle Hamiltonian

<!-- CLAIMS: C-001 -->
Use natural units and the nonrelativistic, spin-independent static approximation. Let $m_Z>0$ be the massive zeugon mass, let $\mu>0$ be the reduced mass of the two dark fermions, and let $\alpha_d=g_d^2/(4\pi)>0$ be their gauge strength. Here $g_d$ is the internal compact gauge coupling. Use the symmetric charge-zero basis $|P\rangle=(|11\rangle+|22\rangle)/\sqrt2$ and $|N\rangle=|33\rangle$ of two adjoint excitations, where $1,2,3$ are Cartesian internal indices. In this basis, the massive-vector contribution is (DS-G12)
$$
V_Z(r)=\frac{\alpha_d e^{-m_Z r}}r
\begin{pmatrix}0&-\sqrt2\\-\sqrt2&0\end{pmatrix}.
$$
The symmetric combination $(|P\rangle+|N\rangle)/\sqrt2$ has the attractive eigenvalue $-A e^{-m_Z r}/r$, where $A=\sqrt2\,\alpha_d$. The residual massless-vector contribution is $-(\alpha_d/r)|P\rangle\langle P|$ in the same basis (DS-G12). For an upper bound on the lowest energy, use the same internal trial combination and compute first with massive exchange alone.

## Radial variational estimate

<!-- CLAIMS: C-002 -->
Fix orbital angular momentum $\ell$. The spatial trial function is $R_\ell(r)Y_{\ell m}$, with a unit-normalized spherical harmonic $Y_{\ell m}$ and radial shape $R_\ell(r)=N r^\ell e^{-\beta r}$ for $\beta>0$. The normalization constant $N$ is chosen so $\int_0^\infty r^2|R_\ell(r)|^2\,dr=1$. Put $q=2\ell+2$. With $I_n(s)=n!/s^{n+1}=\int_0^\infty r^n e^{-sr}\,dr$ for integer $n\geq0$ and $s>0$, one has $N^{-2}=I_q(2\beta)$ (DS-B02 and DS-B03).

<!-- CLAIMS: C-003 -->
The kinetic radial integral contains $r^2(R'_\ell)^2+\ell(\ell+1)R_\ell^2$. Expanding the square gives
$$
T=\frac{N^2}{2\mu}\left[
\beta^2 I_q(2\beta)-2\ell\beta I_{q-1}(2\beta)
+\ell(2\ell+1)I_{q-2}(2\beta)\right].
$$
Since $I_{q-1}(s)=(q-1)I_{q-2}(s)/s$, the last two terms cancel. This gives $T=\beta^2/(2\mu)$. The massive potential contributes $-A I_{q-1}(2\beta+m_Z)/I_q(2\beta)$ (DS-B02 and DS-B03).

<!-- CLAIMS: C-004 -->
Define the dimensionless width $t=2\beta/m_Z$ and the dimensionless interaction $\kappa=A\mu/m_Z$. In units of $m_Z^2/(8\mu)$ the trial energy is (DS-B02 and DS-B03)
$$
\mathcal E_\ell(t,\kappa)
=t^2-\frac{8\kappa}{q}\frac{t^{q+1}}{(1+t)^q}.
$$
It is negative at a given width if $\kappa>q(1+t)^q/(8t^{q-1})$. The derivative of this threshold function has the sign of $t-(q-1)$ for $t>0$. The minimum threshold in this trial family occurs at $t=q-1$. This is a sufficient rather than an exact spectral threshold. By the variational principle, a negative expectation places the spectrum below the free threshold of the assumed static Schrödinger operator.

## Checked examples and interpretation

<!-- CLAIMS: C-005 -->
For $\ell=0$, the sufficient condition is $\kappa>1$. At $\kappa=1.1$ the trial energy at $t=1$ is $\mathcal E_0=-1/10$ (DS-B02). For $\ell=1$, the sufficient condition is $\kappa>128/27$. At $\kappa=5$ the trial energy at $t=3$ is $\mathcal E_1=-63/128$ (DS-B03). These results use arbitrary dimensionless parameters. The added massless exchange is attractive in the trial state, contributing $-\alpha_d/(2r)$ to its expectation for the same internal coefficients (DS-G12).

<!-- CLAIMS: C-006 -->
For two identical fermions in a symmetric internal channel, the even spatial trial function goes with an antisymmetric spin singlet and the odd spatial trial function goes with a symmetric spin triplet. The free positive-energy equal-parity Dirac pseudoscalar has the triplet $P$-wave projection (DS-G13). Thus the $\ell=1$ bound pertains to the orbital channel relevant to that projection. An exact spectrum, a bound constituent-spin-singlet pseudoscalar, many-body condensation, and physical input values remain **NOT COMPUTED**.
