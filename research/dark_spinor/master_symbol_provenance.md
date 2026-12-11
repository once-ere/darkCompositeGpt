# Master symbol provenance for the dark-spinor project

## Scope

<!-- CLAIMS: C-001 -->
This register sets the notation for new manuscript work. It records aliases already used in the supplied M31 context, Lord’s equations, and the current dark-spinor research notes. Preserve an original symbol when transcribing a source equation, then give its project name before using it in a new derivation. Standard dummy indices may be reused within a defined equation. A source heading or file name in the provenance identifies where notation came from.

## M31, spin, and the dark fields

<!-- CLAIMS: C-002 -->
Use M31 for the four-real-dimensional Hermitian bi-quaternion space. Write its point as $X_{\rm M31}=x^0 I_2+x^j\sigma_j$, with $x^\mu$ real coordinates, $j=1,2,3$, $I_2$ the two-by-two identity, and $\sigma_j$ the Pauli matrices. Keep $M_{\rm LL}$ for the context’s algebra-to-matrix map, $\mathbb L_{\rm LL}$ for its Lorentz super-loop, and $\mathfrak s_{\rm LL}$ for the commuting spinor-charge subspace. For a spinor charge the expression $\mathbf b\mathbf e_4$ uses its bi-quaternion coefficient $\mathbf b$ and the fourth imaginary octonion unit $\mathbf e_4$. None of these symbols labels a quantized dark field.

<!-- CLAIMS: C-003 -->
Write $\hat\Psi_{\rm LL}$ for the context’s isospin doublet of Dirac fields. Write $\hat\Psi_{d,A}$ for the dark Dirac operator, where $A=1,2,3$ indexes the compact adjoint. Existing notes use $\hat\Psi_A$ or $\Psi_A$ for the same dark field or its Grassmann variable. In the opposite-parity variation use $\Psi_{d,+,A}$ and $\Psi_{d,-,A}$, aliases of $\Psi_{+,A}$ and $\Psi_{-,A}$. The parity labels belong to the field names. $S_{\rm pair}$ denotes constituent spin, $\ell$ relative orbital angular momentum, and $J_{\rm pair}$ their total angular momentum. Use $s_{\rm W}$ for the determinant-one two-spinor transformation. Use $S_{\rm D}=\operatorname{diag}(s_{\rm W},(s_{\rm W}^\dagger)^{-1})$ for its lift in Lord’s order and $\mathsf P_{\rm W}=\begin{pmatrix}0&I_2\\I_2&0\end{pmatrix}$ for constant Weyl block exchange. The context lift in the M31 Dirac order is $S_{\rm M31}=\mathsf P_{\rm W}S_{\rm D}\mathsf P_{\rm W}$. Specify the order for any formula that acts on a Dirac column or picks a chirality (L-S08).

## Clifford and connection symbols

<!-- CLAIMS: C-004 -->
Use local $\gamma^a$ and curved $\gamma^\mu=e_a{}^\mu\gamma^a$ with $\eta=\operatorname{diag}(1,-1,-1,-1)$ and $\gamma^{ab}=[\gamma^a,\gamma^b]/2$. In the project’s chiral basis the flat-frame gamma matrices give $\gamma^5=i\gamma^0\gamma^1\gamma^2\gamma^3$ and $C_{\rm D}=i\gamma^2\gamma^0$, the chirality and charge-conjugation matrices. Context aliases are $\gamma^\mu_{\rm LL},\gamma_{\rm LL}^{\rm ch},C_{\rm LL}$. Lord’s $C_{ba}{}^e$ is the frame connection. It has frame field slot $b$, derivative slot $a$, and output slot $e$. $\epsilon=i\sigma_2$ is the two-component skew matrix. Write $\epsilon_{abcd}$ for four-index antisymmetric volume components with $\epsilon_{0123}=1$ and use $\varepsilon^\mu$ for the polarization vector of a vector field.

<!-- CLAIMS: C-005 -->
Use $e_a{}^\mu$ for the inverse tetrad in $\gamma^\mu=e_a{}^\mu\gamma^a$ and $e^a{}_\mu$ for its inverse coframe. Lord names these arrays $h_a{}^\mu$ and $h_\mu{}^a$. For his auxiliary connection use $q_{\rm L}$ for the printed coupling $g$ and keep $a_{abc}=-a_{acb}$ for its antisymmetric coefficient. Write $\mathcal A^{\rm L}_a=(q_{\rm L}/2)a_{abc}\gamma^{bc}$ in his ordered-sum convention. His spin derivative is $d_a-\mathcal A^{\rm L}_a$, where $d_a$ is the frame derivative. The project coordinate spin derivative is $\partial_\mu+\Omega_\mu$, with $\mathcal A^{\rm L}_\mu=e^a{}_\mu\mathcal A^{\rm L}_a$. Then $\Omega_\mu=-\mathcal A^{\rm L}_\mu$ in a common spin basis, or $\Omega_\mu=-\mathsf P_{\rm W}\mathcal A^{\rm L}_\mu\mathsf P_{\rm W}$ when translating from Lord’s native block order to M31 (L-D07, L-S08). Use $\Gamma^\rho{}_{\mu\nu}$ for the coordinate affine connection and state slot order. Lord’s affine presentation has the field slot first. The torsion-free project presentation may use the ordinary symmetric lower slots.

<!-- CLAIMS: C-006 -->
Use $R^\rho{}_{\sigma\mu\nu}$ for the torsion-free curvature acting on upper coordinate components by $[\nabla_\mu,\nabla_\nu]v^\rho=R^\rho{}_{\sigma\mu\nu}v^\sigma$, and $R_{\rm sc}$ for its scalar contraction. Lord’s $R_{\mu\nu\rho}{}^\sigma$ is the curvature coefficient in the commutator acting on a covector with torsion included separately. Preserve its slot order and derivative convention when deriving his identities. Write $R_{\rm can}$ for an amplitude in the canonical scalar model, which uses $R$ locally. Use $T_{\mu\nu}$ for stress and $T_{\mu\nu}{}^\rho$ only for a stated torsion convention.

## Gauge fields and masses

<!-- CLAIMS: C-007 -->
Write $\mathcal G_d$ for the candidate gauge group and $A_\mu^I$ for its compact internal vector components, with $I=1,2,3$ and Hermitian generators $T_d^I$. Use $F_{\mu\nu}^{d}$ for their curvature, distinct from the spin curvature $\mathcal F_{\mu\nu}^{\rm L}$. $g_d$ is the compact gauge coupling and $\alpha_d=g_d^2/(4\pi)$. The metric is $g_{\mu\nu}$ with determinant $g_{\rm det}$. Use $g_{\rm LL}$ only as a local group-element label in a translation of the context. These symbols represent distinct objects from $q_{\rm L}$.

<!-- CLAIMS: C-008 -->
Write $\mathcal Z_\mu=(A^1_\mu-iA^2_\mu)/\sqrt2$ for the positive zeugon field, $m_Z$ for its mass, $m_d$ for the dark fermion mass, $m_{\rm scr}$ for an inserted regulator mass, and $m_D$ for a density-response screening scale. The canonical scalar mass is $m_{\rm can}$, denoted $m$ in the rotating fluid calculation. Keep $\lambda_\varphi$ for the compact adjoint Higgs quartic and $\lambda_{\rm can}$ for an assumed canonical-condensate quartic.

### Zeugon and residual dark charge

<!-- CLAIMS: C-018 -->
The real adjoint scalar $\varphi^a$ has vacuum $\langle\varphi^a\rangle=v_d\delta^{a3}$, with vacuum magnitude $v_d$. This leaves the rotations generated by $T_d^3$ unbroken. Denote this local group by $\mathrm U(1)_d$ or $\mathrm U(1)_{\rm custodial}$. With $T_d^\pm=T_d^1\pm iT_d^2$, the algebra gives $[T_d^3,T_d^\pm]=\pm T_d^\pm$. The coefficient of $T_d^\pm$ in $A_\mu^a T_d^a$ is $\mathcal Z_\mu^\pm/\sqrt2$, where
$$
\begin{aligned}
\mathcal Z_\mu^\pm&=(A_\mu^1\mp iA_\mu^2)/\sqrt2,\\
\mathcal Z_\mu^\pm&\mapsto e^{\pm i\theta(x)}\mathcal Z_\mu^\pm,\\
A_\mu^3&\mapsto A_\mu^3+\partial_\mu\theta/g_d .
\end{aligned}
$$
Here $\theta$ is the local gauge angle and $g_d$ is the compact gauge coupling. The phase $e^{iq_d\theta}$ defines the dimensionless residual charge $q_d$. The two conjugate spin-one zeugons have $q_d=\pm1$ and equal tree mass $m_Z=g_dv_d$. The unbroken connection $A_\mu^3$ has neutral, massless quanta in the vacuum. The symbol $\mathcal Z_\mu$ without a sign denotes $\mathcal Z_\mu^+$ in the displayed field convention (DS-G07, DS-G11, DS-G72).

<!-- CLAIMS: C-019 -->
Every dark Dirac adjoint has components of residual charges $q_d=-1,0,+1$. Antiparticles carry the opposite residual charge. This weight is independent of the intrinsic-parity label that distinguishes the two Dirac species. In the fundamental representation the gauge rotation is $\exp(i\theta\sigma_3/2)$, with $\sigma_3=\operatorname{diag}(1,-1)$. The parameter in this embedding has period $4\pi$. At $2\pi$ the group element is the center element $-I_2$, with $I_2$ the two-dimensional identity, and acts trivially on adjoint fields. A fundamental doublet would therefore have weights $\pm\tfrac12$ in the same convention. The stated dynamical fermions are adjoints (DS-G07, DS-G29, DS-G46, DS-G73).

<!-- CLAIMS: C-020 -->
For a field of weight $q_d$ the residual derivative is $D_\mu=\partial_\mu-i g_d q_d A_\mu^3$. Thus the signed coupling is $g_dq_d$. In natural units with canonical normalization of the Abelian field, the leading static vacuum potential for charges $q_{d,1}$ and $q_{d,2}$ at separation $r$ is $V(r)=\alpha_d q_{d,1}q_{d,2}/r$, where $\alpha_d=g_d^2/(4\pi)$. Like charges repel and opposite charges attract. The benchmark $\alpha_d=0.1$ gives $g_d=1.120998243280$. The model assigns the gauge vectors ordinary electromagnetic charge zero and takes the global fermion-number phase to act only on the Dirac fields. The zeugon therefore has zero fermion number. Its dark gauge charge is the electric-type charge coupled to $A_\mu^3$ (DS-G10, DS-G12, DS-G38, DS-G72, DS-G74).

<!-- CLAIMS: C-021 -->
The conserved charge is the sum of residual weights over all particles, including the gauge vectors. The quadratic mass term $m_Z^2\mathcal Z_\mu^-\mathcal Z^{+\mu}$ is neutral, while a same-sign bilinear has charge $\pm2$. The ladder vertex transfers one unit between adjacent fermion weights. Write $\Psi_q$ for a fermion of residual charge $q$ and $\bar\Psi_q$ for its antiparticle of charge $-q$. A positive zeugon has the elementary channels $\Psi_0\bar\Psi_{-1}$ and $\Psi_{+1}\bar\Psi_0$ when $m_Z>2m_d$, where $m_d$ is their common tree mass. At $m_d=5m_Z$ both channels are kinematically closed. The neutral pair $\mathcal Z^+\mathcal Z^-$ can annihilate to two $A^3$ quanta. Charge conservation forbids a single zeugon from decaying when no kinematically accessible final state carries its total charge (DS-G07, DS-G29, DS-G30, DS-G31, DS-G32, DS-G75).

## Pair, shell, and cosmological notation

<!-- CLAIMS: C-009 -->
Use $\mathcal P_d$ for the one-species local pair operator and $\mathcal P_{\rm mix}$ for the opposite-parity operator. In a shell use $\Delta_{\rm pair}$ for the complex auxiliary pairing field, $d_{\rm gap}=|\Delta_{\rm pair,0}|$ for its positive stationary modulus, $\omega_c$ for the half-width, and $\xi$ for energy relative to the Fermi surface. Keep $\Delta_{\rm can}$ for a separately normalized canonical field. A field normalization connecting it to $\Delta_{\rm pair}$ remains **NOT COMPUTED**. Use $\Omega_{\rm pair}$ for the grand potential and $\omega_{\rm ret}$ for real probe frequency. Existing dynamical notes use $\Omega$ for that frequency. $N_0$ is the density of states used with one shell branch. The schematic $\tau_i$ in the shell are Nambu particle-hole Pauli matrices and should be written $\tau_i^{\rm N}$. The background context uses $\tau_\iota$ for isospin Pauli matrices. Write $G_{\rm sh}$ for a selected shell attraction and $\lambda_{\rm sh}=N_0G_{\rm sh}$. This includes $G_s$, $G_{\rm eff}$, or a positive eigenvalue $G_+$ when the specific benchmark is named.

<!-- CLAIMS: C-010 -->
Use $\mathsf G_{\rm ch}$ for the charge-zero interaction matrix called $\mathcal G$ in the screened-shell note. Its basis is the state $|P\rangle=(|11\rangle+|22\rangle)/\sqrt2$ and $|N\rangle=|33\rangle$ in the two retained adjoint channels. Keep $f_{\rm pair}$ for normalized pair expectation and $f_{\rm Schw}=1-2G_NM/r$ for the Schwarzschild metric function, where $M$ is central mass and $G_N$ is Newton’s constant. Use $a_{\rm FLRW}(t)$ for the cosmological scale factor, $\rho_{\rm cos}$ for energy density, and $p_{\rm cos}$ for pressure. The radial and phase derivative coefficients use $Z_R^{(s,t)}$ and $Z_I^{(s,t)}$, distinct from the vector $\mathcal Z_\mu$. The ultraviolet cutoff $\Lambda_{\rm UV}$ in the dark interaction is independent of any cosmological constant $\Lambda_{\rm cos}$.

## Sourced Lord curvature and the Cartan branch

<!-- CLAIMS: C-011 -->
Use $\mathcal R^{\rm L}_{\mu\nu\rho\sigma}$ for Lord’s all-lowered curvature. His Ricci tensor is $R^{\rm L}_{\mu\nu}=g^{\rho\sigma}\mathcal R^{\rm L}_{\rho\mu\nu\sigma}$ and the project Ricci uses $g^{\rho\sigma}\mathcal R^{\rm L}_{\rho\mu\sigma\nu}$ in the torsion-free comparison. Write $j^{\rm L}_{\mu\nu}$ for Lord’s symmetric source, $j_{\rm tr}=g^{\mu\nu}j^{\rm L}_{\mu\nu}$ for its trace, and $J^{\rm L}_{\nu\rho\sigma}$ for his source-current curl. Use $K(g,j^{\rm L})$ for the four-slot product of the metric and the source in corrected Eq. (5-21). Write $C_{\rm Weyl}$ for the Weyl curvature. For the real-coordinate massive translation call Lord’s printed coefficient $m_{\rm L}$ and the physical dark mass $m_d$ (L-D52, L-D53, L-D55, L-D59).

<!-- CLAIMS: C-012 -->
Write $\mathfrak h_{\rm L}$ for the Lorentz spin Lie algebra and $P_\kappa^a$ for the four Cartan generators, with $\kappa=\pm1$ their bracket-sign parameter and $\ell_{\rm C}$ the Cartan length. The independent Lorentz one-form is $\omega^{ab}$. The Cartan connection and curvature in the branch note are $\mathcal B$ and $\mathcal F$. Reserve $\Lambda_{\rm cos}=-3\kappa/\ell_{\rm C}^2$ for this branch with the project convention $G_{\mu\nu}-\Lambda_{\rm cos} g_{\mu\nu}=8\pi G_N T_{\mu\nu}$. The unconstrained residual kinetic analysis uses $K_{\rm copies}$ for the two-by-two Gram matrix on the two Lorentz-vector copies, distinct from the four-slot product above (DS-G18, DS-G19, DS-G21).

## Illustrative fixed-particle-number model

<!-- CLAIMS: C-013 -->
In the fixed-number pair example use $M_{\rm orb}$ for the number of pair orbitals and $N_{\rm pair}$ for the number occupied. This distinguishes the local shorthand $M,N$ from central mass and channel labels. $P_i^\dagger$ creates a spin-zero pair in orbital $i$, $\rho^{\rm pair}_{ij}$ is the corresponding pair density matrix, and $g_p$ is the assumed positive pair-transfer energy. The illustrative gap equals $g_p$ in the four-orbital fully paired sector and is distinct from the shell gap $d_{\rm gap}$ (DS-B24, DS-B25).

## Torsion, relic abundance, and dark radiation

<!-- CLAIMS: C-015 -->
For the Einstein–Cartan calculation let $G_N$ be Newton’s constant and use $\kappa_N=8\pi G_N$, printed as $\kappa$ in the standalone torsion derivation. The Cartan sign $\kappa=\pm1$ belongs to the bracket $[P_\kappa^a,P_\kappa^b]$ and is dimensionless. Use $K^{\rm EC}_{abc}$ for contorsion with the derivative slot first, and $A_5^a$ for the summed axial current, $\bar\Psi\gamma^a\gamma^5\Psi$ with the species and compact indices summed. The standalone torsion note uses $K_{abc}$ and $A^a$. Keep the metric-source tensor $K(g,j^{\rm L})$ and the gauge components $A_\mu^I$ separate (DS-G47, DS-G48).

<!-- CLAIMS: C-016 -->
In new abundance derivations write $x_Z=m_Z/T_d$ for the inverse dark temperature in zeugon-mass units and $Y_Z=n_Z/s_{\rm vis}$ for the combined yield of the charged states, where $n_Z$ is their total number density and $s_{\rm vis}$ is visible entropy density. Their dimensionless rate parameter is $\lambda_Z$ and the inverse scaled yield is $u_Z=1/(\lambda_ZY_Z)$. The abundance notes use $x,Y,\lambda,u$ locally. The projected-shell coupling remains $\lambda_{\rm sh}=N_0G_{\rm sh}$ with shell density of states $N_0$ and attraction $G_{\rm sh}$. Use $\Omega_Z$ for the zeugon density fraction and $\Omega_{\rm pair}$ for the pairing grand potential (DS-G41, DS-G50).

<!-- CLAIMS: C-017 -->
Write $T_d,T_{\rm vis},T_A,T_\gamma$ for dark-bath, visible-bath, late dark-vector, and visible-photon temperatures. Use $\xi_f=T_d/T_{\rm vis}$ evaluated around freeze-out and $\xi_\ell=T_A/T_\gamma$ at the stated late epoch. The shell $\xi$ retains its energy meaning. The counts $g_{s,d}$ and $g_{s,{\rm vis}}$ weight relativistic entropy in their own sectors. $\Delta N_{\rm eff}$ is a radiation density in units of one standard neutrino species (DS-G37, DS-G54, DS-G55).

## Applying the register

<!-- CLAIMS: C-014 -->
The group, connection, pairing, and fluid symbols here govern new work and the manuscript’s symbol appendix. Earlier checked standalone notes retain the local symbols tied to their equations and code outputs. The provenance lists which notes were compared and the unresolved work needed to apply the register across the final manuscript.
