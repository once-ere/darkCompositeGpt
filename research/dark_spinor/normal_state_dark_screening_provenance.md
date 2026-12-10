# Normal-state dark screening provenance

<!-- CLAIMS: C-001 -->
The source for the static three-dimensional response shape is B. Mihaila, *Lindhard function of a d-dimensional Fermi gas*, arXiv:1111.5337v1 (2011), Sec. IV, Eq. (4.5), PDF p. 3. The implementation uses the response normalized by its zero-momentum value. [Mihaila’s calculation](https://arxiv.org/pdf/1111.5337v1).

<!-- CLAIMS: C-002 -->
DS-B15 in e3d9249 checks the density derivative for mass $m_d$ and Fermi momentum $k_F$, the longitudinal mass from four unit-charge components with spin degeneracy two, and the normalized Lindhard limits. DS-B16 checks the angular average, the attractive eigenvalue, and the projected gap. The transferred momentum is $Q$, $t=Q/(2k_F)$ ranges from zero to one, and $m_Z$ is the zeugon mass. The propagator has denominator $Q^2+m_D^2L(t)$ with $m_D$ defined by the summed normal-state charge susceptibility.

<!-- CLAIMS: C-003 -->
Python compares two converged composite quadratures and checks the density slope independently by finite difference. Rust uses midpoint quadrature and refines the grid. Wolfram checks the symbolic primitive and evaluates the angular integral at working precision 28. The last displayed digits of the angular averages vary across quadrature rules. The benchmark in the note is rounded to a common precision (DS-B15, DS-B16).

<!-- CLAIMS: C-004 -->
The plot samples 201 transfer momenta and compares the momentum-dependent denominator with its constant-screening counterpart. The executed calculation is on main at e3d9249 and the plot, data, and source are on main at ef2e762 (DS-B15, DS-B16).

<!-- CLAIMS: C-005 -->
Run from the repository root. Cargo needs no dependency download.

<!-- CLAIMS: C-006 -->
~~~sh
(
set -e
python3 -B research/dark_spinor/code/python/rpa_shell.py
cd research/dark_spinor/code/rust/rpa_shell
cargo build --locked --offline
cargo run --locked --offline
cd ../../wolfram
gtimeout -k 5 60 /Applications/Wolfram.app/Contents/MacOS/WolframKernel \
  -noprompt -run 'If[Check[Get["rpa_shell.wl"], $Failed] ===
    $Failed, Exit[1], Exit[0]]'
)
~~~

<!-- CLAIMS: C-007 -->
Regenerate the plotted data and PDF in a temporary directory from the repository root.

<!-- CLAIMS: C-008 -->
~~~sh
project=research/dark_spinor
plot_dir=$(mktemp -d)
plot_csv="$plot_dir/rpa_screening_curve.csv"
plot_src="$project/code/figures/rpa_screening_curve.tex"
python3 -B "$project/code/python/rpa_shell_figure.py" > "$plot_csv"
pdflatex -halt-on-error -output-directory="$plot_dir" \
  -jobname=rpa_screening_curve "\def\rpascreeningdata{$plot_csv}\input{$plot_src}"
~~~
