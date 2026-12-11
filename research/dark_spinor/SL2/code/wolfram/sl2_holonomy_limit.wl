(* DS-G97t. Symbolic moments of the limiting radial product, and
   independent random samples from its exact Gamma and uniform factors. *)
gammaMoment[a_] := Integrate[y^(1+a) Exp[-y],{y,0,Infinity}];
angleMoment[a_] := Integrate[t^a/2,{t,0,2}];
limitingMoment[a_] := gammaMoment[a]^4 angleMoment[a]^3;
boundConstant = gammaMoment[-1/2]^4 ((Integrate[t^(-1/2)/2,{t,0,1}])+1/2)^3;
If[limitingMoment[1] =!= 16 || limitingMoment[2] =!= 3072 ||
   FullSimplify[boundConstant - 27 Pi^2/128] =!= 0,Exit[1]];
Print["Exact first and second moments: ",{limitingMoment[1],limitingMoment[2]}];
Print["Exact compact-set bound coefficient: ",boundConstant];
SeedRandom[9742];
n=200000;
sample=Times@@Join[Table[RandomVariate[GammaDistribution[2,1],n],{4}],
                   Table[RandomReal[{0,2},n],{3}]];
moments={Mean[sample],Mean[sample^2]};
cdf=Function[t,Count[sample,x_/; x<=t]/n]/@{1,4,16,64};
If[Abs[moments[[1]]-16]>0.5 || Abs[moments[[2]]-3072]>400,Exit[2]];
Print["Sample moments: ",moments];
Print["Sample cumulative probabilities at 1, 4, 16, 64: ",N[cdf]];
