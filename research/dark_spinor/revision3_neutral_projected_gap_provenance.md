# Provenance of the Revision 3 projected vacuum gap bound

<!-- CLAIMS: C-001 -->
The instantaneous equation retains the singlet pseudoscalar projection of the local matching at 26d96ee, with the separate massive and massless finite-transfer kernels used in the later static note at 01988c4. Its free-loop normalization is that of the uniform contact calculation at 82f8ef1. The kernel choice is a model assumption. A Coulombic two-particle energy level in a static Schrödinger calculation and a fixed point of this gap equation represent separate observables (DS-G56, DS-G60, DS-B36, DS-B37, DS-G66, DS-G67).

<!-- CLAIMS: C-002 -->
The code and reports are at 469d74a. Rust evaluates a closed-form row at zero external momentum and verifies the massive contribution against quadrature. Python integrates both zero-momentum contributions by composite midpoints. The installed Wolfram kernel verifies the compact factors by matrix trace and independently evaluates the radial integrals. For the three bare masses tested, the zero-momentum norms from all three implementations agree within $10^{-11}$. Each also tests an off-center row. The maximum over all momenta follows from the overlap argument in the note (DS-G66, DS-G67).

<!-- CLAIMS: C-003 -->
Use the following commands from the repository root. The archived reports are in the results folder with the prefix neutral_projected_gap.

<!-- CLAIMS: C-004 -->
    rs=research/dark_spinor
    manifest="$rs/code/rust/neutral_vacuum/Cargo.toml"
    cargo build --offline --locked --release --manifest-path "$manifest" --bins
    cargo run --offline --locked --release --manifest-path "$manifest" \
      --bin neutral_projected_gap
    python3 -B "$rs/code/python/neutral_projected_gap.py"
    src="$PWD/$rs/code/wolfram/neutral_projected_gap.wl"
    wl=/Applications/Wolfram.app/Contents/MacOS/WolframKernel
    gtimeout -k 5 45 "$wl" -noprompt -run "Get[\"$src\"];Exit[]"
