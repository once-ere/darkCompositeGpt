(* DS-G97w. Sum the finite joint measure exactly before projecting it. *)
phases = {{0,0},{Pi/3,-Pi/3}};
(* The original joint law assigns probability 1/4 to each configuration. *)
joint = FullSimplify[Exp[I phases]/4];
normalizer = FullSimplify[Total[Flatten[joint]]];
weights = FullSimplify[(Total /@ joint)/normalizer];
(* The coframe has spatial scale 1 in the first row and 2 in the second. *)
mean = weights . {-1,-4};
If[weights =!= {2/3,1/3} || mean =!= -2,Exit[1]];
Print["Normalizing mass: ",normalizer];
Print["Coframe marginal: ",weights];
Print["Mean spatial metric component: ",mean];
(* Keep the sign of the selected link rather than summing it out. *)
signedByCoframe = FullSimplify[joint . {1,-1}/normalizer];
mixed = FullSimplify[signedByCoframe[[2]] - weights[[2]] Total[signedByCoframe]];
If[mixed =!= 2 I Sqrt[3]/9,Exit[2]];
Print["Mixed connected test: ",mixed];
