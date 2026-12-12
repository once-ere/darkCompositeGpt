# Dark composite matter and quantum gravity

## Start here

- [Toward Quantum Gravity](research/dark_spinor/toward_quantum_gravity.pdf) is the broad research manuscript. Its [LaTeX source](research/dark_spinor/toward_quantum_gravity.tex) and [provenance](research/dark_spinor/toward_quantum_gravity_provenance.md) are available for review.
- [Matter configurations and acceptance criteria](research/dark_spinor/project_brief_revisions.md) records the one-field, opposite-parity two-field, and neutral particle–antiparticle branches.
- [SL2 measure tutorial](research/dark_spinor/SL2/sl2_measure_tutorial.pdf) introduces the geometry. The [rough-time fermion calculation](research/dark_spinor/SL2/sl2_rough_time_fermion.md) states the current interacting result and its restrictions.
- [Historical research records](archive/README.md) indexes the retired intermediate notes. The [complete file manifest](archive/files.csv) gives each original path and its fixed commit link.

## Dark matter candidates

- **Charged massive vector (zeugon).** The compact broken-symmetry model gives a conserved charge, and the benchmark mass ordering closes the tested fermion decay channels. The one-channel thermal calculation gives a conditional abundance fit. [Decay calculation](research/dark_spinor/zeugon_decay_width.md) · [Kinetic populations](research/dark_spinor/zeugon_kinetic_populations.md) · [Radiative capture](research/dark_spinor/zeugon_ground_capture.md)
- **Opposite-intrinsic-parity pair.** The two-field model admits the required spin-singlet odd-parity channel. The gap results depend on a projected interaction and leave the production history open. [Mixed pairing](research/dark_spinor/revision2_mixed_pair_imbalance.md)
- **Neutral particle–antiparticle branch.** The contact model provides a neutral saddle and conditional excitation abundances. The homogeneous vacuum term and a population of excitations have different cosmological roles. [Absolute abundance analysis](research/dark_spinor/revision3_absolute_abundance.md)

## What belongs on main

Keep the current manuscripts, the primary calculations that support their claims, required figures and data, and the provenance and run instructions needed to reproduce them. Build in a temporary directory or an ignored build directory. Keep scratch output and superseded drafts in the working checkout. Use Git history for old versions, and use a named directory such as research/dark_spinor/SL2/notes/wilson/ for a new published result.

## Publish selected files

From the checkout root, publish one completed update.

    ./push_to_main.sh --once -- research/dark_spinor/toward_quantum_gravity.tex

List every file that belongs to the update. Include the PDF, figures and provenance when they change. Omit --once to check that same list every 60 seconds. Stop the loop with Ctrl-C.

    ./auto_push_every_60s.sh -- research/dark_spinor/toward_quantum_gravity.tex

The script copies only the named files onto the current remote main branch. It refuses build output and flat archive restorations and prints the commit hash after a successful push. Open the [repository on GitHub](https://github.com/once-ere/darkCompositeGpt/tree/main) to view the published files. If Git reports a concurrent update, rerun the one-shot command. Python 3 and Git are required.
