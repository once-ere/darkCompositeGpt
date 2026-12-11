# Provenance of the SU(2,2) completion assessment

<!-- CLAIMS: C-001 -->
The owner defined the first option on 11 December 2026 as an improved common positive-damping prescription, global gauge measure and continuum limit, and a full microscopic gap, screening and dynamical transverse vertex with cutoff removal. The authorized fallback is a standalone revision named SL2. The archived computation treats these as research outcomes rather than assuming a change of symbol defines a new theory.

<!-- CLAIMS: C-002 -->
The determinant-only check takes $A=0$ first and $\alpha=1$ in the cell action with auxiliary quartic $24\det F$. Here $d=24\det B$ is the scalar constraint coordinate of the upper real $3\times3$ block $B$, and $C=24\operatorname{adj}B$ is the matrix coupling the two integrated real vectors. The adjugate is the transposed cofactor matrix. For a real $3\times3$ matrix $M$, its singular values are the nonnegative square roots of the eigenvalues of $M^{\mathsf T}M$. Its rank is the number of positive singular values. Rank two means one zero singular value, and rank one means two. A singular value that tends to zero as the matrix approaches a rank-deficient point is called soft. A value that stays bounded away from zero in the region considered is called hard. The common damping is $\epsilon>0$ and the soft integrand after normalizing the scalar Gaussian is $\rho_\epsilon(d)/(d^2+4\epsilon^2)$ with $\rho_\epsilon(d)=e^{-d^2/(4\epsilon)}/(2\sqrt{\pi\epsilon})$. Rust directly integrates on the bounded angle $\arctan[d/(2\epsilon)]$ at two panel counts. Wolfram computes the exact complementary error function and limit $\sqrt\pi/4$ independently. The initial Rust panel counts did not satisfy the convergence comparison at the smallest damping. The retained counts are 240000 and 480000 (DS-G97a).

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
