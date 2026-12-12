(* DS-B98a. Verify the new bivector trace with exact Euclidean gamma
   matrices, then evaluate the pole-subtracted spacelike covariances. *)
ii=IdentityMatrix[2]; zz=ConstantArray[0,{2,2}];
ga=Join[Table[With[{v=PauliMatrix[j]},ArrayFlatten[{{zz,-I v},{I v,zz}}]],{j,3}],
 {ArrayFlatten[{{zz,ii},{ii,zz}}]}];
one=IdentityMatrix[4]; g5=Dot@@ga; m=1/2;
slash[v_]:=Sum[v[[j]]ga[[j]],{j,4}];
basis=IdentityMatrix[4]; k={1/5,-2/5,3/7,1/2}; p=3/2;
x=p basis[[4]]-k; y=-p basis[[4]]-k;
biv=ga[[4]].ga[[1]];
orig=(m one-I slash[x]).(I ga[[1]]).(m one-I slash[y]);
pt=basis-Outer[Times,k,k]/(k.k);
gs=-Sum[pt[[a,b]] ga[[a]].orig.ga[[b]],{a,4},{b,4}];
nums=Simplify[-Tr[biv.#]/4& /@ {orig,-g5.orig.g5,gs}];
expected=2m p {1,-1,1-2(k[[1]]^2+k[[4]]^2)/(k.k)};
If[nums=!=expected,Exit[1]];
Print["Exact bivector numerator residuals: ",nums-expected];

ms=m^2; a0=1/20; b0=1/50; c0=1/100;
d[s_]:=With[{b=Sqrt[1+4ms/s],l=2ArcSinh[Sqrt[s/(4ms)]]},(-2+b l)/(8Pi^2)];
dt[s_]:=With[{b=Sqrt[1+4ms/s],l=2ArcSinh[Sqrt[s/(4ms)]]},
 (-16/9+2b^2/3+(b-b^3/3)l)/(8Pi^2)];
f[1,s_]:=a0+b0 s-(s+4ms)d[s];
f[2,s_]:=s(b0-d[s]);
f[3,s_]:=s(c0-dt[s]);
pole=Table[s/.FindRoot[f[j,s],{s,SetPrecision[5,48]},WorkingPrecision->48],{j,3}];
res=Table[1/(D[f[j,s],s]/.s->pole[[j]]),{j,3}];
finite=Table[-(D[f[j,s],{s,2}]/.s->pole[[j]]) res[[j]]^2/2,{j,3}];
cov[j_,s_?NumericQ]:=If[Abs[s-pole[[j]]]<10^-10,finite[[j]],
 1/f[j,s]-res[[j]]/(s-pole[[j]])];

(* The spectral and direct computations differ in the representation
   of the exchanged covariance. Use an integral over the original k. *)
kernel[s_,which_,k_?NumericQ,a_?NumericQ]:=Module[
 {t,ap,d0,dd,den,xx,pp,gg,ee,mode},
 t=Cos[a]^2; ap=Sin[a]^2/3;
 d0=k^2+ms; den=(d0+s)^2-4k^2 s t; dd=s(2d0+s-4k^2t);
 xx=If[which==2,t,ap]; mode=If[which==2,1,-1];
 pp=(mode s-(d0-2k^2xx)dd/d0^2)/den;
 gg=(mode s(1+2xx)-(d0(1+2xx)-6k^2xx)dd/d0^2)/den;
 ee=2m Sqrt[s]/den;
 k^3 Sin[a]^2/(2Pi^3) If[which==3,
   ee(cov[1,k^2]-cov[2,k^2]+cov[3,k^2](1-4t)/3),
   pp(cov[1,k^2]+cov[2,k^2])+gg cov[3,k^2]]
];
Do[
 val=Table[NIntegrate[kernel[s,j,k,a],{k,0,1,2,4,Infinity},{a,0,Pi/2},
   WorkingPrecision->20,AccuracyGoal->8,PrecisionGoal->7,MaxRecursion->11],{j,3}];
 Print["s=",s," total projections and Dirac transverse difference: ",
  N[Append[val,val[[1]]-val[[2]]],11]],{s,{1,4}}
];
