# Provenance of the SU(2,2) completion assessment

<!-- CLAIMS: C-001 -->
The owner defined the first option on 11 December 2026 as an improved common positive-damping prescription, global gauge measure and continuum limit, and a full microscopic gap, screening and dynamical transverse vertex with cutoff removal. The authorized fallback is a standalone revision named SL2. The archived computation treats these as research outcomes rather than assuming a change of symbol defines a new theory.

<!-- CLAIMS: C-002 -->
The check sets the quadratic coefficient $A=0$ and the action factor $\alpha=1$, so the auxiliary action is $24\det F$, where $F$ is the real $4\times4$ auxiliary matrix. Here $d=24\det B$ is the scalar constraint coordinate of the upper real $3\times3$ block $B$, and $C=24\operatorname{adj}B$ is the matrix coupling the two integrated real vectors. The adjugate is the transposed cofactor matrix. Let $M\in\mathbb R^{3\times3}$, and let $M^{\mathsf T}$ denote its transpose. Define the singular values of $M$ to be the nonnegative square roots of the eigenvalues of $M^{\mathsf T}M$, counted with multiplicity. Define the kernel by $\ker M=\{x\in\mathbb R^3:Mx=0\}$ and the rank by $\operatorname{rank}M=\dim\{Mx:x\in\mathbb R^3\}$. Since $x^{\mathsf T}M^{\mathsf T}Mx=\|Mx\|_2^2$, where $\|\cdot\|_2$ is the Euclidean norm, $\ker(M^{\mathsf T}M)=\ker M$. Therefore exactly $\dim\ker M$ singular values are zero and exactly $\operatorname{rank}M$ are positive. The common damping is $\epsilon>0$ and on the diagonal family $B=\operatorname{diag}(1,1,z)$, with $z\in\mathbb R$, the integrand after removing the factor for the isolated positive singular value is $\rho_\epsilon(d)/(d^2+4\epsilon^2)$ with $\rho_\epsilon(d)=e^{-d^2/(4\epsilon)}/(2\sqrt{\pi\epsilon})$. Rust directly integrates on the bounded angle $\arctan[d/(2\epsilon)]$ at two panel counts. Wolfram computes the exact complementary error function and limit $\sqrt\pi/4$ independently. The initial Rust panel counts did not satisfy the convergence comparison at the smallest damping. The retained counts are 240000 and 480000 (DS-G97a).

<!-- CLAIMS: C-003 -->
The transverse benchmark uses the dimensionless pole energy $0.18$, temperature $0.006$, form scale $0.15$ and nonzero boson indices $1,4,16$. Rust compares the finite sum with the exact infinite sum and a strict bound on the omitted terms. Wolfram uses the two-pole Fermi-occupation expression and symbolically tests the vanishing longitudinal contraction of the transverse addition. Neither run assumes a microscopic Cartan action for this scalar benchmark (DS-B77).

<!-- CLAIMS: C-004 -->
From the repository root, use these commands with stable Rust and the installed Wolfram application.

<!-- CLAIMS: C-005 -->
    base=research/dark_spinor/code
    kernel=/Applications/Wolfram.app/Contents/MacOS/WolframKernel
    for calc in cartan_determinant_corner transverse_ward_completion
    do
      pkg="$base/rust/$calc/Cargo.toml"
      cargo build --manifest-path "$pkg" --release --locked --offline
      cargo run --quiet --manifest-path "$pkg" --release --locked --offline
      "$kernel" -noprompt -script "$base/wolfram/$calc.wl"
    done

<!-- CLAIMS: C-006 -->
The results directory retains the CSVs and companion Wolfram text for cartan\_determinant\_corner and transverse\_ward\_completion. The figures source su22\_completion\_checks.tex uses those CSV samples directly. The results are conditional on the stated scalar normal forms and do not resolve the removal of all interacting regulators (DS-G97a, DS-B77).
