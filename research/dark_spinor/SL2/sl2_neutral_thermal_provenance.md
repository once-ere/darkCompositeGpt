# Provenance of the SL2 neutral thermal calculation

<!-- CLAIMS: C-001 -->
The benchmark uses an adjoint Dirac species with dimensionless fermion mass one, sharp spatial momentum cutoff $\Lambda=4$, and pseudoscalar coupling 1.2 times its zero-temperature critical value. Rust independently integrates the thermal saddle and searches for an interband response zero below the pair threshold. Wolfram verifies the exact Dirac projector trace and factorization, evaluates the thermal integrals at higher precision, and reruns the critical-temperature and amplitude solves (DS-B82).

<!-- CLAIMS: C-002 -->
The retarded result is the two-band, zero-spatial-momentum, collisionless calculation from the same ordered saddle. It compares the collective pole that approaches zero frequency as the temperature approaches its critical value from below with the two-quasiparticle threshold. The radiation example fixes initial temperature two and Hubble parameter 0.01 by convention. It computes an equilibrium temperature crossing in dimensionless units. It does not use a measured Hubble rate, a nucleation model or a nonequilibrium population equation (DS-B82).

<!-- CLAIMS: C-003 -->
Run from the repository root using stable Cargo and the installed Wolfram application.

<!-- CLAIMS: C-004 -->
    base=research/dark_spinor/SL2/code
    pkg="$base/rust/sl2_neutral_thermal/Cargo.toml"
    cargo build --manifest-path "$pkg" --release --locked --offline
    cargo run --quiet --manifest-path "$pkg" --release --locked --offline
    kernel=/Applications/Wolfram.app/Contents/MacOS/WolframKernel
    "$kernel" -noprompt -script "$base/wolfram/sl2_neutral_thermal.wl"

<!-- CLAIMS: C-005 -->
The SL2 results directory retains

<!-- CLAIMS: C-006 -->
    sl2_neutral_thermal_rust.txt
    sl2_neutral_thermal_wolfram.txt

<!-- CLAIMS: C-007 -->
 The temperature figure uses the Rust pole and threshold outputs. The comparison fixes the sharp cutoff and the same interaction in the thermal gap and interband response (DS-B82).
