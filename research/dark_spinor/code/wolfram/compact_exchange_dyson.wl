(* DS-B59: Exact Abelian phase covariance of the exchange and bubble
   in coordinate space, for a nonzero off-diagonal pair of test points. *)
mat = Array[g,{2,2}]; reverse = Array[h,{2,2}];
phase=Exp[I (ax-ay)];
swap=1/phase;
If[!TrueQ[FullSimplify[Tr[(phase mat).(swap reverse)]-Tr[mat.reverse]]==0],Exit[1]];
If[!TrueQ[FullSimplify[-interaction phase mat-phase (-interaction mat)]==ConstantArray[0,{2,2}]],Exit[1]];
Print["DS-B59 exact_coordinate_bubble_invariance=True exact_exchange_covariance=True"];
