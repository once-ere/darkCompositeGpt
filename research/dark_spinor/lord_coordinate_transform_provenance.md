# Lord reference transformations provenance

<!-- CLAIMS: C-001 -->
The supplied scan of E. A. Lord, *General relativity from gauge invariance*, Proc. Camb. Philos. Soc. 69, 423–442 (1971), DOI 10.1017/S0305004100046862, prints Eqs. (4-40)–(4-42) on p. 437. The paragraph introduces $\mathrm{SL}(4,\mathbb R)$ and then interprets integrable maps as coordinate transformations. The comparison retains its determinant-one condition.

<!-- CLAIMS: C-002 -->
L-D37 in efb92fc starts with $d_0=\partial_t$, $d_1=(1+t)\partial_x$, $d_2=\partial_y$, and $d_3=\partial_z$. The variables $t,x,y,z$ are local coordinates on a patch with $1+t\ne0$. Each implementation changes the directional basis by the inverse of a local unimodular shear and computes its bracket directly. The $t$-dependent shear has zero curl and the $x$-dependent shear has nonzero curl.

<!-- CLAIMS: C-003 -->
L-D38 in efb92fc starts from a coordinate basis, uses $y^1=x^1+(x^0)^2$ for new coordinates $y^\mu$ in terms of old $x^\mu$, and checks covariance on a test vector. Here $H^\alpha{}_\mu=\partial x^\alpha/\partial y^\mu$ is the inverse Jacobian. The programs check the inhomogeneous derivative and cancellation of that term in the antisymmetric affine connection. Python uses exact rational and integer witnesses. Wolfram treats the transformations symbolically.

<!-- CLAIMS: C-004 -->
Run from the repository root on the project Mac.

<!-- CLAIMS: C-005 -->
~~~sh
python3 -B research/dark_spinor/code/python/lord_reference_transform.py
cd research/dark_spinor/code/wolfram
gtimeout -k 5 60 /Applications/Wolfram.app/Contents/MacOS/WolframKernel \
  -noprompt -run "Get[\"$PWD/lord_reference_transform.wl\"];Exit[]"
~~~
