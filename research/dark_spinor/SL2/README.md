# SL2 research revision

## Gauge group and model definition

<!-- CLAIMS: C-001 -->
Use $\mathcal G_{\rm SL2}=\mathrm{SL}(2,\mathbb C)_{\rm Lor}\times\mathrm{SU}(2)_d$, where $\mathrm{SL}(2,\mathbb C)=\{S\in\mathrm{Mat}_{2\times2}(\mathbb C):\det S=1\}$. The independent compact factor acts internally and is retained for its charged gauge vectors, residual Abelian field and pairing tests. Use oriented time-oriented spin spacetimes with signature $(+---)$ and units $\hbar=c=1$.

<!-- CLAIMS: C-002 -->
The Lorentz factor acts on tangent vectors through $X=x^0 I_2+x^j\sigma_j\mapsto SXS^\dagger$ for the Hermitian representative $X$ and Pauli matrices $\sigma_j$. [Baez, Week 162](https://math.ucr.edu/home/baez/week162.html).

<!-- CLAIMS: C-003 -->
Take an invertible coframe $e^a{}_\mu$ and an independent Lorentz spin connection $\omega_\mu{}^{ab}=-\omega_\mu{}^{ba}$ as the geometric variables. Use first-order Einstein–Cartan dynamics as the baseline. Its gravitational density is $e(R(e,\omega)-2\Lambda_{\rm cos})/(2\kappa_{\rm grav})$, where $e=\det(e^a{}_\mu)>0$, $R$ is the scalar curvature of the connection, $\Lambda_{\rm cos}$ is a cosmological constant parameter, and $\kappa_{\rm grav}=8\pi G_N$ with Newton constant $G_N$. Minimal Dirac coupling uses the spin connection and the internal adjoint covariant derivative. Start with a canonical internal Yang–Mills term and a real adjoint scalar with canonical kinetic density $(D_\mu\varphi)^a(D^\mu\varphi)^a/2$ and potential $\lambda_\varphi(\varphi^a\varphi^a-v_d^2)^2/4$, where $\lambda_\varphi>0$ and $v_d>0$. Any further pairing interactions, kinetic terms, counterterms or closure equations must be explicitly justified and labeled as model inputs. The gravitational curvature and Clifford sign conventions must be stated before comparing contact signs.

<!-- CLAIMS: C-004 -->
Use the Dirac representation $D(S)=\operatorname{diag}(S,(S^\dagger)^{-1})$ of the Lorentz group with parity exchanging the two Weyl blocks. A dark Dirac field also transforms in the adjoint of the compact internal factor. Quantize the Dirac fields with Grassmann variables and the usual canonical anticommutation relations in the flat free limit. Track compact gauge charge, particle number, intrinsic parity and Lorentz representation separately.

## Three matter configurations in the SL2 revision

<!-- CLAIMS: C-005 -->
In configuration SL2.1 use one Dirac adjoint species and same-species particle pairing. Check total angular momentum, constituent spin, ordinary parity with square one, and Fermi antisymmetry for each internal channel. Report existence or exclusion for the requested zero angular momentum, spin zero, odd-parity channel. State explicitly whether a calculation projects onto an internal singlet.

<!-- CLAIMS: C-006 -->
In configuration SL2.2 use two Dirac adjoint species with opposite intrinsic parity and use independent particle-number chemical potentials when the interaction conserves both species numbers. Determine when their mixed spin-singlet pseudoscalar channel is allowed. Derive the selected microscopic or effective pairing kernel, check normal-state stability and imbalance, and solve the gap, screening and transverse vertex for every specified closure. Keep the repulsive and attractive pieces, the normal self-energy and the chemical-potential conditions explicit.

<!-- CLAIMS: C-007 -->
In configuration SL2.3 use a zero-net-number vacuum and a neutral particle–antiparticle order parameter. Use one adjoint Dirac species with the internal singlet contraction and pseudoscalar candidate $\sum_{A=1}^3\bar\psi_A i\gamma^5\psi_A$ with $\gamma^5=i\gamma^0\gamma^1\gamma^2\gamma^3$. Work out whether parity can break spontaneously with a parity-preserving action and regulator. Compare symmetric and paired vacuum energies. Identify the saddle, pole and continuum separately when defined. Fix the effective theory's mass, coupling, vacuum-energy normalization and regulator conditions before reporting any absolute energy or abundance.

## Recalculation and completion criteria

<!-- CLAIMS: C-008 -->
Derive the spin lift, Clifford identities and charge assignments, then recalculate internal symmetry breaking, masses, residual interactions and the admissible matter channels from these definitions. Rebuild Lorentz geometry, the Cartan torsion equation, the gravitational stress and spin currents, and their Noether identities in the stated conventions. State when a Levi-Civita conservation law applies.

<!-- CLAIMS: C-009 -->
Any use of Lord’s spinor curvature and sourced ansatz requires a fresh derivation with consistent index order and source terms. [E. A. Lord, Sections 4 and 5](https://doi.org/10.1017/S0305004100046879).

<!-- CLAIMS: C-010 -->
Construct the lattice action, a gauge-fixed integration density, and the finite-volume observables from the Lorentz spin connection and the coframe. State whether the compact fields are integrated or fixed. Define the boundary data, timelike frame domain, and conditioning used for each observable. Document real versus Euclidean integration, positive damping if used, noncompact tails, gauge constraints and normalization. Require proof or controlled tests for each distinct limit, including auxiliary regulator removal, infinite volume, lattice spacing and any physical positivity or unitarity claim. Recalculate frequency tails, spacing extrapolations and transverse vertex feedback under the actual SL2 action or a precisely named projection.

<!-- CLAIMS: C-011 -->
Compare the Cornwall–Jackiw–Tomboulis effective action, Hubbard–Stratonovich and Kohn–Sham constructions where the requisite interactions are defined. Derive ground-state and excitation calculations under the same assumptions when comparing methods. For cosmology provide the source, abundance and formation equations, background and initial data. Treat observational comparisons, absolute vacuum density and stable charged-vector populations as results only when their input parameters and normalization have been determined.

<!-- CLAIMS: C-012 -->
Define each technical term and symbol before its first use in prose, equations, tables, or figures. Identify the matrix when discussing its rank or singular values. Define the singular values and state what rank counts. Use self-contained Markdown, LaTeX and PDF with provenance and claim ledgers. Keep a new, local symbol register for every calculation. Put every Rust check in a Cargo package with manifest, lockfile and build instructions. Independently check results with the installed Wolfram application where applicable. State the tested regulator and physical scope in each result, stop a process that reaches the 360-second limit, and record a named handoff and provenance for any affected stage. Push each completed result directly to the repository's main branch and report the confirmed commit.
