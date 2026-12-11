# Dark-spinor research handoff

## Checkpoint and mandate

<!-- CLAIMS: C-001 -->
This checkpoint was prepared on December 10, 2026, Pacific time, at the owner’s request before the weekly limit. The research source checkpoint verified on GitHub main is commit b10b047. Its full hash is recorded in the restart instructions. The handoff publication will be a later commit. The project is darkCompositeGpt. The working checkout is /Users/nsh/Developer/github/darkCompositeGpt and the publication destination is the [named GitHub main branch](https://github.com/once-ere/darkCompositeGpt/tree/main).

<!-- CLAIMS: C-002 -->
The owner explicitly authorized all three investigations. Revision 1 preserves the original one-field, two-positive-energy-particle, spin-singlet pseudoscalar requirement with ordinary parity. Revision 2 allows two Dirac species of opposite intrinsic parity and investigates their finite-density mixed pair. Revision 3 pursues a neutral dark particle–antiparticle condensate in the zero-density vacuum. The tracked brief and its provenance were published at 5a91869 in research/dark_spinor/project_brief_revisions.md and companion formats. The local prompt.txt was also amended and is intentionally ignored by Git. Use the tracked brief for the three scopes. If the ignored prompt is absent, use the owner’s original pasted brief or a local copy from the original Mac for the background and manuscript requirements.

## Shared foundation and corrected gravity

<!-- CLAIMS: C-003 -->
The candidate compact sector uses a vectorlike dark Dirac adjoint under SU(2), a real adjoint scalar vacuum along the third direction, and a residual Abelian group. The two massive vector components are the charged zeugon and its conjugate, with mass $m_Z$. The neutral residual vector remains massless. Compact and residual mixed-gravitational anomaly cancellations were checked for this displayed vectorlike spin theory. The local M31 spin action is matched to Lord’s Dirac convention by a constant block exchange. The constrained Cartan model has the Einstein–Cartan branch and a local gauge-covariant compensator formulation. Dynamical selection and a unitary quantum completion of the unprojected noncompact theory remain open (DS-G07, DS-G11, DS-G45, DS-G46, DS-G47, L-S08).

<!-- CLAIMS: C-004 -->
The Lord supplement records the original equation tags, derivations and errata. Its Section 4 and Section 5 status CSVs distinguish verified equations and assumptions. Use the corrected spin-connection law for the project’s active convention, the quarter trace in the frame extraction, the ordered-sum spin curvature normalization, and the corrected metric-source slots and Ricci sign when extending results. The isolated massive Lorentzian translation also requires the documented mass convention change. The supplement is research/dark_spinor/lord_gauge_theory_supplement.md, published at 21d7a2c. The root NEW HARD RULES.md section G and the master symbol register record the conventions. The original local Lord PDF is source material with a recorded checksum and is excluded from publication.

<!-- CLAIMS: C-005 -->
The dark-spinor, gravity and cosmology checks are classical or within explicitly reduced quantum models. The minimal Einstein–Cartan axial contact attracts a spin singlet, but in the stated 10 TeV comparison it is about $2.8\times10^{-29}$ of the projected massive-zeugon attraction. The two compact Higgs directions supply longitudinal vector modes. The opposite-parity paired state has one physical global phase mode under its assumptions, and a thermal gas of that mode is radiation-like. The illustrative rotating scalar fluid can be matter-like and gives deceleration as the sole source with no cosmological term. These calculations leave renormalized quantum stress and dark-energy viability open (DS-G42, DS-G43, DS-G44, DS-G48, DS-G49, DS-B22, DS-B23).

## Revision 1 outcome

<!-- CLAIMS: C-006 -->
For two positive-energy particles of one massive Dirac field with ordinary parity and isotropic rotations, zero total angular momentum requires orbital angular momentum equal to constituent spin. The spin singlet therefore has orbital angular momentum zero and even parity. The odd-parity total-angular-momentum-zero channel is a spin triplet with orbital angular momentum one. The compact adjoint commutant, with parity commuting with the compact action, is spanned by the identity. The positive-energy Dirac contractions and the independent angular algebra agree. The targeted spin-singlet pseudoscalar is excluded under these assumptions. This resolves Revision 1’s target; ground, excitation, and gap values for that excluded channel are undefined. An alternative allowed-channel condensate would be separately scoped (DS-G13, DS-G14, DS-G52, DS-G53).

<!-- CLAIMS: C-007 -->
The numbered result, provenance and check IDs are in revision1_one_field_result.md and its companions under research/dark_spinor at 62d96b9. The earlier general argument is recorded at e230ea2. The mixed-species and neutral vacuum results do not alter this one-field conclusion.

## Revision 2 status and next work

<!-- CLAIMS: C-008 -->
The mixed opposite-parity adjoints admit a spin-singlet pseudoscalar contraction. In the projected massive-zeugon finite-density shell, the static Hubbard–Stratonovich, separable two-particle-irreducible Cornwall–Jackiw–Tomboulis, and projected Kohn–Sham constructions agree at their common saddle. Here the pairing gap in units of the shell half-width is $0.005725711710$ at the balanced benchmark. The amplitude and phase kernels, and a normal-state screened exchange correction, were evaluated under their stated projections. The apparent amplitude feature in the balanced shell is at the two-quasiparticle threshold; the checked projected response contains no isolated subthreshold amplitude pole (DS-G14, DS-B05, DS-B07, DS-B15, DS-B16, DS-B18, DS-B19, DS-B20, DS-B21).

<!-- CLAIMS: C-009 -->
The uniform grand-canonical imbalance calculation gives a crossing at half the chemical-potential difference equal to $0.707103883524$ of the balanced gap. The gapless uniform stationary branch has negative curvature. The normal-state finite-momentum calculation at b10b047 gives an instability at $0.754433597525$ of the balanced gap, an optimal ratio of finite-momentum Doppler shift to half-mismatch of $1.199678640258$, and total pair momentum $0.001036442995$ in units of the zeugon mass. This is a linear instability of the normal state in the linearized shell. Nonlinear minimization among homogeneous, single-plane-wave, standing-wave and higher-mode states, self-consistent screened exchange, and a microscopic density functional remain open (DS-B28, DS-B29, DS-B30, DS-B31).

<!-- CLAIMS: C-010 -->
The uniform response writeup and figure are in revision2_mixed_pair_imbalance.md and its companions under research/dark_spinor at 33ae6b4. The newer finite-momentum code uses the mixed_pair_imbalance Cargo package binary finite_momentum, the matching Python and Wolfram scripts, three run logs and mixed_pair_finite_momentum_curve.csv. Those sources and samples are already published. A formal audited note and rendered figure for the finite-momentum onset were pending at checkpoint. Complete them before undertaking the nonlinear competition.

## Revision 3 status and next work

<!-- CLAIMS: C-011 -->
In the neutral vacuum benchmark the order parameter is $\langle\bar\psi i\gamma^5\psi\rangle$, summed over three compact adjoint components. At zero temperature and density a parity-invariant attractive contact yields a pair of degenerate symmetry-breaking minima in the uniform fermion determinant above a critical coupling. The dimensionless coupling is $g=G_P\Lambda^2$, with $\Lambda$ the sharp spatial cutoff. At bare mass $0.1\Lambda$, $g_c=6.748410544367$. At $g=1.25g_c$ the auxiliary field magnitude is $0.447798737522\Lambda$, the dressed fermion mass is $0.458828627405\Lambda$, and the vacuum energy shift is $-0.001221233001\Lambda^4$. These are regulated Hartree-contact values. They are neither full gauge-theory predictions nor absolute vacuum energies (DS-G56, DS-G57).

<!-- CLAIMS: C-012 -->
The retarded contact response has a positive-weight isolated pole at $0.895597475043\Lambda$, below the particle–antiparticle continuum at $0.917657254809\Lambda$. The uniform contact HS, direct Hartree two-particle-irreducible and reduced Legendre/Kohn–Sham constructions share the same saddle and projected temporal pole under the common truncation. Their coefficients are in different source variables. The latest spatial-response check keeps a fixed central loop momentum inside the cutoff and routes the propagators with momenta shifted by plus and minus one-half the probe momentum. Its gradient coefficient at zero frequency is $0.036343111038$. The small-momentum pole dispersion coefficient multiplying squared momentum in the squared pole energy is $1.102224313451$ in this prescription. A sharp spatial cutoff breaks boost invariance, and that coefficient does not establish a physical signal speed. The spatial code and results are published, with a fully audited spatial note still pending (DS-G58, DS-G59, DS-G62, DS-G63, DS-G64, DS-G65).

<!-- CLAIMS: C-013 -->
The massive-zeu­gon zero-transfer term projected onto this one pseudoscalar channel is attractive. At dark fine-structure coupling 0.1 and cutoff at or below the mediator mass, the matched dimensionless coupling is at most approximately 0.55851, below the exact lower critical bound $2\pi^2/3$. This test does not settle the finite-momentum exchange, massless vector, other Fierz channels or possible additional interactions. The next dynamical stage is a finite-momentum neutral kernel that separates the massive contribution from the residual massless contribution and controls the regulator. A full gauge-induced condensate, independent microscopic density functional, and renormalized stress remain open (DS-G60, DS-G61).

<!-- CLAIMS: C-014 -->
The published Revision 3 records cover the neutral vacuum, the retarded response, the massive-vector matching and the three-method comparison. Each record has a separate provenance file under research/dark_spinor. The relevant publication commits are 82f8ef1, 2c1d2e4, 26d96ee and 2bc6d5d. The neutral_vacuum Cargo package has binaries neutral_vacuum, neutral_pole, neutral_methods and neutral_gradient, with matching Python and Wolfram checks and archived results.

## Cosmology and manuscript checkpoint

<!-- CLAIMS: C-015 -->
The charged zeugon tree fermion decay channels close at the specified heavy-fermion benchmark, and the opposite-charge vector annihilation channel passes the threshold Ward and polarization checks. In the assumed one-channel thermal history, the CVODE/IDA abundance estimate matches the reference density near 8.75648 TeV without the Coulomb correction and 17.09944 TeV with it. This result depends on the stated fixed sector temperatures, maintained kinetic equilibrium and included channels. A separate entropy calculation establishes how the late dark radiation changes with assumed thermal histories. Kinetic decoupling, radiative capture, additional reactions, structure and observational viability remain open (DS-G29, DS-G30, DS-G31, DS-G32, DS-G41, DS-G50, DS-G54, DS-G55).

<!-- CLAIMS: C-016 -->
The current article is the eight-page APS research draft Toward Quantum Gravity at bf1ecc6, with the author Patrick Lee Nash, Ph.D., affiliation placeholder PROJECT QuantumGravity, a cover letter and submission information. The owner explicitly approved including the 1984 paper Identities satisfied by the generators of the Dirac algebra, DOI 10.1063/1.526141, as reference 2. The draft predates the separately numbered revision brief and its latest benchmarks. Update the manuscript after the branch work has been audited. The owner controls any APS submission. A submission-ready microscopic or cosmological result has not been established.
