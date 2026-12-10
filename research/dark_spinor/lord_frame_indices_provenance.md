# Lord frame-index audit provenance

<!-- CLAIMS: C-001 -->
The source was the locally supplied scan of E. A. Lord, *General relativity from gauge invariance*, Proc. Camb. Philos. Soc. 69, 423–442 (1971), DOI 10.1017/S0305004100046862. The printed reference-frame definitions were read on p. 436 and the two suspect index strings, compatible derivative, and transformed bracket were examined on p. 437.

<!-- CLAIMS: C-002 -->
The two independent implementations and their saved output are on main at 879e382. L-D13 checks the inverse metric relations in the chosen frame. L-D14 checks the change to the differentiated frame row in Eq. (4-37). L-D15 checks the free output index of Eq. (4-38) through a projected vector. L-D16 checks a nonzero original frame commutator and its cancellation in the coordinate basis. Wolfram uses an exponential frame factor and Python uses a linear factor evaluated at a rational point.

<!-- CLAIMS: C-003 -->
Run the following from the repository root on the project Mac.

<!-- CLAIMS: C-004 -->
```sh
python3 -B research/dark_spinor/code/python/lord_frame_checks.py
cd research/dark_spinor/code/wolfram
gtimeout -k 5 60 \
  /Applications/Wolfram.app/Contents/MacOS/WolframKernel \
  -noprompt -run "Get[\"$PWD/lord_frame_checks.wl\"];Exit[]"
```

<!-- CLAIMS: C-005 -->
The scans establish the printed index strings. The derivation establishes the free-index repair, and the two programs test it in explicit frames. The programs do not establish the curvature equations or the nonlinear gravitational dynamics.
