# Lord Bargmann–Wigner checks provenance

<!-- CLAIMS: C-001 -->
The source is E. A. Lord, *General relativity from gauge invariance*, Proc. Camb. Philos. Soc. 69, 423–442 (1971), DOI 10.1017/S0305004100046862. The rank-four spinor-to-tensor map is on printed pp. 428–429. Equations (4-9) and (4-11) are on p. 434 and (4-26)–(4-29) on p. 436. The code omits a common nonzero normalization in each spinor-to-tensor map because the algebraic identities and ranks are invariant under that rescaling. The two implementations use this normalization convention (L-D48, L-D49).

<!-- CLAIMS: C-002 -->
L-D44 and L-D45 at 759326d checked the local rotation and the two lower-slot connections. L-D50 and L-D51 at 6d30005 check the normalized Weyl generator and the pointwise nonzero-mass Bargmann–Wigner witness with a local change of frame. The first massive test value had a vanishing bare residual by symmetry. A different symmetric value produced a nonzero bare residual and a zero corrected residual in both languages.

<!-- CLAIMS: C-003 -->
L-D48 and L-D49 at 2a2978d construct real first-jet maps from the chiral spinor basis. The numerical entries are exact integers after taking real and imaginary components. Python selects column pivots with rational arithmetic and Wolfram computes exact matrix ranks. Two development errors were corrected before publication. The first Python rank pass iterated stale coefficients after updating a column. The first Wolfram spin-one tensor left a nested sum as a list. The retained scalar tensor components and exact ranks agree.

<!-- CLAIMS: C-004 -->
For rank two, the map compares the spinor residual with the stacked divergence and closure. For rank four, it compares the spinor, divergence and three-slot cyclic residual individually and together. A rank comparison on the stacked map is required for kernel equality. Equal ranks of the individual maps alone would only establish equal null-space dimensions (L-D48, L-D49).

<!-- CLAIMS: C-005 -->
Run from the repository root on the project Mac.

<!-- CLAIMS: C-006 -->
~~~sh
(
set -e
cd research/dark_spinor/code/python
python3 -B lord_rank_covariance.py
python3 -B lord_bw_jets.py
cd ../wolfram
for source_file in lord_rank_covariance lord_bw_jets; do
  gtimeout -k 5 65 /Applications/Wolfram.app/Contents/MacOS/WolframKernel \
    -noprompt -run "If[Check[Get[\"$source_file.wl\"],\$Failed] ===
      \$Failed, Exit[1], Exit[0]]"
done
)
~~~
