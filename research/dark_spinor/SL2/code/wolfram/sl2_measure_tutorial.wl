(* DS-G97x. Integrate the illustrative two-variable Gaussian symbolically. *)
joint = Exp[-(2 x^2+2 x y+y^2)/2]/(2 Pi);
marg = FullSimplify[Integrate[joint,{y,-Infinity,Infinity}],Element[x,Reals]];
moments = Integrate[# joint,{x,-Infinity,Infinity},{y,-Infinity,Infinity}]& /@ {x^2,x y,y^2};
If[FullSimplify[marg-Exp[-x^2/2]/Sqrt[2 Pi],Element[x,Reals]]=!=0 || moments =!= {1,-1,2},Exit[1]];
Print["Exact geometry marginal density: ",marg];
Print["Variance X, covariance XY, variance Y: ",moments];
(* Opposite imaginary parts cancel when the unobserved link label is summed. *)
halfPhases = FullSimplify[{Exp[I Pi/3],Exp[-I Pi/3]}/2];
If[FullSimplify[Total[halfPhases]]=!=1/2,Exit[2]];
Print["Complex vectors and their sum: ",halfPhases," ; ",FullSimplify[Total[halfPhases]]];
