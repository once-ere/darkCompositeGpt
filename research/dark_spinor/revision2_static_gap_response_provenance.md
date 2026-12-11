# Provenance of the off-shell gap linear response

<!-- CLAIMS: P-001 -->
The reference gap, microscopic parameters, and shell approximation are archived at 7486a59. The Rust code preserves the former output and builds the linearization using the analytic fermion derivative and a symmetric derivative of the kernel at the reference surface gap. A nonlinear re-solve independently checks the response to the applied source. The installed Wolfram kernel solves the resulting linear systems by direct factorization and checks the weighted norms reported by Rust (DS-B44, DS-B48, DS-B49).

<!-- CLAIMS: P-002 -->
The code and output are recorded at 5a246e8. The figure uses the Rust response-to-gap ratio at each radial point (DS-B48). Reproduce from the repository root.

<!-- CLAIMS: P-003 -->
    rs=research/dark_spinor
    manifest="$rs/code/rust/mixed_pair_imbalance/Cargo.toml"
    out=$(mktemp -d)
    cargo run --offline --locked --release --manifest-path "$manifest" \
      --bin off_shell_gap -- --static-response
    cargo run --offline --locked --release --manifest-path "$manifest" \
      --bin off_shell_gap -- --static-matrix > "$out/matrix.csv"
    wl=/Applications/Wolfram.app/Contents/MacOS/WolframKernel
    DARK_STATIC_RESPONSE_MATRIX="$out/matrix.csv" \
      "$wl" -noprompt -script "$PWD/$rs/code/wolfram/mixed_pair_static_response.wl"
    cargo run --offline --locked --release --manifest-path "$manifest" \
      --bin off_shell_gap -- --static-curve > "$out/mixed_pair_static_response_curve.csv"
    fig="$PWD/$rs/figures/mixed_pair_static_response_figure.tex"
    (cd "$out" && pdflatex -interaction=nonstopmode -halt-on-error "$fig")
