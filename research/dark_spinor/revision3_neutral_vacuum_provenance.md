# Provenance of the Revision 3 contact vacuum benchmark

<!-- CLAIMS: C-001 -->
The model is a parity-invariant neutral pseudoscalar four-fermion contact with a sharp spatial cutoff and a uniform fermion-determinant approximation. Its use of a fermion gap equation is related to the method of Nambu and Jona-Lasinio. Their chiral theory has different interactions and symmetries. [Nambu and Jona-Lasinio, Physical Review 122, 345 (1961)](https://doi.org/10.1103/PhysRev.122.345).

<!-- CLAIMS: C-002 -->
The installed Wolfram kernel checks the closed radial primitives and stationary point. Pure Rust evaluates the primitives and brackets the nonlinear mass, while Python independently integrates the radial expressions by composite Simpson quadrature. The six benchmark numbers agree at the displayed precision (DS-G56, DS-G57). The published code and outputs are at b60f383. The Rust program also generates the potential curve from the same determinant.

<!-- CLAIMS: C-003 -->
Run from the repository root on the project Mac.

<!-- CLAIMS: C-004 -->
    cargo build --offline --locked --release \
      --manifest-path research/dark_spinor/code/rust/neutral_vacuum/Cargo.toml
    cargo run --offline --locked --release \
      --manifest-path research/dark_spinor/code/rust/neutral_vacuum/Cargo.toml
    python3 -B research/dark_spinor/code/python/neutral_vacuum.py
    calc=research/dark_spinor/code/wolfram/neutral_vacuum.wl
    gtimeout -k 5 55 /Applications/Wolfram.app/Contents/MacOS/WolframKernel \
      -noprompt -run "Get[\"$PWD/$calc\"];Exit[]"
    root="$PWD"
    out=$(mktemp -d)
    cargo run --offline --locked --release \
      --manifest-path research/dark_spinor/code/rust/neutral_vacuum/Cargo.toml \
      -- --curve > "$out/neutral_vacuum_curve.csv"
    (
      cd "$out" &&
        pdflatex -interaction=nonstopmode -halt-on-error \
          "$root/research/dark_spinor/code/figures/neutral_vacuum_curve.tex"
    )
    pdftoppm -r 140 -png -singlefile \
      "$out/neutral_vacuum_curve.pdf" "$out/neutral_vacuum_curve"
