# Lord dual frame derivatives provenance

<!-- CLAIMS: C-001 -->
Source examined was the supplied local scan of E. A. Lord, *General relativity from gauge invariance*, Proc. Camb. Philos. Soc. 69, 423–442 (1971), DOI 10.1017/S0305004100046862. Equations (4-17), (4-18), and (4-24) are on printed p. 435. The sentence just before (4-24) gives the stronger two-product identity tested in the note. The covector projection (4-35) is on printed p. 436.

<!-- CLAIMS: C-002 -->
L-D10 and L-D11 at 4fa3c07 verify the Clifford bivector and connection convention used by the metric check. L-D41, L-D42 and L-D43 are on main at 13ec884. L-D41 checks the Leibniz rule on an upper and lower vector with nonzero connection contributions. L-D42 checks the lowered connection and the four-product anticommutator derivative. It also gives a direct nonzero derivative of an ordered gamma product under a local similarity. L-D43 checks covector projection and the scalar pairing in nontrivial reference arrays. The first Wolfram pass fed a scalar to a zero-test helper that expected an array. The retained version checks either input type.

<!-- CLAIMS: C-003 -->
Run from the repository root on the project Mac.

<!-- CLAIMS: C-004 -->
~~~sh
(
set -e
python3 -B research/dark_spinor/code/python/lord_frame_duality.py
cd research/dark_spinor/code/wolfram
gtimeout -k 5 55 /Applications/Wolfram.app/Contents/MacOS/WolframKernel \
  -noprompt -run 'If[Check[Get["lord_frame_duality.wl"], $Failed] ===
    $Failed, Exit[1], Exit[0]]'
)
~~~
