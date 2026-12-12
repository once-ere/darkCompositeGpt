# Provenance and replay for the SL2 teaching guide

<!-- CLAIMS: C-001 -->
The 11 December 2026 revision pairs informal descriptions with mathematical definitions and orders the material by the objects and maps it constructs. DS-G98k checks the two-dimensional sphere tangent planes, their ambient projection, and the three-dimensional tangent fiber and chart transition on the unit three-sphere. The circle, coframe, rotating-frame, holonomy, Gaussian and finite-weight examples remain in the guide (DS-G97b, DS-G97s, DS-G97t, DS-G97u, DS-G97w, DS-G97x, DS-G97y, DS-G98a, DS-G98k).

## Independent review

<!-- CLAIMS: C-002 -->
The first independent pass checked mathematical definitions, reader prerequisites, and the worked examples against the teach-back goal. Its findings prompted explicit frame-change conventions, the precise matrix configuration spaces, the hypotheses of the refinement example, and a clearer separation of changing fibers from changing charts. The reviewer then reread the revised text and inspected its rendered pages. That pass confirmed the definitions, examples, figures and worked answers, and identified one remaining terminology correction: the real contraction sum is the action $S$, and $e^{iS}$ is its phase. The final text uses that convention (DS-G97s, DS-G97y, DS-G98k).

## Replay the new calculations

<!-- CLAIMS: C-003 -->
From the project root, run the following commands using stable Rust, Cargo and the installed Wolfram application. The Rust code verifies the tangent representatives and reconstructs the ambient vector from both charts. Wolfram differentiates the chart transition and independently checks the projection on the sphere (DS-G98k).

<!-- CLAIMS: C-004 -->
    cd /Users/nsh/Developer/github/darkCompositeGpt
    s=research/dark_spinor/SL2
    m="$s/code/rust/sl2_coframe_marginal/Cargo.toml"
    export CARGO_TARGET_DIR="$(mktemp -d)"
    cargo run --locked --offline --release --manifest-path "$m" \
        --bin sl2_fiber_dimensions
    kernel=/Applications/Wolfram.app/Contents/MacOS/WolframKernel
    "$kernel" -noprompt -script "$s/code/wolfram/sl2_fiber_dimensions.wl"

<!-- CLAIMS: C-005 -->
The output should give $(0,-1,0)$ for the projected sphere vector and the two triples $(2,-1,3)$ and $(-1,3,-2)$ for the same three-sphere tangent vector. To rebuild the PDF, work from the SL2 directory with TeX Live, including TikZ, PGFPlots, Markdown and Needspace. The existing diagrams are distributed as standalone PDFs (DS-G98k).

<!-- CLAIMS: C-006 -->
    cp results/sl2_measure_tutorial_gaussian.csv .
    pdflatex -halt-on-error sl2_measure_tutorial_gaussian.tex
    pdflatex -halt-on-error sl2_measure_tutorial_tangent_fibers.tex
    pdflatex -halt-on-error sl2_measure_tutorial_fiber_surface.tex
    pdflatex -halt-on-error sl2_measure_tutorial_fiber_hypersphere.tex
    gate=../code/python/claims_gate.py
    python3 -B "$gate" --tex sl2_measure_tutorial.tex \
      --ledger sl2_measure_tutorial_claims.csv
    pdflatex -halt-on-error -shell-escape sl2_measure_tutorial.tex
    pdflatex -halt-on-error -shell-escape sl2_measure_tutorial.tex
    python3 -B "$gate" --tex sl2_measure_tutorial_provenance.tex \
      --ledger sl2_measure_tutorial_provenance_claims.csv
    pdflatex -halt-on-error -shell-escape sl2_measure_tutorial_provenance.tex
