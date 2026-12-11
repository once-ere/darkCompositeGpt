# Provenance of the Revision 2 finite-momentum note

<!-- CLAIMS: C-001 -->
The benchmark uses the projected massive-zeugon shell and the zero-temperature grand-canonical ensemble of the uniform imbalance calculation at 33ae6b4. This stage assumes the same fixed density of states and coupling, linearizes the dispersions, and retains terms quadratic in a finite-momentum pair field. The finite-angle logarithm follows by integrating over unblocked normal states.

<!-- CLAIMS: C-002 -->
Rust solves the stationary angular equation, the local Wolfram kernel verifies the derivative and independently evaluates the maximum, and Python minimizes the integrated angular expression numerically. The source, run outputs, and CSV are at b10b047. The plot uses the Rust CSV without fitting. Its horizontal reference is the separate uniform thermodynamic result, while its marked maximum is the normal-state instability (DS-B28, DS-B30, DS-B31).

<!-- CLAIMS: C-003 -->
From the repository root, reproduce the benchmark and figure with the Cargo package and installed Wolfram kernel.

<!-- CLAIMS: C-004 -->
    rs=research/dark_spinor
    manifest="$rs/code/rust/mixed_pair_imbalance/Cargo.toml"
    cargo build --offline --locked --release --manifest-path "$manifest"
    cargo run --offline --locked --release --manifest-path "$manifest" \
      --bin finite_momentum
    python3 -B "$rs/code/python/mixed_pair_finite_momentum.py"
    calc="$PWD/$rs/code/wolfram/mixed_pair_finite_momentum.wl"
    wl=/Applications/Wolfram.app/Contents/MacOS/WolframKernel
    gtimeout -k 5 55 "$wl" -noprompt -run "Get[\"$calc\"];Exit[]"
    out=$(mktemp -d)
    cargo run --offline --locked --release --manifest-path "$manifest" \
      --bin finite_momentum -- --curve > "$out/mixed_pair_finite_momentum_curve.csv"
    fig="$PWD/$rs/code/figures/mixed_pair_finite_momentum_curve.tex"
    (cd "$out" && pdflatex -interaction=nonstopmode -halt-on-error "$fig")
    pdftoppm -r 145 -png -singlefile "$out/mixed_pair_finite_momentum_curve.pdf" \
      "$out/mixed_pair_finite_momentum_curve"
