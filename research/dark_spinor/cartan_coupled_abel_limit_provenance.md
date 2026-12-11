# Provenance of the coupled Cartan Abel and spacing tests

<!-- CLAIMS: C-001 -->
The geometric input is the isotropic-offset auxiliary potential on the diagonal branch $F=\operatorname{diag}(x,x,y,y)$ with two real independent amplitudes and prescribed measure $dx,dy$. The fixed positive coefficient $A$ controls the quadratic part. The cell action coefficient is $\alpha=a^4v$ at spacing $a$ and positive volume $v$. DS-G99t derives the resulting quartic potential and the Gaussian obtained by integrating the second amplitude. Installed Wolfram checks the restriction, change of variable and regulated Gaussian, and separately integrates the bounded Bessel subtraction. Rust evaluates the principal-branch Bessel series and integrates its absolutely convergent correction on $0\le t\le6$. The maximum tail and changes under doubled quadrature resolution are reported per row (DS-G99t).

<!-- CLAIMS: C-002 -->
DS-G99u multiplies the two-amplitude factor by the four-component grading Abel factor and normalizes it at $v=1$. Let $L_a=-\log a^4$ and consider a product of $a^{-4}$ independent identical cells. Rust reports the residual product logarithm after also removing the leading $v^{-3/2}$ power. Wolfram independently obtains its scaled coefficient $-\log v$ from the small-argument logarithm. The figure plots the scaled coefficient versus $1/L_a$ for the two nonunit volumes and includes the corresponding analytic limits (DS-G99s, DS-G99u).

<!-- CLAIMS: C-003 -->
Run from the repository root. Both commands print their retained check tables to standard output.

<!-- CLAIMS: C-004 -->
    rs=research/dark_spinor
    pkg="$rs/code/rust/cartan_coupled_abel/Cargo.toml"
    cargo build --release --locked --offline --manifest-path "$pkg"
    cargo run --release --locked --offline --manifest-path "$pkg"
    kernel=/Applications/Wolfram.app/Contents/MacOS/WolframKernel
    "$kernel" -noprompt -script "$PWD/$rs/code/wolfram/cartan_coupled_abel.wl"

<!-- CLAIMS: C-005 -->
The plotted inputs come from the last CSV column of the Rust output. The horizontal coordinate is $1/[-4\log a]$ at each sampled spacing (DS-G99u).

<!-- CLAIMS: C-006 -->
    for v in 0.75 1.25; do
      awk -F, -v v="$v" 'BEGIN {print "inverse_log,scaled"}
        NR>1 && $2==v {print 1/(-4*log($1))","$12}
      ' research/dark_spinor/results/cartan_coupled_abel_rust.csv > "cartan_spacing_v_$v.csv"
    done
