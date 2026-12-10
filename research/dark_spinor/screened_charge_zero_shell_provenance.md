# Screened charge-zero shell provenance

<!-- CLAIMS: C-001 -->
DS-G12 in 6662d00 checked the charge-zero matrix for massive and residual exchange in the normalized states $|P\rangle=(|11\rangle+|22\rangle)/\sqrt2$ and $|N\rangle=|33\rangle$. Here $|ij\rangle$ denotes two internal adjoint directions, one for each species. DS-B04 and DS-B05 in 58a053e checked the projected massive coupling and the constant-gap shell. The assumption used here inserts a prescribed screening mass $m_s$ into the residual Abelian propagator. The zeugon mass is $m_Z$ and the shell is at Fermi momentum $k_F$.

<!-- CLAIMS: C-002 -->
The screened matrix and selected-channel gap are verified by DS-B13 and DS-B14 on main at 0056f60. Wolfram verifies the derivative of the partial-wave primitive and the exact eigenvector for arbitrary positive matrix entries. Python and Rust reproduce the mass benchmark; the comparison to the earlier singlet calculation uses its exact expression evaluated to sufficient precision. During development the first Rust run exposed a mismatched final decimal in that comparison value. The retained results correspond to the corrected execution. All three languages give equal displayed benchmark values (DS-B13, DS-B14).

<!-- CLAIMS: C-003 -->
The figure and 101 sampled rows are on main at a5e9f01. The plotting program imports the verified Python model to sample screening mass $m_s/m_Z$ between $1/8$ and $2$. It plots the selected-channel gap divided by half-width $\omega_c$ and the squared $|P\rangle$ component of its normalized eigenvector. The three-language benchmark lies at $m_s/m_Z=1/2$ (DS-B14).

<!-- CLAIMS: C-004 -->
Run the following from the repository root. The Cargo calculations use only the standard library.

<!-- CLAIMS: C-005 -->
~~~sh
(
set -e
python3 -B research/dark_spinor/code/python/screened_shell.py
cd research/dark_spinor/code/rust/screened_shell
cargo build --locked --offline
cargo run --locked --offline
cd ../../wolfram
gtimeout -k 5 60 /Applications/Wolfram.app/Contents/MacOS/WolframKernel \
  -noprompt -run 'If[Check[Get["screened_shell.wl"], $Failed] ===
    $Failed, Exit[1], Exit[0]]'
)
~~~

<!-- CLAIMS: C-006 -->
Regenerate the data and build the plot from the repository root. The commands write to a temporary directory.

<!-- CLAIMS: C-007 -->
~~~sh
project=research/dark_spinor
plot_dir=$(mktemp -d)
plot_csv="$plot_dir/screened_shell_curve.csv"
plot_src="$project/code/figures/screened_shell_curve.tex"
python3 -B "$project/code/python/screened_shell_figure.py" > "$plot_csv"
pdflatex -halt-on-error -output-directory="$plot_dir" \
  -jobname=screened_shell_curve "\def\screeneddata{$plot_csv}\input{$plot_src}"
~~~
