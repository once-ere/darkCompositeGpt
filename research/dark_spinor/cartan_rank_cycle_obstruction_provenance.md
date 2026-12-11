# Provenance of the full-matrix Cartan cycle obstruction

<!-- CLAIMS: C-001 -->
DS-G99v holds the real cell action coefficient $\alpha>0$ and isotropic auxiliary coefficient $A>0$ fixed. It blocks the full auxiliary matrix into a real $3\times3$ matrix $B$, two real three-vectors, and a real scalar. The Gaussian integration produces $C=4A I_3+24\operatorname{adj}B$, with $I_3$ the identity and $\operatorname{adj}B$ the transposed cofactor matrix. For a real $3\times3$ matrix $M$, its singular values are the nonnegative square roots of the eigenvalues of $M^{\mathsf T}M$. Its rank is the number of positive singular values. Rank two means one zero singular value, and rank one means two. A singular value that tends to zero as the matrix approaches a rank-deficient point is called soft. A value that stays bounded away from zero in the region considered is called hard. Installed Wolfram expands the trace and determinant terms with arbitrary matrix entries. It verifies the adjugate identity, the two-dimensional transverse Jacobian at $X=\operatorname{diag}(1,6/5,-1)$ after $B=\sqrt{A/6}X$, and the Gaussian determinant of a damped singular pair. Rust independently verifies the rank-two witness and constrained diagonal determinant and evaluates the soft integral at positive damping. The logarithmic comparison is local on a compactly tested chart. It does not depend on extending the diagonal restriction to all $B$ (DS-G99v).

<!-- CLAIMS: C-002 -->
Run from the repository root. The scalar damping sequence and exact symbolic checks print to standard output.

<!-- CLAIMS: C-003 -->
    rs=research/dark_spinor
    pkg="$rs/code/rust/cartan_rank_cycle/Cargo.toml"
    cargo build --release --locked --offline --manifest-path "$pkg"
    cargo run --release --locked --offline --manifest-path "$pkg"
    kernel=/Applications/Wolfram.app/Contents/MacOS/WolframKernel
    "$kernel" -noprompt -script "$PWD/$rs/code/wolfram/cartan_rank_cycle.wl"

<!-- CLAIMS: C-004 -->
The figure uses the numerical normalized soft integral at $\alpha=0.7$, $R=0.1$, and six dampings $\epsilon$. It plots against the real logarithm of inverse damping and includes the exact limiting slope $2/\alpha$ (DS-G99v).

<!-- CLAIMS: C-005 -->
    tail -n +2 research/dark_spinor/results/cartan_rank_cycle_rust.txt
