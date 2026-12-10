# Noncompact gauge kinetic sign provenance

<!-- CLAIMS: C-001 -->
DS-G15 and DS-G16 are retained in GitHub main commit ab5bf83. The assumed action uses a constant adjoint-invariant bilinear form on the entire noncompact Lie algebra. The checked witness uses the fundamental $4\times4$ representation with preserved Hermitian form $H=\operatorname{diag}(1,1,-1,-1)$. Let $M^\dagger$ mean conjugate transpose. The generators satisfy $\operatorname{tr}(M)=0$ and $M^\dagger H+HM=0$.

<!-- CLAIMS: C-002 -->
DS-G15 computes two nonzero adjoint eigenvectors with real eigenvalues $+2$ and $-2$. The program verifies their matrix identities. Positive definiteness is excluded by applying the assumed adjoint invariance to either checked vector paired with itself. DS-G16 verifies both signs of $-\operatorname{Re}\operatorname{tr}(M^2)$ and evaluates the quadratic energy for electric and magnetic field magnitudes one and two. The two examples keep all other gauge components zero.

<!-- CLAIMS: C-003 -->
Python and Wolfram use the full matrices and exact entries. The Cargo Rust calculation uses Gaussian integers in the active signature-$(1,1)$ block, whose embedding leaves all computed traces and products on that block. Wolfram also tests the constant basis change from an off-diagonal Hermitian form with identity off-diagonal blocks to $H$ (DS-G15, DS-G16).

<!-- CLAIMS: C-004 -->
Run from the repository root on the project Mac. The Rust crate needs no external package. Run the commands in a subshell so a failed check returns a nonzero status.

<!-- CLAIMS: C-005 -->
~~~sh
(
set -e
python3 -B research/dark_spinor/code/python/noncompact_gauge.py
cd research/dark_spinor/code/rust/noncompact_gauge
cargo build --locked --offline
cargo run --locked --offline
cd ../../wolfram
gtimeout -k 5 50 /Applications/Wolfram.app/Contents/MacOS/WolframKernel \
  -noprompt -run 'If[Check[Get["noncompact_gauge.wl"], $Failed] ===
    $Failed, Exit[1], Exit[0]]'
)
~~~
