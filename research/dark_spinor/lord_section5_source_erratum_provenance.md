# Lord Section 5 sourced curvature provenance

<!-- CLAIMS: C-001 -->
Source examined was the supplied local scan of E. A. Lord, *General relativity from gauge invariance*, Proc. Camb. Philos. Soc. 69, 423–442 (1971), DOI 10.1017/S0305004100046862. Equation (5-21) is on printed p. 440. Its last product has the repeated $\nu$ and missing $\mu$ in the printed metric factor. Equations (5-22)–(5-29) are on p. 441. The connection-slot convention is Lord’s p. 437.

<!-- CLAIMS: C-002 -->
L-D30 at 7b446f1 checks the underlying covector curvature convention. L-D52 at d93de51 checks the corrected symmetric source insertion and its Ricci trace. The ordinary metric contraction uses field-first lower slots in Lord’s order. L-D53 at d93de51 checks the Ricci and Einstein sign conversion and reconstruction of the trace-free Weyl tensor. Python adds a nonzero independently constructed Weyl tensor to the source insertion and recovers it; Wolfram retains arbitrary symbolic symmetric source entries and verifies that the pure source term has zero Weyl part.

<!-- CLAIMS: C-003 -->
L-D54 and L-D55 at d93de51 use exact first curvature jets from a symmetric third metric jet in normal coordinates and use a trace-reversed symmetric source jet. The checks give nonzero witnesses for the differential contractions. They concern the local differential and algebraic consequences of the source ansatz, with torsion set to zero.

<!-- CLAIMS: C-004 -->
Run from the project root on the project Mac.

<!-- CLAIMS: C-005 -->
~~~sh
(
set -e
python3 -B research/dark_spinor/code/python/lord_sourced_curvature.py
cd research/dark_spinor/code/wolfram
gtimeout -k 5 60 /Applications/Wolfram.app/Contents/MacOS/WolframKernel \
  -noprompt -run 'If[Check[Get["lord_sourced_curvature.wl"], $Failed] ===
    $Failed, Exit[1], Exit[0]]'
)
~~~
