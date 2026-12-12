# Provenance and replay for the charged-vector relic manuscript

<!-- CLAIMS: C-001 -->
The compact model uses an adjoint Higgs field, massive residual-charge vectors $Z^\pm$, and a massless dark photon. The thermal benchmark varies the vector mass $M$ at fixed dark coupling and initial bath ratio. A pinned Git snapshot preserves the full calculation sources and data, including the auxiliary pairing and neutral-contact models.

<!-- CLAIMS: C-002 -->
The direct freeze-out and energy-moment checks are DS-G78 and DS-G85. The capture fit and the thermal rate comparison are DS-G87 and DS-G88. The decay threshold uses DS-G29 and DS-G30, and the threshold annihilation uses DS-G31 through DS-G33. (DS-G29, DS-G30, DS-G31, DS-G32, DS-G33, DS-G78, DS-G85, DS-G87, DS-G88.)

<!-- CLAIMS: C-003 -->
Make an independent replay checkout and select the exact data snapshot. The archived Rust solver follows the project's SUNDIALS convention and selects the linked CVODE implementation recorded in Cargo.lock.

<!-- CLAIMS: C-004 -->
    git clone https://github.com/once-ere/darkCompositeGpt.git darkCompositeGpt-replay
    cd darkCompositeGpt-replay
    git switch --detach 627f5ba6180c1bb9e9b32f91e26b23eda7eed39b
    base=research/dark_spinor
    toml="$base/code/rust/zeugon_boltzmann/Cargo.toml"
    cargo run --locked --release --manifest-path "$toml" \
      --bin kinetic_populations -- --capture

<!-- CLAIMS: C-005 -->
Use the local Wolfram Kernel for the independent Coulomb capture quadrature. The calculation selects the leading ground state and compares the effective capture channel with the direct annihilation rate at the specified bath-locked point.

<!-- CLAIMS: C-006 -->
    kernel=/Applications/Wolfram.app/Contents/MacOS/WolframKernel
    "$kernel" -noprompt \
      -script research/dark_spinor/code/wolfram/zeugon_ground_capture.wl

<!-- CLAIMS: C-007 -->
On 12 December 2026 the Rust replay reproduced the archived fitted mass $19.391707912\,\mathrm{TeV}$, total yield $2.255238031403\times10^{-14}$, and effective rate ratio about $0.4892433$. Wolfram independently reproduced the last ratio to the precision reported in the manuscript. The figure uses the archived direct-only and capture curves at their respective fitted masses. (DS-G85, DS-G87, DS-G88.)

<!-- CLAIMS: C-008 -->
The matter-channel comparisons are from the one-field angular momentum and parity calculation, the mixed-species projected shell, and the neutral-pole lifetime calculation. They have separate assumptions and do not enter the thermal fit. (DS-G13, DS-G14, DS-B28, DS-B29, DS-G99a, DS-G99b, DS-G99c.)
