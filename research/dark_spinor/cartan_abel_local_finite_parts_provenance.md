# Provenance for local Cartan Abel finite parts

<!-- CLAIMS: C-001 -->
The calculation keeps a positive action factor $\alpha$ fixed and uses a common positive damping $\epsilon$ on the real auxiliary variables. The witnesses involve the matrix $C=4A(I+\operatorname{adj}X)$ for real $3\times3$ $X$ and fixed $A>0$. Here $I$ is the identity and $\operatorname{adj}X$ is the transposed cofactor matrix. For a real $3\times3$ matrix $M$, its singular values are the nonnegative square roots of the eigenvalues of $M^{\mathsf T}M$. Its rank is the number of positive singular values. Rank two means one zero singular value, and rank one means two. A singular value that tends to zero as the matrix approaches a rank-deficient point is called soft. A value that stays bounded away from zero in the region considered is called hard. At $X=\operatorname{diag}(1,6/5,-1)$ one singular value is zero and its signed coordinate is transverse to the scalar Gaussian constraint. At $X=\operatorname{diag}(1,1,-1)$ two singular values become zero and a real $2\times2$ matrix describes the soft block locally (DS-G99v, DS-G99x).

<!-- CLAIMS: C-002 -->
The single-value check takes $s$ to be a signed coordinate whose magnitude is the vanishing singular value. It integrates a scalar Gaussian with exponent $-\beta s^2$ against the damped factor $(4\epsilon^2+\alpha^2s^2)^{-1/2}$. The subtraction is $(2/\alpha)\log(1/\epsilon)$. The reference at $\alpha=0.7,\ \beta=1.3$ is $-2.218471167495$. The Wolfram check uses the Bessel-function representation and tests cancellation of the auxiliary matching radius exactly (DS-G99w).

<!-- CLAIMS: C-003 -->
The two-value check uses the Frobenius radius $r$ of the soft block, Gaussian $e^{-\beta r^2}$, and normalized damping $\delta=2\epsilon/\alpha$. It subtracts $(2\pi^2/\beta)\log(1/\delta)$ and compares independent quadratures with $-\pi^2(\gamma_{\rm E}+\ln\beta)/\beta\simeq-6.374093666128$ at $\beta=1.3$, where $\gamma_{\rm E}$ is the Euler constant. Wolfram independently evaluates the chart derivative, the angular determinant identity and the spherical integral (DS-G99x).

<!-- CLAIMS: C-004 -->
Commands from the repository root reproduce the checks with stable Cargo and the installed Wolfram application. The first Rust mode prints the single-value results and the second prints the two-value results.

<!-- CLAIMS: C-005 -->
    pkg=research/dark_spinor/code/rust/cartan_abel_finite_part/Cargo.toml
    cargo build --manifest-path "$pkg" --release --locked --offline
    cargo run --manifest-path "$pkg" --release --locked --offline
    cargo run --manifest-path "$pkg" --release --locked --offline -- --double-soft
    source=research/dark_spinor/code/wolfram
    kernel=/Applications/Wolfram.app/Contents/MacOS/WolframKernel
    "$kernel" -noprompt -script "$source/cartan_rank_cycle.wl"
    "$kernel" -noprompt -script "$source/cartan_abel_finite_part.wl"
    "$kernel" -noprompt -script "$source/cartan_abel_double_soft.wl"

<!-- CLAIMS: C-006 -->
Files with prefix cartan\_abel\_finite\_part or cartan\_abel\_double\_soft in the repository results directory retain the CSV and Wolfram text. The plot uses the archived absolute errors, with matching radius $R=0.75$ for the scalar regulator. Its source is in the figures directory (DS-G99w, DS-G99x).

<!-- CLAIMS: C-007 -->
The subtraction scales follow the real variables and positive regulators in the two local normal forms. The finite functional changes with that convention (DS-G99w, DS-G99x).

<!-- CLAIMS: C-008 -->
Global compatibility with the gauge measure and a joint limit of the regulator and the cell spacing are NOT COMPUTED.
