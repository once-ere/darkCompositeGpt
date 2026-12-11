# Provenance of the divergence near a Cartan matrix of rank two

<!-- CLAIMS: C-001 -->
DS-G99v holds the real cell action coefficient $\alpha>0$ and isotropic auxiliary coefficient $A>0$ fixed. It writes the full auxiliary matrix in blocks into a real $3\times3$ matrix $B$, two real three-vectors, and a real scalar. The Gaussian integration produces $C=4A I_3+24\operatorname{adj}B$, with $I_3$ the identity and $\operatorname{adj}B$ the transposed cofactor matrix. Let $M\in\mathbb R^{3\times3}$, and let $M^{\mathsf T}$ denote its transpose. Define the singular values of $M$ to be the nonnegative square roots of the eigenvalues of $M^{\mathsf T}M$, counted with multiplicity. Define the kernel by $\ker M=\{x\in\mathbb R^3:Mx=0\}$ and the rank by $\operatorname{rank}M=\dim\{Mx:x\in\mathbb R^3\}$. Since $x^{\mathsf T}M^{\mathsf T}Mx=\|Mx\|_2^2$, where $\|\cdot\|_2$ is the Euclidean norm, $\ker(M^{\mathsf T}M)=\ker M$. Therefore exactly $\dim\ker M$ singular values are zero and exactly $\operatorname{rank}M$ are positive. Installed Wolfram expands the trace and determinant terms with arbitrary matrix entries. It verifies the adjugate identity, the determinant of the two-dimensional Jacobian matrix at $X=\operatorname{diag}(1,6/5,-1)$ after $B=\sqrt{A/6}X$, and the determinant from the Gaussian integration over $u,v$. Rust independently verifies the diagonal example with $\operatorname{rank}C=2$ and constrained diagonal determinant and evaluates the integral corresponding to the vanishing singular value at positive damping. The logarithmic comparison is local to a coordinate neighborhood, with a test function of compact support. It does not depend on extending the diagonal restriction to all $B$ (DS-G99v).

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
The figure uses the numerical integral for the vanishing singular value with action factor $\alpha=0.7$, coordinate interval $[-R,R]$ for $R=0.1$, and six positive damping parameters $\epsilon$. It plots against the real logarithm of inverse damping and includes the exact limiting slope $2/\alpha$ (DS-G99v).

<!-- CLAIMS: C-005 -->
    tail -n +2 research/dark_spinor/results/cartan_rank_cycle_rust.txt
