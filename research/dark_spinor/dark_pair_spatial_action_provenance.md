# Pair spatial action and phase-speed provenance

<!-- CLAIMS: C-001 -->
This calculation uses a balanced linearized shell with real gap $d>0$, half-width $\omega_c$, density of states $N_0$, and Fermi speed $v_F$. The transfer magnitude is $|\boldsymbol q|$, $\xi$ is the common shell energy, and $\xi_\pm=\xi\pm v_F|\boldsymbol q|\cos\vartheta/2$ are the shifted energies. The angle $\vartheta$ is between the shell momentum and the transfer. The density of states and cutoff on $\xi$ are held fixed.

<!-- CLAIMS: C-002 -->
DS-B05 in 58a053e gives the illustrative shell gap. DS-B08, DS-B09, and DS-B10 in aef5716 check the homogeneous Nambu weights, static masses and temporal coefficients. DS-B17, DS-B18, and DS-B19 in 2d0dc36 check the spatial response and phase speed. Wolfram differentiates exact two-by-two Nambu traces and verifies their spatial integrals with the primitive in $v=\xi/\sqrt{\xi^2+d^2}$. Python checks the spatial response by differences at small transfer. Rust compares the two resulting spatial coefficients with quadrature in $v$.

<!-- CLAIMS: C-003 -->
The figure and 181 sampled rows are on main at c86024f. They plot $c_\theta/v_F$ as a function of $d/\omega_c$ with the weak-shell reference $1/\sqrt3$ and the benchmark marked. Here $c_\theta$ is the leading phase speed in the selected model (DS-B19).

<!-- CLAIMS: C-004 -->
Run from the repository root. The Rust program uses only the standard library.

<!-- CLAIMS: C-005 -->
~~~sh
(
set -e
python3 -B research/dark_spinor/code/python/pair_spatial.py
cd research/dark_spinor/code/rust/pair_spatial
cargo build --locked --offline
cargo run --locked --offline
cd ../../wolfram
gtimeout -k 5 60 /Applications/Wolfram.app/Contents/MacOS/WolframKernel \
  -noprompt -run 'If[Check[Get["pair_spatial.wl"], $Failed] ===
    $Failed, Exit[1], Exit[0]]'
)
~~~

<!-- CLAIMS: C-006 -->
Regenerate the figure in a temporary directory from the repository root.

<!-- CLAIMS: C-007 -->
~~~sh
project=research/dark_spinor
plot_dir=$(mktemp -d)
plot_csv="$plot_dir/pair_phase_speed.csv"
plot_src="$project/code/figures/pair_phase_speed.tex"
python3 -B "$project/code/python/pair_spatial_figure.py" > "$plot_csv"
pdflatex -halt-on-error -output-directory="$plot_dir" \
  -jobname=pair_phase_speed "\def\phasespeeddata{$plot_csv}\input{$plot_src}"
~~~
