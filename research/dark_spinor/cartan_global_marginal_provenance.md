# Provenance of the compact-test Cartan Abel marginal

<!-- CLAIMS: C-001 -->
The calculation uses an isotropic-curvature fixed-cell form with $\alpha>0$, $A>0$, real $B$, scalar constraint $d=4A\operatorname{tr}B+24\det B$, and Gaussian-pair matrix $C=4AI+24\operatorname{adj}B$. The normalized soft regulator is $\delta=2\epsilon/\alpha$ for common positive damping $\epsilon$. The two previously checked soft normal forms are verified by independent Rust and Wolfram runs. The extended classification combines the real characteristic polynomial on $d=\det C=0$ with tests on semisimple, Jordan and singular representatives. The exact symbolic Wolfram checks use arbitrary three-by-three entries for the determinant and differential identities and both signed rank-one representatives for the soft-block derivative (DS-G99v, DS-G99w, DS-G99x, DS-G99y).

<!-- CLAIMS: C-002 -->
Rust independently verifies the rank and derivative-matrix wedge on integral conjugate representatives. The two languages use distinct conjugations and report the squared Euclidean wedge norm in their own coordinates. Its zero or nonzero status is the relevant check. The positive-damping scale check reduces to the exact one-dimensional $\operatorname{arsinh}$ integral, and the boost check uses a two-dimensional Lorentz matrix with entries $5/4$ and $3/4$. The exact finite profile shift is $-2\ln c$ for a soft damping rescaled by $c>0$ (DS-G99y, DS-G99z).

<!-- CLAIMS: C-003 -->
From the repository root on the project computer, use stable Cargo and the installed Wolfram kernel. The commands reproduce the retained text for the global rank and regulator checks (DS-G99y, DS-G99z).

<!-- CLAIMS: C-004 -->
    base=research/dark_spinor/code
    pkg="$base/rust/cartan_global_marginal/Cargo.toml"
    cargo build --manifest-path "$pkg" --release --locked --offline
    cargo run --quiet --manifest-path "$pkg" --release --locked --offline
    source=research/dark_spinor/code/wolfram
    kernel=/Applications/Wolfram.app/Contents/MacOS/WolframKernel
    "$kernel" -noprompt -script "$source/cartan_global_marginal.wl"

<!-- CLAIMS: C-005 -->
The output is archived as cartan\_global\_marginal\_rust.txt and cartan\_global\_marginal\_wolfram.txt in the project's results directory. The mathematical argument uses compact support, so a finite collection of charts suffices for each test. The scale $\sigma$ in the subtracted logarithm $\ln(\sigma/\delta)$ is a convention. The construction leaves the fluctuating gauge and coframe integral outside its hypotheses (DS-G99y, DS-G99z).
