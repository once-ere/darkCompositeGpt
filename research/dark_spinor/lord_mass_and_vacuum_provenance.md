# Provenance of the Lord mass and vacuum checks

<!-- CLAIMS: C-001 -->
The primary source is E. A. Lord, “General relativity from gauge invariance,” *Proc. Camb. Philos. Soc.* 69, 423–442 (1971), DOI 10.1017/S0305004100046862. The source scan’s printed pp. 423–425 give the signature, Clifford identity, chirality convention, and form of the mass term. Printed pp. 438–440 give (5-1), (5-8)–(5-10) and (5-17)–(5-18). Definition 8.3 of the supplied context_M31.md gives the project comparison for the spin blocks.

<!-- CLAIMS: C-002 -->
L-D59, L-D60 and L-D61 in d92ed80 test the real-coordinate mass shell, spin-one cyclic derivative, and vacuum trace restriction. The Python mass-shell check includes a nonzero positive-energy rest spinor and uses exact matrix products. Wolfram tests independent momentum symbols. The vacuum checks use nonzero Weyl and Ricci tensor parts and test which curvature symmetries allow a nonzero Ricci part.

<!-- CLAIMS: C-003 -->
The earlier checks L-D34 in 4254118, L-D35 and L-D36 in b77e59b, L-D45 in 759326d, L-D48 in 2a2978d, L-D51 in 6d30005, and L-S08 in f578029 supply the frame connection, curvature identities, rank-two covariance, massless spin-two first-jet equivalence, and Weyl block conversion.

<!-- CLAIMS: C-004 -->
Run from the repository root on the project Mac. The archived output names begin with lord_vacuum_bridge under research/dark_spinor/results.

<!-- CLAIMS: C-005 -->
~~~sh
python3 -B research/dark_spinor/code/python/lord_vacuum_bridge.py
gtimeout -k 5 55 /Applications/Wolfram.app/Contents/MacOS/WolframKernel \
  -noprompt -run \
  "Get[\"$PWD/research/dark_spinor/code/wolfram/lord_vacuum_bridge.wl\"];Exit[]"
~~~
