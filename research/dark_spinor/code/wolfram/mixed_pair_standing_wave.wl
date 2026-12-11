(* Run from research/dark_spinor in Terminal:
   kernel=/Applications/Wolfram.app/Contents/MacOS/WolframKernel
   "$kernel" -noprompt -script code/wolfram/mixed_pair_standing_wave.wl
   Compare stdout with results/mixed_pair_standing_wave_wolfram.txt. *)
(* Independent direct determinants and eigenvalues for two eight-site chains. *)
first=-3; last=4;
xi=17/100; spacing=64/100; b=73/100; omega=39/1000; d=13/100;
(* Build an eight-mode tridiagonal Hamiltonian. Its off-diagonal pair
   amplitudes alternate along each momentum chain. *)
hamiltonian[initial_, amps_] := Module[{n=Range[first,last], diagonal, edges},
  diagonal=(-1)^(n+initial) (xi+n spacing)-b;
  edges=(amps[[Mod[#+initial,2]+1]]& /@ Most[n]);
  DiagonalMatrix[diagonal]+DiagonalMatrix[edges,1]+DiagonalMatrix[edges,-1]
];
(* Subtract each single-wave contribution and restore the normal one.
   Apply this same combination to the determinant and signed-level energy
   tests. *)
four[h_, amp_] := Total[Table[
  h[hamiltonian[j,{d,amp}]]-h[hamiltonian[j,{d,0}]]
  -h[hamiltonian[j,{0,amp}]]+h[hamiltonian[j,{0,0}]],{j,0,1}]];
logAbsDet[mat_] := Log[Abs[Det[I omega IdentityMatrix[Length[mat]]-mat]]];
absSpectrum[mat_] := Total[Abs[Eigenvalues[N[mat,35]]]];
detResult=N[four[logAbsDet,d],24];
spectralResult=-four[absSpectrum,d]/2;
If[Abs[detResult+0.014704260741]>10^-12, Exit[1]];
If[Abs[four[logAbsDet,0]]>10^-25, Exit[1]];
Print["DS-B34 determinant_test=",detResult];
Print["DS-B34 spectral_test=",N[spectralResult,24]];
