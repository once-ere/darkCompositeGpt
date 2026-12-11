# Provenance of the Revision 3 three-method comparison

<!-- CLAIMS: C-001 -->
This stage uses the same neutral pseudoscalar contact and uniform saddle as 82f8ef1 and the zero-momentum retarded kernel at 2c1d2e4. It adopts a direct Hartree two-particle-irreducible functional and a quadratic reference with a Legendre density transform. [Cornwall, Jackiw, and Tomboulis, Physical Review D 10, 2428 (1974)](https://doi.org/10.1103/PhysRevD.10.2428).

<!-- CLAIMS: C-002 -->
The local Wolfram kernel checks the off-shell square identity and the matrix derivative of the retained two-particle-irreducible functional. Python evaluates the radial expressions independently by quadrature, and Rust uses the cutoff primitives and the stationary field from the same Cargo package. All eight scalar benchmark checks agree to within $10^{-12}$ (DS-G62, DS-G63). Code and archived outputs are on main at 26d96ee.

<!-- CLAIMS: C-003 -->
Run from the repository root on the project Mac.

<!-- CLAIMS: C-004 -->
    manifest=research/dark_spinor/code/rust/neutral_vacuum/Cargo.toml
    cargo build --offline --locked --release --manifest-path "$manifest"
    cargo run --offline --locked --release --manifest-path "$manifest" --bin neutral_methods
    python3 -B research/dark_spinor/code/python/neutral_vacuum_methods.py
    calc=research/dark_spinor/code/wolfram/neutral_vacuum_methods.wl
    gtimeout -k 5 55 /Applications/Wolfram.app/Contents/MacOS/WolframKernel \
      -noprompt -run "Get[\"$PWD/$calc\"];Exit[]"
