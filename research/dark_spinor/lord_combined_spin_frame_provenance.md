# Combined spin and frame provenance

<!-- CLAIMS: C-001 -->
The supplied Lord scan is E. A. Lord, *General relativity from gauge invariance*, Proc. Camb. Philos. Soc. 69, 423–442 (1971), DOI 10.1017/S0305004100046862. Equations (4-8) and (4-11)–(4-14) are on printed p. 434. The auxiliary and derivative-trace transformations (4-16) and (4-21)–(4-23) are on p. 435. The frame-fixed chirality and spin law (4-30)–(4-32) are on p. 436.

<!-- CLAIMS: C-002 -->
L-D07 and L-D11 in 4fa3c07 are the earlier fixed-frame connection and bivector checks. L-D17 and L-D18 in 77737a8 verify the corresponding auxiliary and derivative-trace shift in a fixed frame. L-D44, L-D45 and L-D46 in 759326d check a varying Clifford basis, a rank-two field under a local spin lift and constant nonidentity Lorentz rotation, and chirality. L-D47 in 1a90167 verifies both inhomogeneous terms in the connection split under the combined transformation.

<!-- CLAIMS: C-003 -->
Use $s(x)=I_2+x n$ for a nilpotent $2\times2$ matrix $n$ with $n^2=0$. Use $\ell_0=\operatorname{diag}(-i,i)$ for the constant representative of the spatial $\pi$ rotation, and $\ell(x)=s(x)\ell_0s(x)^{-1}$ for its local representation in the chosen basis. Python tests the spin transformation and its derivatives in exact dyadic entries at $x=0$. Wolfram keeps $x$ symbolic. Both check the derivative along the rotated $x$ direction (L-D44, L-D45, L-D47).

<!-- CLAIMS: C-004 -->
Run from the project root.

<!-- CLAIMS: C-005 -->
~~~sh
(
set -e
python3 -B research/dark_spinor/code/python/lord_rank_covariance.py
cd research/dark_spinor/code/wolfram
gtimeout -k 5 60 /Applications/Wolfram.app/Contents/MacOS/WolframKernel \
  -noprompt -run 'If[Check[Get["lord_rank_covariance.wl"], $Failed] ===
    $Failed, Exit[1], Exit[0]]'
)
~~~
