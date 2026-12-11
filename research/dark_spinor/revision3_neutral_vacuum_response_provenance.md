# Provenance of the Revision 3 contact-model pole

<!-- CLAIMS: C-001 -->
The uniform contact saddle and vacuum energy are recorded at 82f8ef1. The response uses zero external spatial momentum and the same sharp spatial cutoff. It retains the interband response from the filled negative-energy fermions at the chosen saddle.

<!-- CLAIMS: C-002 -->
The installed Wolfram kernel checks the four-component Clifford trace and factorization with arbitrary loop momentum. Python checks both spin blocks and evaluates the saddle and frequency integrals independently. Rust reuses the published static solution and independently integrates the retarded kernel below threshold. The six dynamic benchmark numbers agree within $10^{-12}$ (DS-G58, DS-G59). Source and outputs were published at 391807b. The new Rust binary leaves the original Cargo run behavior available.

<!-- CLAIMS: C-003 -->
Run from the repository root on the project Mac.

<!-- CLAIMS: C-004 -->
    manifest=research/dark_spinor/code/rust/neutral_vacuum/Cargo.toml
    cargo build --offline --locked --release --manifest-path "$manifest"
    cargo run --offline --locked --release --manifest-path "$manifest" --bin neutral_pole
    python3 -B research/dark_spinor/code/python/neutral_vacuum_response.py
    calc=research/dark_spinor/code/wolfram/neutral_vacuum_response.wl
    gtimeout -k 5 55 /Applications/Wolfram.app/Contents/MacOS/WolframKernel \
      -noprompt -run "Get[\"$PWD/$calc\"];Exit[]"
    root="$PWD"
    out=$(mktemp -d)
    cargo run --offline --locked --release --manifest-path "$manifest" \
      --bin neutral_pole -- --curve > "$out/neutral_vacuum_response_curve.csv"
    (
      cd "$out" &&
        pdflatex -interaction=nonstopmode -halt-on-error \
          "$root/research/dark_spinor/code/figures/neutral_vacuum_response_curve.tex"
    )
    pdftoppm -r 145 -png -singlefile \
      "$out/neutral_vacuum_response_curve.pdf" "$out/neutral_vacuum_response_curve"
