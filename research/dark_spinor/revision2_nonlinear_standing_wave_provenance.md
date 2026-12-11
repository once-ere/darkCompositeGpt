# Provenance of the Revision 2 standing-wave trial

<!-- CLAIMS: C-001 -->
Use the same constant density of states, linearized dispersion, coupling, normal subtraction and grand-canonical ensemble as the single-wave benchmark at 8d90042. The standing wave retains the two opposite momentum harmonics and cuts each matrix element on its midpoint radial energy. Rust uses tridiagonal elimination and subtracts isolated-edge contributions at each frequency. A single wave's angular integral is evaluated separately around each blocking threshold (DS-B33, DS-B34, DS-B35).

<!-- CLAIMS: C-002 -->
The code and output are at 3712e73. On the same two eight-site Bloch chains, Rust elimination and Python dense pivoted determinants agree on the subtracted log determinant. The installed Wolfram kernel independently computes the dense determinants and the absolute spectral traces. The Rust frequency integral and Wolfram eigenvalue result agree within $10^{-12}$ for this finite-chain check (DS-B34).

<!-- CLAIMS: C-003 -->
The fixed trial uses Gauss–Legendre orders 28/16/12 and 42/22/14 for the angle, Bloch energy and each frequency segment. The Bloch quadrature splits at shell edge changes, and the last frequency segment extends to infinity via inverse frequency. A reduced cutoff of $20\Delta_0$ applies only to the interference integral as a diagnostic. The two single-wave terms retain the physical cutoff in all three reported runs (DS-B35).

<!-- CLAIMS: C-004 -->
From the repository root, reproduce the calculation and check the fresh Rust and Wolfram output. The archived copies are under the same filenames in `results`.

<!-- CLAIMS: C-005 -->
    rs=research/dark_spinor
    manifest="$rs/code/rust/mixed_pair_imbalance/Cargo.toml"
    cargo build --offline --locked --release --manifest-path "$manifest" --bins
    out=$(mktemp -d)
    {
      cargo run --offline --locked --release --manifest-path "$manifest" \
        --bin nonlinear_standing_wave
      cargo run --offline --locked --release --manifest-path "$manifest" \
        --bin nonlinear_standing_wave -- 174.65077716590787 .73 .907 .22 42 22 14
      cargo run --offline --locked --release --manifest-path "$manifest" \
        --bin nonlinear_standing_wave -- 20 .73 .907 .22 38 24 16
    } > "$out/mixed_pair_standing_wave_rust.txt"
    src="$PWD/$rs/code/wolfram/mixed_pair_standing_wave.wl"
    wl=/Applications/Wolfram.app/Contents/MacOS/WolframKernel
    gtimeout -k 5 45 "$wl" -noprompt -run "Get[\"$src\"];Exit[]" \
      > "$out/mixed_pair_standing_wave_wolfram.txt"
    python3 -B "$rs/code/python/mixed_pair_standing_wave.py" "$out"
