(* Calculate annular multiplicities via exact integer polynomial
   coefficients rather than summing over pairs directly. *)
variance[ell_, cutoff_] := Module[{n, counts, q, freq, max},
 n=Floor[cutoff/(2 Pi)];
 counts=CoefficientList[Expand[(1+2 Sum[x^(j^2),{j,1,n}])^2],x];
 max=Min[Length[counts]-1,Floor[(cutoff/(2 Pi))^2]];
 q=4. Pi^2 Range[0,max];
 freq=Sqrt[1+q] (1+N[ell]^2 q)^2;
 Total[Take[counts,max+1] Coth[freq/2]/(2 freq)]
];
Print["Smoothed limit: ",N[Integrate[1/(1+r^2)^2,{r,0,8}]/(4 Pi),16]];
Do[Print["ell=",e,": scaled variance=",N[e variance[e,8/e],14]],{e,{1/20,1/40,1/80}}];
Print["No smoothing, cut 800: ",N[variance[0,800]/800,14]];
Print["Unsmoothed limit: ",N[1/(4 Pi),16]];
