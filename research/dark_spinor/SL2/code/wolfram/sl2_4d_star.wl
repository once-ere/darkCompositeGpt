(* DS-G97p. Enumerate all positively rooted oriented faces in the
   subdivided four-dimensional block and count the chosen link incidences. *)
x0={1,1,1,1}; x1={2,1,1,1};
unit=IdentityMatrix[4];
incidences=Reap[Do[
 If[x[[mu]]<3&&x[[nu]]<3,
  loop={x,x+unit[[mu]],x+unit[[mu]]+unit[[nu]],x+unit[[nu]],x};
  Do[If[edge=={x0,x1},Sow[{x,mu,nu,1}]];
     If[edge=={x1,x0},Sow[{x,mu,nu,-1}]],{edge,Partition[loop,2,1]}]],
 {x,Tuples[Range[0,3],4]},{mu,1,4},{nu,mu+1,4}]][[2,1]];
expected=Flatten[Table[{{x0,1,j,1},{x0-unit[[j]],1,j,-1}},{j,2,4}],1];
If[Sort[incidences]=!=Sort[expected],Exit[1]];
(* The conformal coframe determinant gives s^4 and the two inverse
   matrices remove s^2. Paired opposite faces therefore subtract squares. *)
coframe=s IdentityMatrix[4];
If[FullSimplify[Det[coframe] Inverse[coframe][[1,1]] Inverse[coframe][[2,2]]-s^2,s>0]=!=0,Exit[2]];
Print["DS-G97p oriented incidences and conformal coframe factor exact"];
(* Evaluate the one-face angular average with Bessel functions. Use a
   logarithmic coefficient variable to handle the crossover near epsilon. *)
cap=7/20;
i[e_,g_] := (BesselK[0,e]-BesselK[0,Sqrt[e^2+4 g^2]])/(2 g^2);
average[e_,r_,k_] := Module[{expr,g=e(Exp[t]-1)},
 expr=k (g/r)^(k-1) (e+g) i[e,g]/r;
 NIntegrate[Evaluate[expr],{t,0,Log[1+r/e]},
   WorkingPrecision->38,AccuracyGoal->17,PrecisionGoal->17,MaxRecursion->18]];
scale[e_,k_]:=Switch[k,1,e,2,Log[1/e]^-2,3,1/Log[1/e]];
limit[k_]:=Switch[k,1,Pi/(2 cap),2,1/(2 cap^2),3,3/(2 cap^2)];
csv[row_] := Print[StringRiffle[ToString[InputForm[N[#]]]&/@row,","]];
Print["epsilon,dimension,rescaled_integral,limiting_coefficient"];
Do[csv[{e,k,scale[e,k] average[e,cap,k],limit[k]}],
 {e,{1/100,1/1000000,1/10000000000}},{k,1,3}];
joint[b_,k_] := NIntegrate[k u^(k-1) Log[1+4 b^2 u^2]/(4 b^2 u^2),
 {u,0,1},WorkingPrecision->35,AccuracyGoal->22];
Print["radius_over_epsilon,dimension,joint_limit"];
Do[csv[{b,k,joint[b,k]}],{b,{1/2,1,2}},{k,1,3}];
Exit[0];
