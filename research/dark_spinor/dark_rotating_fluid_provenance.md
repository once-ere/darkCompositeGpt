# Rotating canonical dark-fluid provenance

<!-- CLAIMS: C-001 -->
L-D24, L-D26 and L-D28 on main at c084b85 and ec304e6 verify the spatially flat metric, canonical homogeneous conservation, and scalar Hilbert tensor. This note makes an additional effective-action choice. The field $\Delta_{\rm can}=R e^{i\theta}$ has assumed canonical kinetic normalization, potential $m^2R^2+\lambda_{\rm can}R^4$ with positive $m$ and $\lambda_{\rm can}$, and no additive vacuum energy. The radial acceleration, Hubble drag, and radial kinetic term are dropped in the adiabatic rotating approximation.

<!-- CLAIMS: C-002 -->
DS-B22 and DS-B23 are on main at 379e3ba. The former checks the energy and pressure, the enthalpy identity, and the derivative with respect to the physical phase charge density associated with the conserved comoving charge. The latter checks pressure and the adiabatic derivative and their limits. Wolfram checks the formulas symbolically, Python uses rational arithmetic and an independent density derivative, and Rust compares the pressure derivative against a finite difference.

<!-- CLAIMS: C-003 -->
The plot and 201 sampled rows are on main at 329f030. The normalized variable is $y=\lambda_{\rm can}R^2/m^2$. The two curves show the dimensionless pressure ratio $w=p/\rho$ and squared adiabatic sound speed $c_s^2=dp/d\rho$ (DS-B23).

<!-- CLAIMS: C-004 -->
Run from the repository root on the project Mac. The Cargo crate uses only the standard library.

<!-- CLAIMS: C-005 -->
~~~sh
(
set -e
python3 -B research/dark_spinor/code/python/rotating_fluid.py
cd research/dark_spinor/code/rust/rotating_fluid
cargo build --locked --offline
cargo run --locked --offline
cd ../../wolfram
gtimeout -k 5 55 /Applications/Wolfram.app/Contents/MacOS/WolframKernel \
  -noprompt -run 'If[Check[Get["rotating_fluid.wl"], $Failed] ===
    $Failed, Exit[1], Exit[0]]'
)
~~~

<!-- CLAIMS: C-006 -->
Regenerate the figure in a temporary directory from the repository root.

<!-- CLAIMS: C-007 -->
~~~sh
project=research/dark_spinor
plot_dir=$(mktemp -d)
plot_csv="$plot_dir/rotating_fluid_eos.csv"
plot_src="$project/code/figures/rotating_fluid_eos.tex"
python3 -B "$project/code/python/rotating_fluid.py" --csv > "$plot_csv"
pdflatex -halt-on-error -output-directory="$plot_dir" \
  -jobname=rotating_fluid_eos "\def\rotatingdata{$plot_csv}\input{$plot_src}"
~~~
