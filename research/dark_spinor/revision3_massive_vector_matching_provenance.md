# Provenance of the Revision 3 massive-vector projection

<!-- CLAIMS: C-001 -->
This matching uses two massive compact gauge components and a singlet projection in the exchanged Dirac and internal tensor. The underlying gap test is the Revision 3 uniform contact benchmark at 82f8ef1. The approximation retains the local, zero-exchanged-momentum term of the massive modes and the one neutral pseudoscalar channel.

<!-- CLAIMS: C-002 -->
The local Wolfram kernel and Python independently contract the Dirac trace and compact generators. The Grassmann permutation is specified separately from the numerical matrix reordering. Both evaluate the matched coefficient and the lower threshold bound (DS-G60, DS-G61). The checked code and outputs were published at 2c1d2e4.

<!-- CLAIMS: C-003 -->
Run from the repository root on the project Mac.

<!-- CLAIMS: C-004 -->
    python3 -B research/dark_spinor/code/python/neutral_vector_matching.py
    calc=research/dark_spinor/code/wolfram/neutral_vector_matching.wl
    gtimeout -k 5 55 /Applications/Wolfram.app/Contents/MacOS/WolframKernel \
      -noprompt -run "Get[\"$PWD/$calc\"];Exit[]"
