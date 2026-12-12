(* DS-B99n. Euclidean Hessian traces of D†D for a constant saddle. *)
sigmaM=Table[PauliMatrix[j],{j,3}];
id2=IdentityMatrix[2]; z2=ConstantArray[0,{2,2}]; id=IdentityMatrix[4];
g=Join[Table[ArrayFlatten[{{z2,-I sigmaM[[j]]},{I sigmaM[[j]],z2}}],{j,3}],
   {ArrayFlatten[{{z2,id2},{id2,z2}}]}];
p={q1,q2,q3,q4}; slash=Sum[p[[j]]g[[j]],{j,4}]; gs=Dot@@g;
aPlus=2m id-I slash; aMinus=2m id+I slash;
phase=slash.gs;
If[Expand[Tr[aPlus.aMinus]-4(4m^2+p.p)]=!=0||
   Expand[Tr[phase.(-phase)]-4p.p]=!=0||Expand[Tr[aPlus.(-phase)]]=!=0,Exit[1]];
aa={a1,a2,a3,a4}; kk={k1,k2,k3,k4};
sa=Sum[aa[[j]]g[[j]],{j,4}];
xa=2(kk.aa)id+(slash.sa-sa.slash)/2;
If[Expand[Tr[aPlus.xa]-16m kk.aa]=!=0||Expand[Tr[phase.xa]]=!=0,Exit[3]];
Print["Exact amplitude, phase and mixed Hessian traces verified."];

(* Solve the same regulated saddle independently before evaluating
   its pair and vector response integrals. *)
f[y_]:=y Log[y]-2(y+1)Log[y+1]+(y+2)Log[y+2];
m2=y/.FindRoot[f[y]==4Log[2]/3,{y,1/4,1/3},WorkingPrecision->26,PrecisionGoal->16];
kappa=8Pi^2/Log[2];
residue=8/(3 kappa)-f[m2]/(4 Pi^2);
If[Abs[residue]>10^-14,Exit[2]];
Print["Gap and phase inverse at zero: ",N[{Sqrt[m2],residue},16]];
loop[s_,l_,j_]:=NIntegrate[
 (x(1-x))^j Log[(m2+s x(1-x)+l^2)^2/
 ((m2+s x(1-x))(m2+s x(1-x)+2l^2))]/(16 Pi^2),
 {x,0,1},WorkingPrecision->25,PrecisionGoal->14];
Do[i0=loop[s,1,0]; i1=loop[s,1,1];
   Print["Transfer and three inverses: ",N[{s,2(s+4m2)i0,2s i0,1+8i1},16]],
   {s,{0,1/10,1,4,16}}];
