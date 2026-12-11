(* DS-G97u. Check the two-dimensional blocks of the aligned null boosts
   and independently integrate the radial characteristic function. *)
plus={{1,1},{1,1}};
minus={{1,-1},{-1,1}};
If[plus.minus =!= ConstantArray[0,{2,2}],Exit[1]];
target=MatrixPower[plus,4];
If[target[[1,2]]+target[[2,1]] =!= 16,Exit[2]];
Print["Opposite boost product: ",plus.minus,"; aligned slope: ",target[[1,2]]+target[[2,1]]];
radial=Integrate[y Exp[-(1-16 I t)y],{y,0,Infinity},Assumptions->Element[t,Reals]];
If[FullSimplify[ComplexExpand[Abs[radial]]-1/(1+256 t^2),
    Assumptions->Element[t,Reals]] =!= 0,Exit[3]];
Print["Limiting aligned modulus: ",FullSimplify[ComplexExpand[Abs[radial]],Assumptions->Element[t,Reals]]];
phase[y_,eps_] := With[{s=Sqrt[y^2-eps^2],z=Sqrt[1-eps^2]},
   (y+s)(1+z)^3-(y-s)(1-z)^3];
modulus[eps_,t_] := Abs[NIntegrate[Sqrt[y^2-eps^2] Exp[-y+I t phase[y,eps]],{y,eps,Infinity},
  WorkingPrecision->26,AccuracyGoal->14,PrecisionGoal->14]/
  NIntegrate[Sqrt[y^2-eps^2] Exp[-y],{y,eps,Infinity},WorkingPrecision->26]];
Do[Print[N[{t,modulus[3/10,t],modulus[1/10,t],modulus[3/100,t],1/(1+256 t^2)},12]],
  {t,{1/40,1/10,1/2}}];
