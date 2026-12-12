# Dark composite matter and quantum gravity

## Start here

- [Charged-vector relic manuscript](manuscript/charged_vector_relic.pdf) is the focused Physical Review D draft. [REVTeX source](manuscript/charged_vector_relic.tex) · [Numerical provenance and replay](manuscript/charged_vector_relic_provenance.md).
- [Toward Quantum Gravity](research/dark_spinor/toward_quantum_gravity.pdf) is the broad research manuscript.
- [The three matter questions](research/dark_spinor/project_brief_revisions.md) records the one-field, opposite-parity two-field, and neutral particle–antiparticle revisions.
- [SL2 measure tutorial](research/dark_spinor/SL2/sl2_measure_tutorial.pdf) teaches the geometry and the meaning of the coupled measure.
- [Complete research archive](archive/README.md) provides the original calculations, code, data, figures, provenance, and instructions for reproducing them.

## What the candidate calculations establish

| Candidate | Result |
|---|---|
| Charged massive vector, or zeugon | The benchmark closes the elementary fermion decay channels. At dark fine-structure constant 0.1 and the prescribed initial dark-to-visible temperature ratio 0.5, a benchmark with direct annihilation and ground-state capture fits the observed density at about 19.4 TeV. The fit leaves full reaction networks and cosmological perturbations open. [Decay threshold](research/dark_spinor/zeugon_decay_width.pdf) · [Annihilation](research/dark_spinor/zeugon_annihilation.pdf) · [Capture and thermal fit](research/dark_spinor/zeugon_ground_capture.pdf) |
| Opposite-intrinsic-parity pair | Two species permit the required odd-parity spin-singlet channel in the projected interaction. No absolute population is established. The one-field version excludes that channel under the stated parity assumptions. [One-field exclusion](research/dark_spinor/revision1_one_field_result.pdf) · [Two-field saddle](research/dark_spinor/revision2_mixed_pair_imbalance.pdf) |
| Neutral particle–antiparticle branch | The tested contact model gives a neutral saddle and a massive excitation. In the stated matching prescription that excitation decays rapidly into dark photons. The vacuum energy and excitation abundance are distinct observables. [Excitation and abundance](research/dark_spinor/revision3_absolute_abundance.pdf) |

The charged vector is the leading candidate investigated here. Its existence as a parameterized candidate, its thermal fit, and an observational identification are distinct claims.

## What the geometry calculations establish

The original noncompact prescription has a documented [obstruction](research/dark_spinor/su22_option_one_assessment.pdf). The SL2 revision gives [a correlated temporal-curvature measure](research/dark_spinor/SL2/sl2_correlated_temporal_curvature.pdf) with finite Wilson traces and [a coupled fermion result](research/dark_spinor/SL2/sl2_rough_time_fermion.pdf) at finite Pauli–Villars scale. The [large-scale subtractions](research/dark_spinor/SL2/sl2_correlated_pv_asymptotics.pdf) and [winding trace obstruction](research/dark_spinor/SL2/sl2_winding_wilson_spatial_limit.pdf) state where those constructions stop. Corrections to Lord's ansatz are recorded for [Section 4](research/dark_spinor/lord_section4_erratum.pdf) and [Section 5](research/dark_spinor/lord_section5_source_erratum.pdf).

## Keep main small

Main is the reader edition. Publish the current paper, its build inputs and provenance, and only the evidence needed to follow its claims. Store exploratory calculations and intermediate compilations in the research workspace. Link reproducibility materials to a fixed commit containing the full source and data. Use releases or archived commits for dated PDFs that readers still need.

From the checkout root, select exact files to publish. Include the changed source, PDF, and provenance together where applicable.

    ./push_to_main.sh --once -- research/dark_spinor/toward_quantum_gravity.pdf

For a 60-second loop over the same selected files, use the following command and stop with Ctrl-C.

    ./auto_push_every_60s.sh -- research/dark_spinor/toward_quantum_gravity.pdf

The script prints the commit hash after a successful push. Open [main on GitHub](https://github.com/once-ere/darkCompositeGpt/tree/main) to see the reader edition. Git and Python 3 are required.
