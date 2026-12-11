(* From research/dark_spinor, run in Terminal:
   kernel=/Applications/Wolfram.app/Contents/MacOS/WolframKernel
   "$kernel" -noprompt -script code/wolfram/mixed_pair_imbalance.wl
   Compare stdout with results/mixed_pair_imbalance_wolfram.txt. *)
(* The inverse coupling and gap are dimensionless in the shell half-width.
   Compare the gapped branch energy with the unpaired branch before locating
   the gapless stationary solution. *)
inv=3 Pi/Log[5];
x0=Csch[inv];
energy[x_] := x^2 inv - Sqrt[1+x^2] + 1 - x^2 ArcSinh[1/x];
If[FullSimplify[energy[x0]-(1-Sqrt[1+x0^2])] =!= 0, Exit[1]];
hc=x0/Sqrt[1+Sqrt[1+x0^2]];
hN=Exp[-inv];
h=3 x0/5;
(* The quasiparticle blocking interval removes the indicated inverse-
   hyperbolic-sine term. The curvature determines the stability of that
   stationary branch. *)
gapless=q /. FindRoot[ArcSinh[1/q]-ArcSinh[Sqrt[h^2-q^2]/q]==inv,{q,h/2},WorkingPrecision->35];
curv=-2 (h/Sqrt[h^2-gapless^2]-1/Sqrt[1+gapless^2]);
If[!TrueQ[curv<0 && hN<hc<x0],Exit[1]];
Print["DS-B28 paired_gap=",N[x0,17]," crossing=",N[hc,17]," ratio=",N[hc/x0,17]];
Print["DS-B29 normal_spinodal=",N[hN,17]," gapless_gap=",N[gapless,17]," curvature=",N[curv,17]];
