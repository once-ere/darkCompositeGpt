(* DS-B99t. Verify the Dirac trace before angular integration with
   explicit Euclidean Clifford matrices. *)
id=IdentityMatrix[2]; zz=ConstantArray[0,{2,2}];
gg=Join[Table[With[{t=PauliMatrix[j]},ArrayFlatten[{{zz,-I t},{I t,zz}}]],{j,3}],
 {ArrayFlatten[{{zz,id},{id,zz}}]}];
basis=IdentityMatrix[4];
slash[v_]:=Sum[v[[j]]gg[[j]],{j,4}];
k={1/5,-2/5,3/7,1/2}; m=1/2; p=3/2;
aa=p basis[[4]]-k; bb=-p basis[[4]]-k;
pt=basis-Outer[Times,k,k]/(k.k);
Do[
 mat=-Sum[pt[[a,b]] Tr[gg[[j]].gg[[a]].(m basis-I slash[aa]).gg[[j]].
   (m basis-I slash[bb]).gg[[b]]]/4,{a,4},{b,4}];
 hh=basis[[j]]+2 k[[j]] k/(k.k);
 form=(m^2+aa.bb)hh[[j]]-(hh.aa)bb[[j]]-(hh.bb)aa[[j]];
 If[Expand[mat-form]=!=0,Exit[1]];
 Print["Exact trace residual for index ",j,": ",mat-form],
 {j,{1,4}}
];

(* This independent evaluation uses the Euclidean transverse inverse
   with its isolated pole subtracted, rather than quadrature over the cut. *)
m2=1/4; slope=1/100;
d[s_]:=With[{b=Sqrt[1+4m2/s],l=2 ArcSinh[Sqrt[s/(4m2)]]},
 (-16/9+2 b^2/3+(b-b^3/3)l)/(8Pi^2)];
f[s_]:=s(slope-d[s]);
pole=s/.FindRoot[f[s],{s,SetPrecision[3,54]},WorkingPrecision->54];
res=1/(f'[pole]); finite=-f''[pole]/(2 f'[pole]^2);
cov[s_?NumericQ]:=If[Abs[s-pole]<10^-10,finite,1/f[s]-res/(s-pole)];

(* The perpendicular average is over the spatial two-sphere at fixed
   k_4=k Cos[theta]. The parallel trace tests the Ward relation. *)
value[s_,which_,k_?NumericQ,theta_?NumericQ]:=Module[{a,t,d0,den,dd,h,n0,sign},
 t=Cos[theta]^2; a=If[which==1,(1-t)/3,t]; sign=If[which==1,-1,1];
 d0=k^2+m2; h=1+2a; n0=d0 h-6 k^2 a;
 den=(d0+s)^2-4 k^2 s t; dd=s(2d0+s-4k^2 t);
 k^3 Sin[theta]^2 cov[k^2](sign s h-n0 dd/d0^2)/(2Pi^3 den)
];
Do[
 r=Table[NIntegrate[value[s,j,k,theta],{k,0,1,2,4,Infinity},{theta,0,Pi/2},
  WorkingPrecision->22,AccuracyGoal->9,PrecisionGoal->8,MaxRecursion->12],{j,{1,4}}];
 Print["p squared=",s," traces and transverse remainder: ",N[Append[r,r[[1]]-r[[2]]],13]],
 {s,{1,4,16}}
];
