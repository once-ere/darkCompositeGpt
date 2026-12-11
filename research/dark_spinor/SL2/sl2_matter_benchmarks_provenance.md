# Provenance for SL2 flat matter benchmarks

<!-- CLAIMS: C-001 -->
The mixed-species calculation starts with equal-mass positive-energy species with the same chemical potential $\mu>0$ and a renormalized attractive contact interaction. The vacuum scattering length $a_s$ defines the counterterm. The zero-temperature frequency integral is evaluated exactly for the instantaneous interaction. The dimensionless root is $\Delta/\mu$, with $\Delta$ the gap and $k_\mu=\sqrt{2m_f\mu}$. Rust uses rationalized quadrature over the mapped half-line and Wolfram integrates directly with an infinite endpoint. The inputs $1/(k_\mu a_s)=-0.5$ and $0$ are independent benchmarks rather than a fitted microscopic coupling (DS-B78).

<!-- CLAIMS: C-002 -->
The neutral scenario uses one Dirac adjoint of mass one, degeneracy $D=3$, a sharp spatial radius $\Lambda=4$, and $G=1.2G_c$. The Rust solver uses midpoint integration of the subtracted energy and an analytic integral for the saddle. Wolfram evaluates both primitives analytically and solves with higher precision. Holding the pseudoscalar amplitude $P_\star$ fixed as the cutoff changes tunes the quadratic coupling alone. The predicted logarithmic slope is $-D P_\star^4/(8\pi^2)$. The absolute vacuum constant is unspecified (DS-B79).

<!-- CLAIMS: C-003 -->
Reproduce the runs from the repository root using stable Cargo and the installed Wolfram application.

<!-- CLAIMS: C-004 -->
    base=research/dark_spinor/SL2/code
    pkg="$base/rust/sl2_matter_benchmarks/Cargo.toml"
    cargo build --manifest-path "$pkg" --release --locked --offline
    cargo run --quiet --manifest-path "$pkg" --release --locked --offline
    kernel=/Applications/Wolfram.app/Contents/MacOS/WolframKernel
    "$kernel" -noprompt -script "$base/wolfram/sl2_matter_benchmarks.wl"

<!-- CLAIMS: C-005 -->
The results are stored as sl2\_matter\_benchmarks\_rust.txt and sl2\_matter\_benchmarks\_wolfram.txt. The figure uses the retained cutoff and slope values (DS-B79).
