# Master symbol provenance for the dark-spinor project

## Scope

<!-- CLAIMS: C-001 -->
This register sets the notation for new manuscript work. It records aliases already used in the supplied M31 context, Lord’s equations, and the current dark-spinor research notes. Preserve an original symbol when transcribing a source equation, then give its project name before using it in a new derivation. Standard dummy indices may be reused within a defined equation. A source heading or file name in the provenance identifies where notation came from.

## M31, spin, and the dark fields

<!-- CLAIMS: C-002 -->
Use M31 for the four-real-dimensional Hermitian bi-quaternion space. Write its point as $X_{\rm M31}=x^0 I_2+x^j\sigma_j$, with $x^\mu$ real coordinates, $j=1,2,3$, $I_2$ the two-by-two identity, and $\sigma_j$ the Pauli matrices. Keep $M_{\rm LL}$ for the context’s algebra-to-matrix map, $\mathbb L_{\rm LL}$ for its Lorentz super-loop, and $\mathfrak s_{\rm LL}$ for the commuting spinor-charge subspace. For a spinor charge the expression $\mathbf b\mathbf e_4$ uses its bi-quaternion coefficient $\mathbf b$ and the fourth imaginary octonion unit $\mathbf e_4$. None of these symbols labels a quantized dark field.

<!-- CLAIMS: C-003 -->
Write $\hat\Psi_{\rm LL}$ for the context’s isospin doublet of Dirac fields. Write $\hat\Psi_{d,A}$ for the dark Dirac operator, where $A=1,2,3$ indexes the compact adjoint. Existing notes use $\hat\Psi_A$ or $\Psi_A$ for the same dark field or its Grassmann variable. In the opposite-parity variation use $\Psi_{d,+,A}$ and $\Psi_{d,-,A}$, aliases of $\Psi_{+,A}$ and $\Psi_{-,A}$. The parity labels belong to the field names. $S_{\rm pair}$ denotes constituent spin, $\ell$ relative orbital angular momentum, and $J_{\rm pair}$ their total angular momentum. Use $s_{\rm W}$ for the determinant-one two-spinor transformation, and $S_{\rm D}=\operatorname{diag}(s_{\rm W},(s_{\rm W}^\dagger)^{-1})$ for its four-component Dirac lift in the project’s chiral ordering. Lord’s spin-gauge $S$ is the latter when it multiplies a Dirac spinor.

## Clifford and connection symbols

<!-- CLAIMS: C-004 -->
Use local $\gamma^a$ and curved $\gamma^\mu=e_a{}^\mu\gamma^a$ with $\eta=\operatorname{diag}(1,-1,-1,-1)$ and $\gamma^{ab}=[\gamma^a,\gamma^b]/2$. In the project’s chiral basis the flat-frame gamma matrices give $\gamma^5=i\gamma^0\gamma^1\gamma^2\gamma^3$ and $C_{\rm D}=i\gamma^2\gamma^0$, the chirality and charge-conjugation matrices. Context aliases are $\gamma^\mu_{\rm LL},\gamma_{\rm LL}^{\rm ch},C_{\rm LL}$. Lord’s $C_{ba}{}^e$ is the frame connection. It has frame field slot $b$, derivative slot $a$, and output slot $e$. $\epsilon=i\sigma_2$ is the two-component skew matrix. Write $\epsilon_{abcd}$ for four-index antisymmetric volume components with $\epsilon_{0123}=1$ and use $\varepsilon^\mu$ for the polarization vector of a vector field.

<!-- CLAIMS: C-005 -->
Use $e_a{}^\mu$ for the inverse tetrad in $\gamma^\mu=e_a{}^\mu\gamma^a$ and $e^a{}_\mu$ for its inverse coframe. Lord names these arrays $h_a{}^\mu$ and $h_\mu{}^a$. For his auxiliary connection use $q_{\rm L}$ for the printed coupling $g$ and keep $a_{abc}=-a_{acb}$ for its antisymmetric coefficient. Write $\mathcal A^{\rm L}_a=(q_{\rm L}/2)a_{abc}\gamma^{bc}$ in his ordered-sum convention. His spin derivative is $d_a-\mathcal A^{\rm L}_a$, where $d_a$ is the frame derivative. The project coordinate spin derivative is $\partial_\mu+\Omega_\mu$, with $\mathcal A^{\rm L}_\mu=e^a{}_\mu\mathcal A^{\rm L}_a$ in the same spin gauge and $\Omega_\mu=-\mathcal A^{\rm L}_\mu$. Use $\Gamma^\rho{}_{\mu\nu}$ for the coordinate affine connection and state slot order. Lord’s affine presentation has the field slot first. The torsion-free project presentation may use the ordinary symmetric lower slots.

<!-- CLAIMS: C-006 -->
Use $R^\rho{}_{\sigma\mu\nu}$ for the torsion-free curvature acting on upper coordinate components by $[\nabla_\mu,\nabla_\nu]v^\rho=R^\rho{}_{\sigma\mu\nu}v^\sigma$, and $R_{\rm sc}$ for its scalar contraction. Lord’s $R_{\mu\nu\rho}{}^\sigma$ is the curvature coefficient in the commutator acting on a covector with torsion included separately. Preserve its slot order and derivative convention when deriving his identities. Write $R_{\rm can}$ for an amplitude in the canonical scalar model, which uses $R$ locally. Use $T_{\mu\nu}$ for stress and $T_{\mu\nu}{}^\rho$ only for a stated torsion convention.

## Gauge fields and masses

<!-- CLAIMS: C-007 -->
Write $\mathcal G_d$ for the candidate gauge group and $A_\mu^I$ for its compact internal vector components, with $I=1,2,3$ and Hermitian generators $T_d^I$. Use $F_{\mu\nu}^{d}$ for their curvature, distinct from the spin curvature $\mathcal F_{\mu\nu}^{\rm L}$. $g_d$ is the compact gauge coupling and $\alpha_d=g_d^2/(4\pi)$. The metric is $g_{\mu\nu}$ with determinant $g_{\rm det}$. Use $g_{\rm LL}$ only as a local group-element label in a translation of the context. These symbols represent distinct objects from $q_{\rm L}$.

<!-- CLAIMS: C-008 -->
Write $\mathcal Z_\mu=(A^1_\mu-iA^2_\mu)/\sqrt2$ for the zeugon, $m_Z$ for its mass, $m_d$ for the dark fermion mass, $m_{\rm scr}$ for an inserted regulator mass, and $m_D$ for a density-response screening scale. The canonical scalar mass is $m_{\rm can}$, denoted $m$ in the rotating fluid calculation. Keep $\lambda_\varphi$ for the compact adjoint Higgs quartic and $\lambda_{\rm can}$ for an assumed canonical-condensate quartic.

## Pair, shell, and cosmological notation

<!-- CLAIMS: C-009 -->
Use $\mathcal P_d$ for the one-species local pair operator and $\mathcal P_{\rm mix}$ for the opposite-parity operator. In a shell use $\Delta_{\rm pair}$ for the complex auxiliary pairing field, $d_{\rm gap}=|\Delta_{\rm pair,0}|$ for its positive stationary modulus, $\omega_c$ for the half-width, and $\xi$ for energy relative to the Fermi surface. Keep $\Delta_{\rm can}$ for a separately normalized canonical field. A field normalization connecting it to $\Delta_{\rm pair}$ remains **NOT COMPUTED**. Use $\Omega_{\rm pair}$ for the grand potential and $\omega_{\rm ret}$ for real probe frequency. Existing dynamical notes use $\Omega$ for that frequency. $N_0$ is the density of states used with one shell branch. The schematic $\tau_i$ in the shell are Nambu particle-hole Pauli matrices and should be written $\tau_i^{\rm N}$. The background context uses $\tau_\iota$ for isospin Pauli matrices. Write $G_{\rm sh}$ for a selected shell attraction and $\lambda_{\rm sh}=N_0G_{\rm sh}$. This includes $G_s$, $G_{\rm eff}$, or a positive eigenvalue $G_+$ when the specific benchmark is named.

<!-- CLAIMS: C-010 -->
Use $\mathsf G_{\rm ch}$ for the charge-zero interaction matrix called $\mathcal G$ in the screened-shell note. Its basis is the state $|P\rangle=(|11\rangle+|22\rangle)/\sqrt2$ and $|N\rangle=|33\rangle$ in the two retained adjoint channels. Keep $f_{\rm pair}$ for normalized pair expectation and $f_{\rm Schw}=1-2G_NM/r$ for the Schwarzschild metric function, where $M$ is central mass and $G_N$ is Newton’s constant. Use $a_{\rm FLRW}(t)$ for the cosmological scale factor, $\rho_{\rm cos}$ for energy density, and $p_{\rm cos}$ for pressure. The radial and phase derivative coefficients use $Z_R^{(s,t)}$ and $Z_I^{(s,t)}$, distinct from the vector $\mathcal Z_\mu$. The ultraviolet cutoff $\Lambda_{\rm UV}$ in the dark interaction is independent of any cosmological constant $\Lambda_{\rm cos}$.

## Applying the register

<!-- CLAIMS: C-011 -->
The group, connection, pairing, and fluid symbols here govern new work and the future manuscript appendix. Earlier checked standalone notes retain the local symbols tied to their equations and code outputs. The provenance lists which notes were compared and the unresolved work needed to apply the register across the final manuscript.
