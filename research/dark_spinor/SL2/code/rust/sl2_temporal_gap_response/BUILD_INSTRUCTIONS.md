# Replay DS-B97

Run these commands from the repository directory. The Rust build requires
stable Rust and Cargo. Keep the neighboring `sl2_normal_response` crate
in place for the constant-gap cross-check. Cargo uses only local sources.

```sh
s=research/dark_spinor/SL2
cargo run --manifest-path "$s/code/rust/sl2_temporal_gap_response/Cargo.toml" --release --locked --offline
/Applications/Wolfram.app/Contents/MacOS/WolframKernel -noprompt -script "$s/code/wolfram/sl2_temporal_gap_response.wl"
```

Compare the Rust table and the independent Wolfram values with the two
`sl2_temporal_gap_response_*.txt` files under `SL2/results`. The initial
values at zero frequency use the analytic divided-response limit. Both
programs check the Pauli-matrix Ward contraction, the earlier constant-gap
response and the vanishing of the static transverse response. The Rust table
compares a constant gap with a specified rational gap that depends on frequency.

To reproduce the figure with TeX Live and PGFPlots, run from the repository root:

```sh
s=research/dark_spinor/SL2
build=$(mktemp -d)
cp "$s/sl2_temporal_gap_response_figure.tex" "$s/results/sl2_temporal_gap_response_rust.txt" "$build/"
(cd "$build" && pdflatex -halt-on-error -interaction=nonstopmode sl2_temporal_gap_response_figure.tex)
open "$build/sl2_temporal_gap_response_figure.pdf"
```

## Replay DS-B98 self-consistent frequency projection

From the repository root, run:

```sh
s=research/dark_spinor/SL2
cargo run --manifest-path "$s/code/rust/sl2_temporal_gap_response/Cargo.toml" --release --locked --offline --bin sl2_frequency_feedback
/Applications/Wolfram.app/Contents/MacOS/WolframKernel -noprompt -script "$s/code/wolfram/sl2_frequency_feedback.wl"
```

The Rust output first shows four mesh sizes, the two gap coefficients, the
covariances and the residual. The second table gives the gap as a function
of outgoing frequency. Wolfram uses independent adaptive integration and
its two-variable root solver. Compare the output with the two
`sl2_frequency_feedback_*.txt` files in `SL2/results`.

To build the figure, run from the repository root:

```sh
s=research/dark_spinor/SL2
build=$(mktemp -d)
cp "$s/sl2_frequency_feedback_figure.tex" "$s/results/sl2_frequency_feedback_figure.csv" "$build/"
(cd "$build" && pdflatex -halt-on-error -interaction=nonstopmode sl2_frequency_feedback_figure.tex)
open "$build/sl2_frequency_feedback_figure.pdf"
```

The figure CSV is the outgoing-frequency table from the Rust output.

## Replay DS-B99 exact polar-angle response

From the repository root run:

```sh
s=research/dark_spinor/SL2
export CARGO_TARGET_DIR=$(mktemp -d)
cargo run --manifest-path "$s/code/rust/sl2_temporal_gap_response/Cargo.toml" --release --locked --offline --bin sl2_transfer_response
/Applications/Wolfram.app/Contents/MacOS/WolframKernel -noprompt -script "$s/code/wolfram/sl2_transfer_response.wl"
```

The result files are sl2_transfer_response_rust.txt and
sl2_transfer_response_wolfram.txt in SL2/results. Both codes test the
angular reduction. The Rust table in the figure begins on output line 2.
Build the figure in a temporary directory with TeX Live and PGFPlots:

```sh
s=research/dark_spinor/SL2
build=$(mktemp -d)
cp "$s/sl2_transfer_response_figure.tex" "$s/results/sl2_transfer_response_figure.csv" "$build/"
(cd "$build" && pdflatex -halt-on-error -interaction=nonstopmode sl2_transfer_response_figure.tex)
open "$build/sl2_transfer_response_figure.pdf"
```

## Replay DS-B99a continuous transfers with two gap conditions

Run from the project root:

```sh
s=research/dark_spinor/SL2
export CARGO_TARGET_DIR=$(mktemp -d)
cargo run --manifest-path "$s/code/rust/sl2_temporal_gap_response/Cargo.toml" --release --locked --offline --bin sl2_all_transfer_gap
/Applications/Wolfram.app/Contents/MacOS/WolframKernel -noprompt -script "$s/code/wolfram/sl2_all_transfer_gap.wl"
```

Rust finds the two-condition profile on three grids and checks its
finite-frequency residual. Wolfram computes the large-frequency condition
independently at the finest Rust profile. Compare the terminal output to
sl2_all_transfer_gap_rust.txt and sl2_all_transfer_gap_wolfram.txt in
SL2/results. The CSV used in the figure is the finite-frequency table.

To rebuild the figure with TeX Live and PGFPlots:

```sh
s=research/dark_spinor/SL2
build=$(mktemp -d)
cp "$s/sl2_all_transfer_gap_figure.tex" "$s/results/sl2_all_transfer_gap_figure.csv" "$build/"
(cd "$build" && pdflatex -halt-on-error -interaction=nonstopmode sl2_all_transfer_gap_figure.tex)
open "$build/sl2_all_transfer_gap_figure.pdf"
```

## Replay DS-B99b the frequency-resolved gap approximation

From the project root run:

```sh
s=research/dark_spinor/SL2
export CARGO_TARGET_DIR=$(mktemp -d)
cargo run --manifest-path "$s/code/rust/sl2_temporal_gap_response/Cargo.toml" --release --locked --offline --bin sl2_gap_collocation
/Applications/Wolfram.app/Contents/MacOS/WolframKernel -noprompt -script "$s/code/wolfram/sl2_gap_collocation.wl"
```

The Rust program iterates the gap on two transfer grids, inserts more outgoing
frequency points, and prints a table of matched and held-out frequency values.
The Wolfram script reads the committed Rust profile in SL2/results and
checks its asymptotic condition independently. Compare the console output
with sl2_gap_collocation_rust.txt and sl2_gap_collocation_wolfram.txt.

Build the figure with TeX Live and PGFPlots:

```sh
s=research/dark_spinor/SL2
build=$(mktemp -d)
cp "$s/sl2_gap_collocation_figure.tex" "$s/results/sl2_gap_collocation_nodes.csv" "$s/results/sl2_gap_collocation_test.csv" "$build/"
(cd "$build" && pdflatex -halt-on-error -interaction=nonstopmode sl2_gap_collocation_figure.tex)
open "$build/sl2_gap_collocation_figure.pdf"
```

The node CSV excludes zero because the horizontal axis is logarithmic.
The test CSV contains the held-out frequencies.

## Replay DS-B99c straight-segment gauge vertices

From the repository root run:

```sh
s=research/dark_spinor/SL2
export CARGO_TARGET_DIR=$(mktemp -d)
cargo run --manifest-path "$s/code/rust/sl2_temporal_gap_response/Cargo.toml" --release --locked --offline --bin sl2_spacetime_vertices
/Applications/Wolfram.app/Contents/MacOS/WolframKernel -noprompt -script "$s/code/wolfram/sl2_spacetime_vertices.wl"
```

Compare with sl2_spacetime_vertices_rust.txt and
sl2_spacetime_vertices_wolfram.txt in SL2/results. Rust verifies both Ward
contractions by quadrature and tabulates the anomalous transverse coefficients.
Wolfram derives the contractions for a polynomial test and independently
integrates the Gaussian benchmark.

For the plot, use TeX Live and PGFPlots:

```sh
s=research/dark_spinor/SL2
build=$(mktemp -d)
cp "$s/sl2_spacetime_vertices_figure.tex" "$s/results/sl2_spacetime_vertices_figure.csv" "$build/"
(cd "$build" && pdflatex -halt-on-error -interaction=nonstopmode sl2_spacetime_vertices_figure.tex)
open "$build/sl2_spacetime_vertices_figure.pdf"
```

The CSV starts on line three of the Rust output.

## Replay DS-B99d the energy–frequency gap projection

From the project root run:

```sh
s=research/dark_spinor/SL2
export CARGO_TARGET_DIR=$(mktemp -d)
cargo run --manifest-path "$s/code/rust/sl2_temporal_gap_response/Cargo.toml" --release --locked --offline --bin sl2_energy_frequency_gap
/Applications/Wolfram.app/Contents/MacOS/WolframKernel -noprompt -script "$s/code/wolfram/sl2_energy_frequency_gap.wl"
```

The Rust program prints the central amplitude on three quadrature grids,
a node residual, held-out residuals, and the complete final profile.
Wolfram reads the committed Rust result and computes the asymptotic condition
at two outgoing energies. Compare with sl2_energy_frequency_gap_rust.txt
and sl2_energy_frequency_gap_wolfram.txt in SL2/results.

Rebuild the figure with TeX Live and PGFPlots:

```sh
s=research/dark_spinor/SL2
build=$(mktemp -d)
cp "$s/sl2_energy_frequency_gap_figure.tex" "$s/results/sl2_energy_frequency_gap_figure.csv" "$build/"
(cd "$build" && pdflatex -halt-on-error -interaction=nonstopmode sl2_energy_frequency_gap_figure.tex)
open "$build/sl2_energy_frequency_gap_figure.pdf"
```

The CSV takes the profiles at zero frequency, frequency 0.035 and infinite
frequency from the final Rust table. The first column is the transformed
energy coordinate asinh(energy / central gap). This command regenerates it:

```sh
awk -F, '
  /^gap0 / {split($0, fields," "); a=fields[2]+0}
  /^profile_energy,/ {active=1; print "coordinate,zero,mid,limit"; next}
  active && $2=="inf" {
    x=$1/a; z=(x<0?-x:x); u=(x<0?-1:1)*log(z+sqrt(1+z*z))
    printf "%.10f,%s,%s,%s\n",u,zero,mid,$3
  }
  active && $2!="inf" && $2+0==0 {zero=$3}
  active && $2!="inf" && $2+0==0.035 {mid=$3}
' research/dark_spinor/SL2/results/sl2_energy_frequency_gap_rust.txt
```

## Replay DS-B99e the completed spatial-gap polarization

From the repository root run:

```sh
s=research/dark_spinor/SL2
export CARGO_TARGET_DIR=$(mktemp -d)
cargo run --manifest-path "$s/code/rust/sl2_temporal_gap_response/Cargo.toml" --release --locked --offline --bin sl2_completed_loop
/Applications/Wolfram.app/Contents/MacOS/WolframKernel -noprompt -script "$s/code/wolfram/sl2_completed_loop.wl"
```

The Rust results include a trace check at one loop momentum, the integrated
density and transverse differences, and two Ward residuals. The Wolfram
script independently evaluates the matrix trace at that loop momentum.
Compare with sl2_completed_loop_rust.txt and sl2_completed_loop_wolfram.txt
in SL2/results. The figure uses the finest rows at transferred frequency 0.08.

For the figure, use TeX Live and PGFPlots:

```sh
s=research/dark_spinor/SL2
build=$(mktemp -d)
cp "$s/sl2_completed_loop_figure.tex" "$s/results/sl2_completed_loop_figure.csv" "$build/"
(cd "$build" && pdflatex -halt-on-error -interaction=nonstopmode sl2_completed_loop_figure.tex)
open "$build/sl2_completed_loop_figure.pdf"
```

## Replay DS-B99f the absolute parabolic-band reference

From the repository root run:

```sh
s=research/dark_spinor/SL2
export CARGO_TARGET_DIR=$(mktemp -d)
cargo run --manifest-path "$s/code/rust/sl2_temporal_gap_response/Cargo.toml" --release --locked --offline --bin sl2_parabolic_response
/Applications/Wolfram.app/Contents/MacOS/WolframKernel -noprompt -script "$s/code/wolfram/sl2_parabolic_response.wl"
```

Compare with sl2_parabolic_response_rust.txt and
sl2_parabolic_response_wolfram.txt in SL2/results. The charge of the
particle–hole block is normalized to one. The figure CSV selects the
finest Rust mesh at transferred frequency 0.08. To rebuild the figure:

```sh
s=research/dark_spinor/SL2
build=$(mktemp -d)
cp "$s/sl2_parabolic_response_figure.tex" "$s/results/sl2_parabolic_response_figure.csv" "$build/"
(cd "$build" && pdflatex -halt-on-error -interaction=nonstopmode sl2_parabolic_response_figure.tex)
open "$build/sl2_parabolic_response_figure.pdf"
```

## Replay DS-B99g joint screened projection

The command-line integers give the Gaussian quadrature order for each
external transfer half-line and for each panel of the polarization
difference. The constant-gap reference uses twice the latter order.
Run these commands with stable Rust and Cargo installed.

~~~sh
cd /Users/nsh/Developer/github/darkCompositeGpt/research/dark_spinor/SL2
export CARGO_TARGET_DIR="$(mktemp -d /tmp/sl2-projection-target.XXXXXX)"
build="$(mktemp -d /tmp/sl2-projection-output.XXXXXX)"
manifest=code/rust/sl2_temporal_gap_response/Cargo.toml
cargo build --offline --locked --release --manifest-path "$manifest" --bin sl2_screened_projection
bin="$CARGO_TARGET_DIR/release/sl2_screened_projection"
"$bin" 8 12 > "$build/sl2_screened_projection_8.rust.csv"
"$bin" 10 16 > "$build/sl2_screened_projection_10.rust.csv"
"$bin" 12 20 > "$build/sl2_screened_projection_12.rust.csv"
"$bin" 16 16 > "$build/sl2_screened_projection_16.rust.csv"
"$bin" 20 16 > "$build/sl2_screened_projection_20.rust.csv"
"$bin" 24 24 > "$build/sl2_screened_projection_24.rust.csv"
SL2_PROJECTION_SOURCE="$build/sl2_screened_projection_20.rust.csv" /Applications/Wolfram.app/Contents/MacOS/WolframKernel -noprompt -script code/wolfram/sl2_screened_projection.wl > "$build/sl2_screened_projection_wolfram.txt"
~~~

Each CSV starts with fixed-point iterations and ends with six pointwise
response and vertex probes. Compare the converged amplitudes and
responses with the files under results/. The fixed-point residual and
the change in amplitude under refinement measure different errors.
The Wolfram script uses the archived response as input to an independent
covariance inversion and integrates the shell independently. The
provenance records the scope of the cross-check.

To recreate the figure and PDFs from the same SL2 directory, leave the
build variable set to the preceding output directory. TeX Live must
include PGFPlots and the Markdown package.

~~~sh
cp sl2_screened_projection*.tex "$build/"
printf 'order,amplitude\n' > "$build/sl2_screened_projection_figure.csv"
for order in 8 10 12 16 20 24; do
    awk -F, 'NR>1 && NF==8 {order=$1; amp=$4} END {print order "," amp}' \
        "$build/sl2_screened_projection_$order.rust.csv" >> "$build/sl2_screened_projection_figure.csv"
done
cd "$build"
pdflatex -halt-on-error sl2_screened_projection_figure.tex
pdflatex -halt-on-error -shell-escape sl2_screened_projection.tex
pdflatex -halt-on-error -shell-escape sl2_screened_projection_provenance.tex
~~~
