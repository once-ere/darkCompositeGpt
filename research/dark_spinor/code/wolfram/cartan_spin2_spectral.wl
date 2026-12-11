(* Run from research/dark_spinor in Terminal:
   kernel=/Applications/Wolfram.app/Contents/MacOS/WolframKernel
   "$kernel" -noprompt -script code/wolfram/cartan_spin2_spectral.wl
   Compare stdout with results/cartan_spin2_spectral_wolfram.txt. *)
(* Flat Euclidean metric perturbation. Check the full transverse TT subspace. *)
ClearAll["Global`*"];
(* Fix the momentum along the fourth Euclidean axis. The upper three-by-
   three symmetric trace-free block spans the transverse and traceless
   metric perturbations. *)
h = {{u,v,w,0},{v,s,t,0},{w,t,-u-s,0},{0,0,0,0}};
p = {0,0,0,p4};
ricci = Table[(p . p h[[i,j]] - p[[i]] p . h[[All,j]] -
      p[[j]] p . h[[All,i]] + p[[i]] p[[j]] Tr[h])/2, {i,4}, {j,4}];
scalar = Simplify[Tr[ricci]];
Print["DS-G99l linear_R=", scalar, " linear_Ricci_TT_factor=", Simplify[ricci[[1,2]]/h[[1,2]]]];
assume = msq > 0 && Element[{z,a},Reals] && a != 0;
(* The inverse quadratic kernel has poles at zero and at the second root
   of its denominator. Compare the residues and the partial fraction
   expression exactly. *)
poles = {0,-msq/a};
inv = 1/(z (msq+a z));
residues = FullSimplify[(Residue[inv,{z,#}] & /@ poles), assume];
apart = FullSimplify[inv - (1/z - 1/(z+msq/a))/msq, assume];
lowerBoundViolation = FullSimplify[z inv < 1/msq, msq>0 && a>0 && z>0];
Print["DS-G99m poles=",poles," residues=",residues," apart_residual=",apart,
      " lower_bound_violation=",lowerBoundViolation];
If[scalar =!= 0 || residues =!= {1/msq,-1/msq} || apart =!= 0 || !TrueQ[lowerBoundViolation], Exit[1]];
Exit[0];
