# Provenance of the SL2 transverse projection and frequency limit

<!-- CLAIMS: C-001 -->
The model prescribes two shifted current patches with dispersions $\pm0.18$, temperature $0.006$, transfer $0.8$, a Nambu identity insertion, and a two-field transverse inverse block. The instantaneous pairing calibration gives $0.025$ at zero dynamical exchange. Rust solves the projected gap and normal map using independent loop arithmetic. Wolfram verifies the exact pole summation, the matrix reduction, and the full forward map on the same inputs. The exchange responds to both amplitudes through the exact current ring (DS-B80).

<!-- CLAIMS: C-002 -->
The infinite-frequency check uses the weighted norm
$$
\max(|\delta\phi|,|\delta Z|/5)
$$
about the center $\phi=0.02320073178666$ and $Z=1.00159591540854$. The two languages independently evaluate the derivative bounds and the finite-map defect. The 45-digit Wolfram evaluation uses 8192 positive fermion indices and their mirrors. The proof adds an analytic tail bound to that defect and uses the uniform contraction constant $0.65$. The stated bound $5\times10^{-10}$ is a local bound for the projected fixed point (DS-B81).

<!-- CLAIMS: C-003 -->
Run on the project computer from the repository root with stable Cargo.

<!-- CLAIMS: C-004 -->
    base=research/dark_spinor/SL2/code
    pkg="$base/rust/sl2_transverse_projection/Cargo.toml"
    cargo build --manifest-path "$pkg" --release --locked --offline
    cargo run --quiet --manifest-path "$pkg" --release --locked --offline
    kernel=/Applications/Wolfram.app/Contents/MacOS/WolframKernel
    for calc in sl2_transverse_projection sl2_transverse_contraction; do
      "$kernel" -noprompt -script "$base/wolfram/$calc.wl"
    done

<!-- CLAIMS: C-005 -->
The retained SL2 results are

<!-- CLAIMS: C-006 -->
    sl2_transverse_projection_rust.txt
    sl2_transverse_projection_wolfram.txt
    sl2_transverse_contraction_wolfram.txt

<!-- CLAIMS: C-007 -->
 The sl2\_matsubara\_tail figure plots the Rust bounds on the two map tails. The dimensionless transverse and pairing parameters specify an effective closure. A microscopic renormalization condition, full momentum integration, and real-frequency spectrum are outside its scope (DS-B80, DS-B81).
