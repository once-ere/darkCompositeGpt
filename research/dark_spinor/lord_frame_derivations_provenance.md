# Lord frame derivation provenance

<!-- CLAIMS: C-001 -->
The supplied scan of E. A. Lord, *General relativity from gauge invariance*, Proc. Camb. Philos. Soc. 69, 423–442 (1971), DOI 10.1017/S0305004100046862, prints (4-6) and (4-7) on p. 433 and (4-7a) on p. 434. In the last identity the parentheses denote the cyclic operation that gives the three Jacobi terms.

<!-- CLAIMS: C-002 -->
L-D16 in 879e382 checked the nonzero original frame commutator and the cancellation in a commuting coordinate basis. L-D39 and L-D40 in 639bbe5 check the matrix derivative and the frame Jacobi terms without assuming the frame derivatives commute. The Python witness uses a finite difference exact on quadratic polynomials for the product rule and rational coefficient derivatives for the cyclic sum. The Wolfram witness differentiates the variable frame and noncommuting matrices exactly. Both check a zero cyclic residual with nonzero derivative and quadratic terms.

<!-- CLAIMS: C-003 -->
Run from the repository root on the project Mac.

<!-- CLAIMS: C-004 -->
~~~sh
(
set -e
python3 -B research/dark_spinor/code/python/lord_frame_algebra.py
cd research/dark_spinor/code/wolfram
gtimeout -k 5 55 /Applications/Wolfram.app/Contents/MacOS/WolframKernel \
  -noprompt -run 'If[Check[Get["lord_frame_algebra.wl"], $Failed] ===
    $Failed, Exit[1], Exit[0]]'
)
~~~
