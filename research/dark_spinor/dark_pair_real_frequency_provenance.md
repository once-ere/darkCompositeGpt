# Homogeneous pair response provenance

<!-- CLAIMS: C-001 -->
This calculation assumes a paired zero-temperature shell of half-width $\omega_c$, with constant single-branch density of states $N_0$, positive uniform gap $d$, and single-quasiparticle energy $E_\xi=\sqrt{\xi^2+d^2}$ at energy $\xi$ from its Fermi surface. Its real-frequency variable is $u=\Omega/(2d)$ with $\Omega$ the homogeneous real frequency. Define $s=\omega_c/\sqrt{\omega_c^2+d^2}$. Only $0\le u<1$ enters the sampled plot.

<!-- CLAIMS: C-002 -->
DS-B04 and DS-B05 in 58a053e verify the projected interaction and stationary gap inputs. DS-B08 and DS-B09 in aef5716 verify the transition weights and static kernel. DS-B11 and DS-B12 in 60244f3 check the retarded expressions, subthreshold signs and threshold limits. Rust compares the closed expressions with midpoint quadrature over the dimensionless interval $-s\le v\le s$, where $v=\xi/E_\xi$. Wolfram differentiates the primitive and takes exact one-sided limits. Python independently checks the closed form and generates the 400 plotted rows. The figure, data, and LaTeX plotting source are in main commit 9ea1e34.

<!-- CLAIMS: C-003 -->
Run these commands from the repository root. The Cargo crate builds offline using only the standard library.

<!-- CLAIMS: C-004 -->
~~~sh
(
set -e
python3 -B research/dark_spinor/code/python/pair_spectrum.py
cd research/dark_spinor/code/rust/pair_spectrum
cargo build --locked --offline
cargo run --locked --offline
cd ../../wolfram
gtimeout -k 5 60 /Applications/Wolfram.app/Contents/MacOS/WolframKernel \
  -noprompt -run 'If[Check[Get["pair_spectrum.wl"], $Failed] ===
    $Failed, Exit[1], Exit[0]]'
)
~~~

<!-- CLAIMS: C-005 -->
The plot source reads the CSV data at its published path when compiled from the repository root. The plotting commands below write a fresh CSV and PDF in a temporary directory. The samples come from the closed expressions.

<!-- CLAIMS: C-006 -->
~~~sh
project=research/dark_spinor
plot_dir=$(mktemp -d)
plot_csv="$plot_dir/pair_retarded_kernel.csv"
plot_src="$project/code/figures/pair_retarded_kernel.tex"
python3 -B "$project/code/python/pair_spectrum.py" --csv \
  > "$plot_csv"
pdflatex -halt-on-error -output-directory="$plot_dir" \
  -jobname=pair_retarded_kernel \
  "\def\pairkerneldata{$plot_csv}\input{$plot_src}"
~~~
