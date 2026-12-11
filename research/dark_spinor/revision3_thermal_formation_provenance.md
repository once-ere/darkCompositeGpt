# Provenance of finite-temperature neutral condensate formation

<!-- CLAIMS: C-001 -->
The vacuum determinant retains the same proper-time regularization and three Dirac components as the zero-temperature reference. At finite temperature the additional free-energy term sums the fermionic logarithm per spin, particle and compact state, with two spin states, particles and antiparticles, and three compact directions. Differentiating it gives the thermal force in the stationary-source equation. Rust integrates dimensionless momentum with Simpson quadrature and solves the stationary source by bisection. The independent installed Wolfram calculation expands the Fermi distribution, giving $\int dp\,p^2 n_F(E)/E=M\theta\sum_{j\ge1}(-1)^{j+1}K_1(jM/\theta)/j$, with $M=\sqrt{m^2+\sigma^2}$ and $K_1$ the modified Bessel function. In this integral $n_F(E)=1/(1+e^{E/\theta})$. Wolfram independently evaluates the proper-time integral through $J_2(a)=e^{-a}-a E_1(a)$, where $E_1$ is the exponential integral. These comparisons at dbb1a7c check the stationary onset and thermal derivatives (DS-G81, DS-G92).

<!-- CLAIMS: C-002 -->
Rust CVODE and Wolfram IDA evolve the logarithm of the homogeneous seed. The radiation background and overdamped equation are specified inputs. At expansion $N=\log(a_{\rm FLRW}/a_c)=1$, friction ratio $r=\Lambda^2/(\Upsilon H_c)=300$, and initial $\sigma=10^{-6}$, the two runs report $0.0297577583$ and $0.0297577604$. The half-equilibrium time is interpolated between the Rust reports separated by $0.01$ in $N$ (DS-G93).

<!-- CLAIMS: C-003 -->
Run from the repository root. Append -- --curve to the Rust command to generate the equilibria and trajectories for the figure (DS-G92, DS-G93).

<!-- CLAIMS: C-004 -->
    rs=research/dark_spinor
    manifest="$rs/code/rust/neutral_formation/Cargo.toml"
    cargo fetch --locked --manifest-path "$manifest"
    cargo run --offline --locked --release --manifest-path "$manifest"
    wl=/Applications/Wolfram.app/Contents/MacOS/WolframKernel
    "$wl" -noprompt -script "$PWD/$rs/code/wolfram/neutral_formation.wl"
