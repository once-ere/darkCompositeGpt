(* Exact soft-matrix chart and independent Gaussian radial integral. *)
ClearAll["Global`*"];
adj2[m_] := {{m[[2,2]],-m[[1,2]]},{-m[[2,1]],m[[1,1]]}};
h=Array[hh,{2,2}]; p=IdentityMatrix[2]+t h;
z=-Tr[p]/(1+Det[p]);
soft=IdentityMatrix[2]+z adj2[p];
linear=FullSimplify[D[soft,t]/.t->0];
chartDet=Det[D[Flatten[linear],{Flatten[h]}]];
(* The two soft singular values have this determinant at fixed Frobenius norm. *)
u={{u1,u2},{u3,u4}};
rotation={{(a+c)/Sqrt[2],(b+d)/Sqrt[2]},{(-b+d)/Sqrt[2],(a-c)/Sqrt[2]}};
detIdentity=Expand[Det[rotation]-(a^2+b^2-c^2-d^2)/2];
normIdentity=Expand[Total[Flatten[rotation]^2]-(a^2+b^2+c^2+d^2)];
Print["DS-G99x soft_chart=",linear," chart_det=",chartDet,
 " determinant_identity=",detIdentity," norm_identity=",normIdentity];
If[chartDet=!=-1 || detIdentity=!=0 || normIdentity=!=0,Exit[1]];
ang=Integrate[2 Pi^2/Sqrt[x^2+eps^2(1+eps^2)],{x,-1/2,1/2},Assumptions->eps>0];
angularResidual=FullSimplify[ang-4Pi^2 ArcSinh[1/(2eps Sqrt[1+eps^2])],eps>0];
beta=13/10; damping=3/100000;
exact=Integrate[4Pi^2 r Exp[-beta r^2] Log[r],{r,0,Infinity}];
closed=-Pi^2 (EulerGamma+Log[beta])/beta;
numerical=NIntegrate[4Pi^2 r Exp[-beta r^2]
    (ArcSinh[r^2/(2damping Sqrt[r^2+damping^2])]-Log[1/damping]),
   {r,0,damping,1/10,1,Infinity},WorkingPrecision->28,AccuracyGoal->17,PrecisionGoal->17];
Print["DS-G99x angular_residual=",angularResidual," exact_finite_part=",N[exact,14],
 " last_damped=",N[numerical,14]];
If[angularResidual=!=0 || FullSimplify[exact-closed]=!=0 ||
   Abs[numerical-closed]>2 10^-6,Exit[2]];
Exit[0];
