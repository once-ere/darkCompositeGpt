(* DS-B89. Independent exact matrix and cutoff-free Schur-envelope check.
   The radial logarithm uses the full interval and its analytic tail. *)
mu=2/3; kf=2; g2=4/25;
charge={{1,Sqrt[2]},{Sqrt[2],0}};
If[Sort[Eigenvalues[charge]]=!={-1,2},Exit[1]];
(* Subtracting the even frequencies from the bosonic sum gives the
   thermal tanh factor in the fermionic pair susceptibility. *)
If[FullSimplify[2 Coth[2 y]-Coth[y]-Tanh[y],y>0]=!=0,Exit[2]];
pref=2 g2 kf/(8 Pi^2 mu);
scale[t_] := Sqrt[1+2 t/mu]/(2 t/mu);
ell[t_] := ArcSinh[2 scale[t]];
bound[t_] := pref (1+ell[t]+ell[t]^2/2);
(* Integrate the core directly in x=tanh(u/2), with high precision.
   Beyond x0 the min-envelope gives exactly ell^2/2. *)
integrated[t_] := Module[{x0=N[Exp[-ell[t]],40],core},
 core=NIntegrate[-Log[x]/(1-x^2),{x,0,x0},
   WorkingPrecision->35,AccuracyGoal->23,PrecisionGoal->23];
 N[pref (4 scale[t] core+ell[t]^2/2),18]];
Print["DS-B89 temperature,closed_norm_bound,integrated_envelope_bound"];
csv[row_] := Print[StringRiffle[ToString[InputForm[N[#]]]&/@row,","]];
Do[csv[{t,bound[t],integrated[t]}],
 {t,{1/1000000,1/100000,1/50000,1/10000,1/1000,3/500,1/50,1/10}}];
endpoint=t/.FindRoot[bound[t]==1,{t,SetPrecision[1.2 10^-5,35]},
 WorkingPrecision->32];
If[Abs[bound[endpoint]-1]>10^-20||bound[3/500]>=257/1000,Exit[3]];
Print["DS-B89 closed_bound_equals_one=",N[endpoint,15]];
Exit[0];
