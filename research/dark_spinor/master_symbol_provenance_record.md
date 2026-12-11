# Sources for the master symbol register

<!-- CLAIMS: C-001 -->
The supplied context is context_M31.md, Sections 1, 3.2, 6.2–6.4, and 7–10. Its Section 13 lists the source symbols. The local context_M31 `copy.md` has the same SHA-256, so the two files supply the same text. The shared digest is recorded below.

<!-- CLAIMS: C-002 -->
~~~text
4126ae868a40d43849cd32f415ca4cc29a73b0b98ca16cab202310d5e83ead28
~~~

<!-- CLAIMS: C-003 -->
E. A. Lord, *General relativity from gauge invariance*, Proc. Camb. Philos. Soc. 69, 423–442 (1971), DOI 10.1017/S0305004100046862, printed pp. 433–441, supplies the spin gauge and gravitational notation. His field- and derivative-slot conventions and use of $g$ for a coupling motivate tagging the Lord spin connection and coupling independently of the compact internal gauge field and metric.

<!-- CLAIMS: C-004 -->
Geometry sources are listed below. Their source meanings are represented in the register by lettered frame versus coordinate indices, separately named spin and affine connections, and explicit curvature order.

<!-- CLAIMS: C-005 -->
Model and exchange sources are listed below. In these files several uses of $m$, $A$, $\Omega$, $G$, and $\lambda$ serve different local roles. The register assigns the field indices, gauge and channel matrix decorations, and labels for the screening, mediator, and canonical masses.

<!-- CLAIMS: C-006 -->
Pairing and fluid sources are listed below. Their files establish which trace and density-of-states conventions entered the example calculations and where the canonical scalar has an assumed normalization. The comparison `background_reference_comparison.md` retains names from the reviewed literature as source-specific names. Infrastructure documents and handoffs do not introduce model symbols.

<!-- CLAIMS: C-007 -->
~~~text
Geometry
lord_spin_group.md  lord_bivector_normalization.md
lord_auxiliary_transform.md  lord_frame_indices.md
lord_coordinate_transform.md  lord_affine_spin_curvature.md
lord_bianchi_erratum.md  lord_weak_coupling_erratum.md
lord_section4_erratum.md  dark_dirac_geometry.md
dark_gravitational_sources.md
Model and exchange
model_foundation.md  noncompact_gauge_kinetic.md
dark_pair_parity.md  zeugon_variational_binding.md
zeugon_shell_matching.md  screened_charge_zero_shell.md
normal_state_dark_screening.md
Pairing and fluid
bcs_figure_notes.md  dark_pairing_effective_action.md
dark_pair_real_frequency.md  dark_pair_spatial_action.md
dark_pair_2pi_shell.md  dark_rotating_fluid.md
~~~

<!-- CLAIMS: C-008 -->
The later audit added lord_m31_weyl_dictionary.md at d82774d, lord_mass_and_vacuum.md at 3ab01b3, and the full lord_gauge_theory_supplement.md at 21d7a2c. The source-current notation comes from lord_section5_source_erratum.md at 72d63f7. The added gauge and pairing sources are residual_lorentz_kinetic.md at 50c986b, constrained_cartan_gravity.md at 194a7c8, and finite_pair_condensate.md at 49bc1ac. These are inputs for new manuscript symbols and do not change the checked local notation in those calculations.

<!-- CLAIMS: C-010 -->
The revised manuscript and its symbol appendix were published at bf1ecc6. The added calculations are the Einstein–Cartan contact at b46eeff, the abundance integration at 4610d72 and 83a7bc5, and the dark-radiation density conversion at 2ec31df and entropy mapping at 2017d3e. Their local aliases motivated the new torsion, abundance, and temperature entries.

<!-- CLAIMS: C-020 -->
The charge definition uses the adjoint Higgs vacuum, the Hermitian generator convention and the residual charge spectrum established in the compact-model foundation at 9d61bac (DS-G07, DS-G11). The elementary ladder channels and threshold are checked in the prior decay calculation (DS-G29, DS-G30), the neutral two-vector annihilation in the threshold calculation (DS-G31, DS-G32), and the long-range Coulomb sign in the vacuum exchange and enhancement calculations (DS-G12, DS-G38). The residual fermion weights are also listed in the anomaly calculation (DS-G46). The fundamental weight comparison is the embedded subgroup $U=\exp(i\theta\sigma_3/2)$ with $\sigma_3=\operatorname{diag}(1,-1)$. In the convention that measures charge in fundamental units, the adjoint ladder has twice the fundamental weight. [Tong, monopole lectures, §2.1, p. 42](https://www.damtp.cam.ac.uk/user/tong/tasi/tasi.pdf#page=43).

<!-- CLAIMS: C-021 -->
Independent Python and installed Wolfram Language checks are archived at 9aff72a. DS-G72 tests the Higgs mass directions, the charged phases and the sign of the local connection shift. DS-G73 tests the fundamental and adjoint periods. DS-G74 checks the coupling normalization and sign products in the Coulomb coefficient. DS-G75 checks charge addition, the mass bilinear and the elementary threshold. The compact-model foundation inventories a dark sector without a visible portal (DS-G10). The charge definition assumes that the global fermion-number phase acts on the Dirac fields alone. The project calls this residual gauged subgroup $\mathrm U(1)_{\rm custodial}$. The notation $q_d$ refers to its weight (DS-G72, DS-G73, DS-G74, DS-G75).

<!-- CLAIMS: C-022 -->
~~~sh
rs=research/dark_spinor
python3 -B "$rs/code/python/zeugon_charge.py"
src="$PWD/$rs/code/wolfram/zeugon_charge.wl"
kernel=/Applications/Wolfram.app/Contents/MacOS/WolframKernel
gtimeout -k 5 50 "$kernel" -noprompt -run "Get[\"$src\"];Exit[]"
~~~

<!-- CLAIMS: C-009 -->
The rule demanding a master record is C6 in the supplied NEW HARD RULES.pdf. The matching rule applies to new writing. The revised draft has a symbol appendix. A final verification of notation across all source files remains open.
