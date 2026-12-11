# Provenance of the nonlinear plane-wave pairing note

<!-- CLAIMS: C-001 -->
The uniform and linear-onset reference calculations were published at 33ae6b4 and b10b047. The nonlinear reduction uses the same cutoff and density-of-states normalization. The direct-blocking term uses a fixed-angle mismatch, with the angular integral evaluated over the symmetric Fermi surface. The subtraction uses the normal energy of the shifted spectrum so that the limit at zero field is independent of the trial momentum (DS-B28, DS-B31, DS-B32, DS-B33).

<!-- CLAIMS: C-002 -->
The three implementations and run outputs are at 8d90042. Rust minimizes over bounded gap and momentum and bisects the energy difference at the crossing. Python uses split composite Simpson quadrature and checks local energy changes around the Rust candidates. The installed Wolfram kernel independently solves the stationarity conditions and crossing. Rust and Wolfram agree within $3\times10^{-12}$ in the crossing mismatch and $5\times10^{-8}$ for the gap and Doppler parameters at the crossing. Python agrees within $2\times10^{-12}$ in both reported energies. The figure uses the scan CSV emitted by Rust (DS-B32, DS-B33).

<!-- CLAIMS: C-003 -->
Reproduce the report and scan from the repository root with Cargo, Python 3, GNU timeout, the installed Wolfram kernel, and pdfLaTeX with PGFPlots. The published transcripts are in the `results` folder under the prefix `mixed_pair_nonlinear`.

<!-- CLAIMS: C-004 -->
    rs=research/dark_spinor
    manifest="$rs/code/rust/mixed_pair_imbalance/Cargo.toml"
    cargo build --offline --locked --release --manifest-path "$manifest" --bins
    cargo run --offline --locked --release --manifest-path "$manifest" \
      --bin nonlinear_plane_wave
    python3 -B "$rs/code/python/mixed_pair_nonlinear.py"
    source="$PWD/$rs/code/wolfram/mixed_pair_nonlinear.wl"
    kernel=/Applications/Wolfram.app/Contents/MacOS/WolframKernel
    gtimeout -k 5 55 "$kernel" -noprompt -run "Get[\"$source\"];Exit[]"
    out=$(mktemp -d)
    cargo run --offline --locked --release --manifest-path "$manifest" \
      --bin nonlinear_plane_wave -- --curve > "$out/mixed_pair_nonlinear_curve.csv"
    cmp "$out/mixed_pair_nonlinear_curve.csv" "$rs/figures/mixed_pair_nonlinear_curve.csv"
    fig="$PWD/$rs/code/figures/mixed_pair_nonlinear_curve.tex"
    (cd "$out" && pdflatex -interaction=nonstopmode -halt-on-error "$fig")
