# Provenance of the nonperiodic exchange calculation

<!-- CLAIMS: C-001 -->
DS-B63 uses the original finite-band massive scalar and massive Abelian interactions $4.2/(1+\widehat q^2)$ and $0.15/(0.25+\widehat q^2)$ with $\widehat q^2=4\sum_j\sin^2(q_j/2)$ and $q$ the dimensionless spatial transfer. The new variables are the instantaneous matrix $S_k$ and frequency-dependent remainder $Y(k,n)$ of the one-exchange self-energy. The reference is the two-level Hamiltonian $H_k=\xi_k\tau_3+S_k$ at band energy $\xi_k$, where $\tau_3=\operatorname{diag}(1,-1)$. At finite probe it includes the real off-diagonal source $h\tau_1$, with $\tau_1$ the first Pauli matrix. The exact rational two-level resolvent supplies the omitted part of the equal-time sum and the product bubble. Off-window values of $Y$ are set to zero. The boson sum for the dynamic remainder is truncated at the same half-window $N$. Iteration starts with anomalous matrix element $0.23$ and uses fixed linear mixing. Five half-windows and two probe increments test different errors. Runtime and roundoff depend on the host (DS-B63).

<!-- CLAIMS: C-002 -->
DS-B64 uses variations $i(\tau_3 A_n-A_{n+1}\tau_3)$ at one external bosonic quantum and zero spatial transfer. Rust tests the subtracted ring and induced exchange after convergence. Wolfram tests the local telescoping identity and the Dyson insertion using independent arbitrary matrices. The equal-time reference contribution is evaluated with the same prescribed transformation. The numerical matrix norm is the maximum complex-entry magnitude (DS-B64).

<!-- CLAIMS: C-003 -->
Run from the repository root. The first command prints the cutoff sequence to standard output, the second prints the result with a halved external amplitude probe at half-window 24, and the third prints the exact symbolic response check (DS-B63, DS-B64).

<!-- CLAIMS: C-004 -->
    rs=research/dark_spinor
    pkg="$rs/code/rust/matsubara_exchange/Cargo.toml"
    cargo run --release --offline --locked --manifest-path "$pkg"
    AMPLITUDE_STEP=0.00005 cargo run --release --offline --locked \
      --manifest-path "$pkg" -- 24
    kernel=/Applications/Wolfram.app/Contents/MacOS/WolframKernel
    "$kernel" -noprompt -script "$PWD/$rs/code/wolfram/matsubara_exchange_ward.wl"
