# Reduced Nambu 2PI functional provenance

<!-- CLAIMS: C-001 -->
The method is the propagator variational construction introduced by J. M. Cornwall, R. Jackiw, and E. Tomboulis, *Phys. Rev. D* **10**, 2428–2445 (1974). The paper’s public abstract describes the two-point-function variation. The present calculation defines its own Euclidean fermionic sign, Nambu block count, normal-state subtraction, and anomalous truncation. [Cornwall, Jackiw, and Tomboulis](https://journals.aps.org/prd/abstract/10.1103/PhysRevD.10.2428).

<!-- CLAIMS: C-002 -->
The retained shell has half-width $\omega_c$, paired-branch density of states $N_0$, and attraction $G_s$. Let $G(\nu,\xi)$ be the two-component Nambu propagator at Euclidean frequency $\nu$ and energy $\xi$ relative to the Fermi surface. The chosen interaction functional is $-G_s\mathcal F_+\mathcal F_-$, with $\mathcal F_+$ and $\mathcal F_-$ the shell integrals of the two off-diagonal entries of $G$.

<!-- CLAIMS: C-003 -->
DS-B20 at 6baa8ef checks the independent variation of the 2PI functional with respect to Nambu entries. Wolfram uses two symbolic propagator matrices with independent weights. Python uses a complex directional finite difference with nonzero diagonal and off-diagonal variations. The first Wolfram version split the functional at a line where its expression could already terminate, so the anomalous term was absent from the assignment. The retained version includes that term and passes the variation check.

<!-- CLAIMS: C-004 -->
DS-B21 at 6baa8ef checks the gapped inverse propagator and its stationary potential. Wolfram integrates the anomalous entry over frequency analytically. Python and Rust evaluate the stationary formula numerically, reproducing the dimensionless gap and potential. DS-B06 at 1ce6c62 gives the earlier equal-time static construction and the fixed-shell Hubbard–Stratonovich comparison.

<!-- CLAIMS: C-005 -->
Run from the repository root on the project Mac. The Rust crate uses the standard library.

<!-- CLAIMS: C-006 -->
~~~sh
(
set -e
python3 -B research/dark_spinor/code/python/pair_2pi.py
cd research/dark_spinor/code/rust/pair_2pi
cargo build --locked --offline
cargo run --locked --offline
cd ../../wolfram
gtimeout -k 5 60 /Applications/Wolfram.app/Contents/MacOS/WolframKernel \
  -noprompt -run 'If[Check[Get["pair_2pi.wl"], $Failed] ===
    $Failed, Exit[1], Exit[0]]'
)
~~~
