# Provenance of the Revision 2 imbalance benchmark

<!-- CLAIMS: C-001 -->
This calculation uses the projected massive-zeugon coupling of DS-B04 and DS-B05, adds a chemical-potential difference at fixed mean, and retains the uniform zero-temperature shell. The weak-shell crossing agrees with the form of the paramagnetic criterion in the analogous superconducting calculation. [Clogston, Physical Review Letters 9, 266 (1962)](https://doi.org/10.1103/PhysRevLett.9.266).

<!-- CLAIMS: C-002 -->
The installed Wolfram kernel evaluates the branch energy and resolves the gapless root, Rust uses the finite-shell primitives, and Python independently integrates the shell energy and the blocked gap equation. The six benchmark quantities agree to within $5\times10^{-11}$ in absolute value (DS-B28, DS-B29). The checked source and outputs are on main at 62d96b9. The Rust CSV records the stationary energies with the normal state used as zero.

<!-- CLAIMS: C-003 -->
From the repository root on the project Mac, run

<!-- CLAIMS: C-004 -->
    manifest=research/dark_spinor/code/rust/mixed_pair_imbalance/Cargo.toml
    cargo build --offline --locked --release --manifest-path "$manifest"
    cargo run --offline --locked --release --manifest-path "$manifest"
    python3 -B research/dark_spinor/code/python/mixed_pair_imbalance.py
    calc=research/dark_spinor/code/wolfram/mixed_pair_imbalance.wl
    gtimeout -k 5 55 /Applications/Wolfram.app/Contents/MacOS/WolframKernel \
      -noprompt -run "Get[\"$PWD/$calc\"];Exit[]"
    root="$PWD"
    out=$(mktemp -d)
    cargo run --offline --locked --release --manifest-path "$manifest" \
      -- --curve > "$out/mixed_pair_imbalance_curve.csv"
    (
      cd "$out" &&
        pdflatex -interaction=nonstopmode -halt-on-error \
          "$root/research/dark_spinor/code/figures/mixed_pair_imbalance_curve.tex"
    )
    pdftoppm -r 145 -png -singlefile \
      "$out/mixed_pair_imbalance_curve.pdf" "$out/mixed_pair_imbalance_curve"
