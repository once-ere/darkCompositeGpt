# Provenance of the reduced metric ultraviolet flow

<!-- CLAIMS: C-001 -->
The continuum flow equations are the four-dimensional background-field Einstein–Hilbert projection. Its definitions and normalization follow Eqs. (15)–(18). We vary the amplitude of the optimized shape by setting $R(y)=a(1-y)\Theta(1-y)$ for dimensionless Laplacian eigenvalue $y$ and amplitude $a>0$. This projection assumes that Newton and cosmological terms suffice for the test. [Saueressig et al., Foundations of Physics, Eqs. (15)–(18)](https://doi.org/10.1007/s10701-019-00263-1).

<!-- CLAIMS: C-002 -->
DS-G99i is the Rust threshold and stability calculation on GitHub main at 725490f. It bisects the reduced cosmological fixed-point equation on $0.10\leq\lambda\leq0.30$, evaluates smooth threshold quadratures with 256 and 512 Simpson panels, checks both beta residuals, and compares central differences at steps $10^{-6}$ and $2\times10^{-6}$. The real part of the critical exponent is the negative half-trace of the stability matrix and the absolute imaginary part comes from the negative discriminant. The figure input, `results/cartan_eh_frg_results.csv`, tabulates $g_*\lambda_*$, the product of the fixed dimensionless Newton and cosmological couplings, against $a$.

<!-- CLAIMS: C-003 -->
DS-G99j is the independent local Wolfram calculation on GitHub main at 668d1cc. For $a=1$ the thresholds reduce to rational functions of $\lambda$. The root uses 65-digit working precision and the beta-function Jacobian is differentiated symbolically. The flow integration uses IDA at machine precision with accuracy and precision goals of 10 and evolves in $t=\log(k/k_0)$. The initial arbitrary displacement $(0.02,-0.01)$ is measured in coordinates $(g,\lambda)$. The precision of the root solve and the precision of the integrated trajectory are recorded separately.

<!-- CLAIMS: C-004 -->
Run both checks from the repository root with stable Cargo and an installed Wolfram application. The commands display their results in the terminal.

<!-- CLAIMS: C-005 -->
    rs=research/dark_spinor
    cargo run --release --locked --offline \
      --manifest-path "$rs/code/rust/cartan_eh_frg/Cargo.toml"
    kernel=/Applications/Wolfram.app/Contents/MacOS/WolframKernel
    "$kernel" -noprompt -script "$PWD/$rs/code/wolfram/cartan_eh_frg.wl"
