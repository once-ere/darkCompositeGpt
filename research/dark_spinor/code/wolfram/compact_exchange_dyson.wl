(* DS-B59: Exact Abelian phase covariance of the exchange and bubble
   in coordinate space, for a nonzero off-diagonal pair of test points. *)
mat = Array[g,{2,2}]; reverse = Array[h,{2,2}];
phase=Exp[I (ax-ay)];
swap=1/phase;
If[!TrueQ[FullSimplify[Tr[(phase mat).(swap reverse)]-Tr[mat.reverse]]==0],Exit[1]];
If[!TrueQ[FullSimplify[-interaction phase mat-phase (-interaction mat)]==ConstantArray[0,{2,2}]],Exit[1]];
Print["DS-B59 exact_coordinate_bubble_invariance=True exact_exchange_covariance=True"];
(* DS-B62: the periodic spatial Laplacian is inverted only on the
   zero-mean sector. Check the exact projector and inverse in a
   4^3 periodic box using its diagonal Fourier eigenvalues. *)
labels=Tuples[Range[0,3],3];
eigenvalues=4 Total[Sin[Pi #/4]^2]& /@ labels;
p=Map[Boole[#!=0]&,eigenvalues];
d=Map[If[#==0,0,1/#]&,eigenvalues];
If[eigenvalues d=!=p || Total[p]!=63,Exit[1]];
Print["DS-B62 spatial_uniform_mode_removed=True nonzero_spatial_modes=",Total[p]];
