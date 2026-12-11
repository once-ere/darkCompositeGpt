# Dark-spinor research brief

## Three active revisions

<!-- CLAIMS: C-001 -->
Investigate all three numbered revisions. Apply a separate revision number to each calculation, figure, conclusion, and completion record. Use the same notation for shared quantities and record each revision's field content, density, symmetries, interaction, regulator, and approximations.

## Shared pre-SL2 gauge prescription

<!-- CLAIMS: C-007 -->
Before SL2, all three matter revisions shared a gauge calculation in $\mathrm{SU}(2,2)$, the group of determinant-one complex matrices preserving a Hermitian form of signature $(2,2)$. It fixed the coframe, a basis of one-forms at a lattice cell, and the isotropic curvature background. It omitted the matter functional and set matter sources to zero. The auxiliary matrix collects the components of the extra one-forms in the coframe. The marginal is the remaining integral weight after integrating out some of those components. The common damping parameter $\epsilon>0$ multiplies the sum of squares of all real auxiliary entries in the Gaussian damping factor. The results below govern this shared sector (DS-G99v, DS-G99y).

## The three matter revisions

### Revision 1 — original one-field requirement

<!-- CLAIMS: C-002 -->
Keep one dark Dirac field and investigate a condensate of two positive-energy particles of that field. Keep ordinary spatial parity with square one on the one-particle representation. Test the original target of total angular momentum zero, total constituent spin zero, and odd parity. Work out the allowed channels and the limits of any obstruction, and distinguish any parity-even spin singlet or parity-odd spin triplet from the target. If the target is excluded under these conditions, publish the verified exclusion and its assumptions as the result for Revision 1.

<!-- CLAIMS: C-008 -->
Pre-SL2 damping result for Revision 1. The one-field requirement inherited the shared auxiliary gauge obstruction. At fixed positive quadratic coefficient, the original marginal diverged logarithmically as the common damping went to zero. The proof used zero matter sources. The fate of the marginal with the one-field matter sector fully integrated remains open (DS-G99v, DS-G99y).

### Revision 2 — two species of opposite intrinsic parity

<!-- CLAIMS: C-003 -->
Allow two dark Dirac species of opposite intrinsic parity. Investigate the mixed-species spin-singlet pseudoscalar in a finite-density gas. State the gauge and flavor representations, the conserved particle numbers or chemical potentials, and the mediator's contribution to the pairing kernel. Check when the normal and paired states are stable, including unequal populations and the parameter range in which each approximation is valid.

<!-- CLAIMS: C-009 -->
Pre-SL2 damping result for Revision 2. Allowing opposite intrinsic parities left the shared auxiliary gauge calculation subject to the same logarithmic divergence. The calculation fixed the gauge background and switched off matter sources. The fate of the marginal with both species and their paired response fully integrated remains open (DS-G99v, DS-G99y).

### Revision 3 — neutral particle–antiparticle vacuum condensate

<!-- CLAIMS: C-004 -->
Investigate a spin-singlet pseudoscalar made of a dark particle and its antiparticle at zero net dark fermion density in the vacuum. Define the neutral order parameter and test whether a parity-invariant interaction can spontaneously generate it. Compare the symmetric and condensed vacuum energies, identify the onset and the stable solution, and distinguish a bound-state pole, a two-particle continuum, and a vacuum with a nonzero expectation value. Track any contact interaction separately from zeugon exchange and determine what each contributes.

<!-- CLAIMS: C-010 -->
Pre-SL2 damping result for Revision 3. The neutral particle–antiparticle vacuum target inherited the same gauge-sector divergence. The proof used the source-free auxiliary action. The fate of the marginal with the neutral condensate and its vacuum response fully integrated remains open (DS-G99v, DS-G99y).

## What the pre-SL2 proof establishes

<!-- CLAIMS: C-011 -->
At fixed positive quadratic coefficient, the coefficient of the logarithm survived positive rescaling of the damping in the local normal form. Subtracting the logarithmic term gave a finite distribution, meaning a continuous linear functional on smooth test functions of compact support. This proves existence for that fixed background and the specified subtracted functional. For tests that detect the nonzero logarithmic coefficient, the unmodified marginal has no finite limit (DS-G99v, DS-G99y, DS-G99z).

<!-- CLAIMS: C-012 -->
When the admitted curvature domain includes the point where the quadratic coefficient vanishes, the auxiliary action retains only the determinant term. At that point the tested reduced integral grows as $\epsilon^{-3/2}$. The positive-coefficient logarithmic subtraction therefore fails as a prescription that must give a finite limit at each admitted fixed background. Distributional convergence after integrating over curvature remains open. This is the specific failure of the attempted common prescription before the SL2 fallback (DS-G97a).

<!-- CLAIMS: C-013 -->
Open for Revisions 1, 2, and 3. A common renormalized gauge measure for dynamical links and coframes, its interacting continuum limit, and the effect of each revision's complete matter functional remain unresolved. The tests do not establish a general impossibility theorem for other regulators, other subtractions, or a changed integration domain.

## Shared calculations and reporting

<!-- CLAIMS: C-005 -->
Compare the Cornwall–Jackiw–Tomboulis effective action, Hubbard–Stratonovich transformation, and a Kohn–Sham construction for the same specified dynamics wherever the channel exists. Identify which equations follow independently and which follow from imposing the same truncation. Compute the ground state, first excitation or continuum threshold, and gap where defined. Derive and check the kinetic and potential terms for each effective action, with code, figures, and provenance.

<!-- CLAIMS: C-006 -->
Continue the common M31 geometry, corrected Lord coupling, compact gauge breaking and anomaly checks, gravitational stress, and dark-matter and dark-energy tests. Attribute each result to its field content and assumptions. Use Wolfram Language, Cargo-compatible pure Rust, and Python for the requested calculations under the project's solver rules. Continue the other revisions when a process reaches the 360-second limit, and publish each completed object directly to GitHub main.
