(* DS-G97n. Check the intermediate normal's weighted Minkowski length
   and re-evaluate the convolution with a direct hyperbolic integral. *)
eta=DiagonalMatrix[{1,-1,-1,-1}];
u={1,0,0,0}; v={Cosh[r],0,0,Sinh[r]};
w=a u+b v;
If[FullSimplify[w.eta.w-(a^2+b^2+2 a b Cosh[r])]!=0,Exit[1]];
(* K_1 is the modified Bessel function for the radial Haar integral. *)
scaled[a_,b_,r_] := Module[{q=Sqrt[a^2+b^2+2 a b Cosh[r]]},
 (a+b)^2 BesselK[1,q]/q];
density[t_,a_,b_,r_] := Module[{z=b Sinh[r] Sinh[t]},
 Sinh[t]^2 Exp[-(a+b Cosh[r]) Cosh[t]] If[z==0,1,Sinh[z]/z]];
direct[a_,b_,r_] := (a+b)^2 NIntegrate[density[t,a,b,r],
 {t,0,Log[100/(a+b Exp[-r])]},WorkingPrecision->32,AccuracyGoal->21];
csv[row_] := Print[StringRiffle[ToString[InputForm[N[#]]]&/@row,","]];
Print["DS-G97n direct hyperbolic integral and invariant radial factor"];
Do[{a0,b0,r0}=row; numeric=direct[a0,b0,r0]; formula=scaled[a0,b0,r0];
 If[Abs[numeric-formula]>10^-18,Exit[2]];
 csv[{a0,b0,r0,numeric,formula}],
 {row,{{1/10,1/10,0},{1/10,1/10,2},{3/100,1/100,3}}}];
Print["total_damping,rapidity,symmetric,asymmetric,symmetric_limit,asymmetric_limit"];
Do[csv[{s,r0,scaled[s/2,s/2,r0],scaled[s^2,s (1-s),r0],Sech[r0/2]^2,1}],
 {s,{1/10,1/100,1/1000,1/10000}},{r0,{0,1,2,3,4}}];
Exit[0];
