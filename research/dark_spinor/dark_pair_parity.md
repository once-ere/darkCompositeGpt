# Constituent spin and parity of a dark pair

## The spin-zero requirement

<!-- CLAIMS: C-001 -->
The proposed single-field model uses a four-component adjoint Dirac field $\Psi_A$, with $A=1,2,3$ the compact $\mathrm{SU}(2)_d$ adjoint index. Take the intrinsic parity convention $\Psi_A(t,\mathbf x)\mapsto\gamma^0\Psi_A(t,-\mathbf x)$. Assume a two-particle, positive-energy approximation with constituent spin $S$, relative orbital angular momentum $\ell$, and total angular momentum $J$. A state of two particles of the same intrinsic parity has pair parity $(-1)^\ell$. If $S=0$, angular momentum addition gives $J=\ell$. Hence a $J=0$ spin singlet in this approximation has even parity. The matrix checks below verify how the two local bilinears realize these quantum numbers (DS-G13, DS-G14).

## Two local projections

<!-- CLAIMS: C-002 -->
With metric signature $(+---)$, set $C=i\gamma^2\gamma^0$ and let $\gamma^5=i\gamma^0\gamma^1\gamma^2\gamma^3$. In the Dirac basis a positive-energy spinor with mass $m>0$ has upper components $\chi$ and lower components $(\boldsymbol{\sigma}\cdot\mathbf p)\chi/(E+m)$ up to a shared normalization, where $E=\sqrt{m^2+|\mathbf p|^2}$ and $\sigma_j$ are Pauli matrices. Write $\epsilon=i\sigma_2$, $q=E+m$, and take two particles with momenta $\mathbf p,-\mathbf p$. The contractions, omitting the shared normalization, are
$$
u(\mathbf p,\chi_1)^{\mathsf T} C\,u(-\mathbf p,\chi_2)
  =\frac{2}{q}\chi_1^{\mathsf T}\epsilon(\boldsymbol{\sigma}\cdot\mathbf p)\chi_2,
$$
$$
u(\mathbf p,\chi_1)^{\mathsf T} C\gamma^5 u(-\mathbf p,\chi_2)
  =-\big(1+|\mathbf p|^2/q^2\big)\chi_1^{\mathsf T}\epsilon\chi_2 .
$$
The first has symmetric spin indices and a vector of relative momenta, so its scalar contraction is the $J=0$ channel with $S=1,\ell=1$. Its zero at $\mathbf p=0$ is checked in Python and Wolfram (DS-G13). The second has antisymmetric spin indices and radial dependence only, and it has a nonzero projection at rest. It is the $S=0,\ell=0$ projection (DS-G14). Under the single-field convention its Dirac matrix is even, because $(\gamma^0)^{\mathsf T}C\gamma^5\gamma^0=C\gamma^5$ (DS-G14).

## Candidate if an extra dark species is allowed

<!-- CLAIMS: C-003 -->
Introduce two independent four-component adjoint fields $\Psi_{+,A}$ and $\Psi_{-,A}$ with the same dark fermion number and opposite intrinsic parities, $\Psi_{\pm,A}(t,\mathbf x)\mapsto\pm\gamma^0\Psi_{\pm,A}(t,-\mathbf x)$. For the worked projection take their masses equal. The internal contractions use the invariant adjoint tensor $\delta_{AB}$. The candidate pair operator is
$$
\mathcal P_{\mathrm{mix}}
=\delta_{AB}\Psi_{+,A}^{\mathsf T} C\gamma^5\Psi_{-,B}.
$$
Multiplying the usual even Dirac parity matrix by the relative intrinsic parity $-1$ makes $\mathcal P_{\mathrm{mix}}$ odd (DS-G14). Its proper Lorentz scalar contraction follows from the determinant-one Weyl skew forms (L-S07). The two-particle projection has $S=0$ and $\ell=0$ (DS-G14). The internal contraction is a singlet because the adjoint action preserves $\delta_{AB}$ (DS-G04).

<!-- CLAIMS: C-004 -->
This construction adds a second species and is a candidate variation. The existing single-species baseline is retained for comparison. Microscopic matching and many-body condensation for the mixed pair are **NOT COMPUTED** in this analysis.
