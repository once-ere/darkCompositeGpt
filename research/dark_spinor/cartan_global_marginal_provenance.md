# Provenance of the logarithmic subtraction in the Cartan marginal distribution

<!-- CLAIMS: C-001 -->
The derivation fixes the positive action factor $\alpha$, the positive mixed coefficient $A$, and the coframe. For the remaining real block $B\in\mathbb R^{3\times3}$ the Gaussian integral contains the scalar constraint $d=4A\operatorname{tr}B+24\det B$ and the matrix $C=4AI_3+24\operatorname{adj}B$ coupling the two integrated vectors. Here $I_3$ is the identity and $\operatorname{adj}B$ is the transposed cofactor matrix. The singular values of $C$ are the nonnegative square roots of the eigenvalues of $C^{\mathsf T}C$, counted with multiplicity. The kernel is $\ker C=\{x\in\mathbb R^3:Cx=0\}$ and the rank is the dimension of the image. The identity $x^{\mathsf T}C^{\mathsf T}Cx=\|Cx\|_2^2$ gives $\ker(C^{\mathsf T}C)=\ker C$, so $\dim\ker C$ counts the zero singular values. The regulator in the singular-value factors is $\delta=2\epsilon/\alpha$, where $\epsilon>0$ is the damping parameter of the original integral. Installed Wolfram verifies the determinant and differential identities for arbitrary matrix entries and checks the derivative of the $2\times2$ block at the two diagonal examples with $\operatorname{rank}C=1$. It also checks examples with $\operatorname{rank}C=2$, including a repeated eigenvalue with a one-dimensional eigenspace (DS-G99v, DS-G99w, DS-G99x, DS-G99y).

<!-- CLAIMS: C-002 -->
Rust independently verifies the rank and linear independence of the two differential coefficient matrices on integer conjugate examples. The two languages use distinct conjugations and report the sum of squares of the two-by-two minors formed from the two flattened coefficient matrices. Its zero or nonzero status is the relevant check. The positive-damping scale check reduces to the exact one-dimensional $\operatorname{arsinh}$ integral, and the boost check uses a two-dimensional Lorentz matrix with entries $5/4$ and $3/4$. Multiplying the scalar regulator by $c>0$ while keeping the subtraction fixed changes the finite constant by $-2\log c$ (DS-G99y, DS-G99z).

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
The results directory retains the Rust and Wolfram output for cartan\_global\_marginal. A finite collection of coordinate neighborhoods suffices for each test function because its support is compact. Let $\ell>0$ be a dimensionless subtraction scale and $\delta=2\epsilon/\alpha$ the normalized regulator. The finite part after subtracting the logarithmic coefficient times $\log(\ell/\delta)$ depends on $\ell$ through the logarithm of the ratio of scales. The proof fixes the coframe and does not integrate the fluctuating gauge and coframe fields (DS-G99y, DS-G99z).
