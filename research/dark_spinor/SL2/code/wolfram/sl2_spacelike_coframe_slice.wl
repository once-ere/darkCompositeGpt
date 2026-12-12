(* Independent checks for the spacelike probability and conditional mean. *)
p = CDF[BetaDistribution[3/2,1/2],1/2] // FullSimplify;
If[FullSimplify[p-(1/2-1/Pi)] =!= 0,Exit[1]];
bf[q_] := PDF[BetaDistribution[3/2,1/2],q];
(* Evaluate the angular factor directly in q using a high-precision
   adaptive integral at the lightlike square-root boundary. *)
factor = NIntegrate[bf[q] (2 Sqrt[1-2 q]+1/Sqrt[1-2 q])/3,{q,0,1/2},
  WorkingPrecision->30,AccuracyGoal->16]/p;
i2 = Expectation[1/x,x \[Distributed] ChiDistribution[2]];
euclidean = Mean[ChiDistribution[4]] Mean[ChiDistribution[3]] i2 // FullSimplify;
Print["Spacelike reference probability = ",N[p,15]];
Print["Euclidean Gaussian-block weighted inverse mean = ",N[euclidean,15]];
Print["Conditional angular mean multiplier = ",N[factor,15]];
Print["Conditional Lorentz slice Dirichlet coefficient = ",N[euclidean factor,15]];
