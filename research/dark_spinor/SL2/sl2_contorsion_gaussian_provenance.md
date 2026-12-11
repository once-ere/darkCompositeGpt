# Provenance of the oscillatory contorsion integral

<!-- CLAIMS: C-001 -->
The calculation fixes the coframe and uses 24 real connection-difference coordinates $K_{abc}$ with $0\le a,b,c\le3$ and $b<c$. The other components obey $K_{acb}=-K_{abc}$. The Hessian $H$ is the matrix of second derivatives of the quadratic Einstein–Cartan term per unit coframe volume with respect to these components, with action sign minus the connection-commutator scalar (DS-G97e).

<!-- CLAIMS: C-002 -->
Rust obtains $H$ by polarizing the quadratic form and constructs the four orthogonal projections as polynomials in $H$ at gravitational coupling one. Wolfram computes the eigenvalue multiplicities exactly and directly inverts the regulated complex matrix. Both check the normalized source exponent, the finite-cell limit for a nonconstant external coframe and current, and the limiting phase $45/64$. The positive regulator is $\epsilon=s a_{\mathrm{lat}}^2$, where $s=a_{\mathrm{lat}}^4v$, $a_{\mathrm{lat}}$ is the dimensionless cell spacing, and $v$ is the coframe determinant. This regulator governs the quadratic contorsion integral (DS-G97g).

<!-- CLAIMS: C-003 -->
Run from the project root on the project computer.

<!-- CLAIMS: C-004 -->
    base=research/dark_spinor/SL2/code
    pkg="$base/rust/sl2_einstein_cartan/Cargo.toml"
    cargo build --manifest-path "$pkg" --release --locked --offline
    cargo run --quiet --manifest-path "$pkg" --release --locked --offline -- --gaussian
    kernel=/Applications/Wolfram.app/Contents/MacOS/WolframKernel
    file="$base/wolfram/sl2_einstein_cartan.wl"
    DARK_SL2_CONTORSION_GAUSSIAN=1 "$kernel" -noprompt -script "$file"

<!-- CLAIMS: C-005 -->
The output is retained in the SL2 results directory. The Rust and Wolfram files begin with the identifier DS-G97g. The unchanged default executions reproduce the prior Hessian and stationarity outputs byte for byte. The analytic limit compares normalized cell integrals at fixed coframe. An integration measure over the coframe is outside that conclusion (DS-G97e, DS-G97g).
