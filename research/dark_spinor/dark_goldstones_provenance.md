# Provenance of the compact and global Goldstone count

<!-- CLAIMS: C-001 -->
The compact adjoint vacuum and vector mass are the model foundation DS-G07. The proposed mixed-parity spin-zero contraction is DS-G14, and the neutral particle–antiparticle contrast is DS-G25. 

<!-- CLAIMS: C-002 -->
The global counting premise is that the ordered branch preserves the relative phase of the two commuting vector charges. [Watanabe and Murayama, Phys. Rev. Lett. 108, 251602](https://arxiv.org/abs/1203.0609).

<!-- CLAIMS: C-003 -->
The local Wolfram kernel recomputes the potential Hessian and covariant-derivative mass matrix, checks the rank and kernel of the flavor-charge row, and integrates the thermal energy and momentum flux for one linear mode (DS-G42, DS-G43, DS-G44). The checked source and output were published at d1b5b2f. The thermal calculation treats the sound speed as fixed. Its stress pertains to the excitations in that background.

<!-- CLAIMS: C-004 -->
From the repository root on the project Mac, run

<!-- CLAIMS: C-005 -->
    gtimeout -k 5 55 /Applications/Wolfram.app/Contents/MacOS/WolframKernel \
      -noprompt -run "Get[\"$PWD/research/dark_spinor/code/wolfram/dark_goldstones.wl\"];Exit[]"
