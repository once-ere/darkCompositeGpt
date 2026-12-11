# Provenance of the dressed Cartan lattice regulator

<!-- CLAIMS: C-001 -->
DS-G99q constructs local forms from coframes and real Lorentz plaquettes, with residual site transformations acting at the link endpoints. The finite-cell action uses the oriented contraction of two curvature forms $W$ with the coframe and auxiliary terms. Rust compares a nonzero numerical cell before and after a finite boost transformation. Wolfram independently contracts a rational Lorentz example with the extra grading form included, checks the lift in a real subset preserving the off-diagonal Hermitian matrix of $\mathrm{SU}(2,2)$, and verifies the rooted tree transformation. The independent samples differ. Invariance of the quotient and Haar factors follows from the usual unimodularity criterion and left and right translation invariance (DS-G99q). [Folland, §2.6](https://books.google.com/books/about/A_Course_in_Abstract_Harmonic_Analysis.html?id=A7SNEQAAQBAJ).

<!-- CLAIMS: C-002 -->
DS-G99r tests the curvature of the plaquette $P=e^{aX}e^{aY}e^{-aX}e^{-aY}$ on a prescribed smooth constant-connection sample. Rust computes the maximum difference between $(P-P^{-1})/(2a^2)$ and the generator commutator $[X,Y]$ as the spacing $a$ decreases. Wolfram checks the leading coefficient exactly at $a=0$. The figure reproduces the four numerical errors and normalizes the line of slope one to the finest point. The check concerns classical consistency, while the cutoff-removed quantum integral remains **NOT COMPUTED** (DS-G99r).

<!-- CLAIMS: C-003 -->
Run from the repository root. The first two commands build and execute the exact package and the third launches the symbolic check.

<!-- CLAIMS: C-004 -->
    rs=research/dark_spinor
    pkg="$rs/code/rust/cartan_lattice/Cargo.toml"
    cargo build --release --locked --offline --manifest-path "$pkg"
    cargo run --release --locked --offline --manifest-path "$pkg"
    kernel=/Applications/Wolfram.app/Contents/MacOS/WolframKernel
    "$kernel" -noprompt -script "$PWD/$rs/code/wolfram/cartan_lattice.wl"

<!-- CLAIMS: C-005 -->
The figure input is the Rust output following its initial cell-invariance line (DS-G99r).

<!-- CLAIMS: C-006 -->
    tail -n +2 research/dark_spinor/results/cartan_lattice_rust.txt

<!-- CLAIMS: C-007 -->
DS-G99s computes a conditional grading integral at fixed cell coframe volume $v>0$ and positive coefficient $A_b$ of the real frame quadratic form of signature $(+---)$. Rust tests positive damping and the extrapolated phase against its closed polar formula. Wolfram independently integrates the four separated Gaussian factors and removes the damping from above. It also integrates the undamped absolute weight of one real grading component over $[-B,B]$. The damping figure uses the retained Rust real and imaginary columns with the exact Abel endpoint (DS-G99s).

<!-- CLAIMS: C-008 -->
    rs=research/dark_spinor
    pkg="$rs/code/rust/cartan_lattice/Cargo.toml"
    cargo run --release --locked --offline --manifest-path "$pkg" -- --grading
    kernel=/Applications/Wolfram.app/Contents/MacOS/WolframKernel
    "$kernel" -noprompt -script "$PWD/$rs/code/wolfram/cartan_grading_fresnel.wl"
