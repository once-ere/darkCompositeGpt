# Provenance of the spatial exchange subtraction

<!-- CLAIMS: C-001 -->
DS-B67 fixes a physical box of side $B=4$, fermion mass $m_f=3$, and the two Yukawa parameters $(g_j^2,M_j)$ equal to $(4.2,1)$ and $(0.15,0.5)$. The dimensionless lattice Laplacian is $\widehat q_\ell^2=4\sum_i\sin^2(\ell q_i/2)$ with $\ell=B/L$, where $L$ is the number of sites per edge. Installed Wolfram independently takes the low-momentum continuum limits, integrates the spherical exchange vacuum term, checks the commuting vacuum Nambu density, and evaluates the cubic sum through $L=64$. Its subtraction datum is the empty-state shift at $L=4$ and the input bare band chemical potential at that reference spacing, $1.12$ (DS-B67).

<!-- CLAIMS: C-002 -->
DS-B68 evaluates the finite-size-exchange fixed points with the usual nonperiodic fermion frequency $\omega_n=(2n+1)\pi T$ and static-plus-dynamic reference sum at temperature $T=0.045$. In the matched choice we subtract $-\tau_3/2$ from the equal-time exchange density and hold $\mu_R=0.735654884161$, where $\tau_3$ is the third Pauli matrix. The raw comparison instead retains the vacuum term and holds the bare band chemical potential at $1.12$. Both use the same spacing-dependent kinetic and potential normalization. The initial anomalous seed is $0.23$. At finer matched spacings the fixed-point iteration uses bounded depth-one Anderson mixing. The plain mixing attempt at $L=6$ exhausted the iteration count. Subsequent accelerated runs satisfied the same residual condition. The table contains only converged solves, with fermion half-windows 8 and 12 for each displayed spacing (DS-B68).

<!-- CLAIMS: C-003 -->
Run from the repository root. The following commands print the matched calculation, its raw comparison, and the independent exact matching check. Use $L=4$ or $L=8$ in place of 6 for the other two sizes. The figure uses the rows at half-window 12 (DS-B67, DS-B68).

<!-- CLAIMS: C-004 -->
    rs=research/dark_spinor
    pkg="$rs/code/rust/matsubara_exchange/Cargo.toml"
    cargo run --release --locked --offline --manifest-path "$pkg" -- --matched-grid 6 8 12
    cargo run --release --locked --offline --manifest-path "$pkg" -- --raw-grid 6 8 12
    kernel=/Applications/Wolfram.app/Contents/MacOS/WolframKernel
    "$kernel" -noprompt -script "$PWD/$rs/code/wolfram/matsubara_spatial_matching.wl"

<!-- CLAIMS: C-005 -->
To generate the figure input from the retained results at fermion half-window 12, use the following filter from the repository root (DS-B68).

<!-- CLAIMS: C-006 -->
    awk -F, 'BEGIN {print "side,raw_mu,matched_mu,raw_pi,matched_pi"}
      $4==12 && $1=="raw" {mu[$2]=$6; pi[$2]=$9}
      $4==12 && $1=="matched" {mu_m[$2]=$6; pi_m[$2]=$9}
      END {for (L=4; L<=8; L+=2) print L","mu[L]","mu_m[L]","pi[L]","pi_m[L]}
    ' research/dark_spinor/results/matsubara_spatial_matching_results.csv
