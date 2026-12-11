# Provenance of the SL2 transverse projection and frequency limit

<!-- CLAIMS: C-001 -->
The projected model uses two prescribed one-particle energies $\pm0.18$ relative to the chemical potential, temperature $0.006$, and spatial momentum transfer of magnitude $0.8$. The transverse current vertex on the particle and hole space is the identity matrix. The quadratic form for the Maxwell and auxiliary amplitudes supplies the exchanged covariance. The instantaneous pairing coefficient is chosen to give a gap $0.025$ when transverse exchange is absent. Rust solves for the anomalous self-energy and the coefficient of the fermionic frequency. Wolfram independently checks the Matsubara sum from the energy projectors, the inverse Gaussian matrix, and the residual of the fixed-point equations. The transverse polarization is recomputed as the anomalous self-energy and frequency coefficient vary (DS-B80).

<!-- CLAIMS: C-002 -->
Let $\delta\phi$ and $\delta Z$ denote displacements from the reference point. The infinite-frequency check uses the weighted norm
$$
\max(|\delta\phi|,|\delta Z|/5)
$$
about the center $\phi=0.02320073178666$ and $Z=1.00159591540854$. The two languages independently evaluate the derivative bounds and the residual of the truncated fixed-point equations. The 45-digit Wolfram evaluation uses the 8192 indices $n=0,\ldots,8191$ and the reflected indices $-n-1$. The proof adds an analytic tail bound to that residual and uses the uniform contraction constant $0.65$. The stated bound $5\times10^{-10}$ is a local bound for the projected fixed point (DS-B81).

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
