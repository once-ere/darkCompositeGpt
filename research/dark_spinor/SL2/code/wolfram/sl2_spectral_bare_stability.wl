(* DS-B98c. Spacelike matching by independent analytic vector inverse
   and finite Pauli–Villars loop quadrature. *)
m2=1/4; c=1/100;
dt[s_]:=With[{b=Sqrt[1+4m2/s],l=2ArcSinh[Sqrt[s/(4m2)]]},
 (-16/9+2 b^2/3+(b-b^3/3)l)/(8Pi^2)];
f[s_]:=s(c-dt[s]);
root=s/.FindRoot[f[s],{s,SetPrecision[3,55]},WorkingPrecision->55];
res=1/f'[root];
prescribed[s_]:=1/f[s]-res/(s-root);
Do[
 d=m2+x(1-x)s;
 loop=8s NIntegrate[x(1-x)Log[1+l^4/(d(d+2l^2))],{x,0,1},
   WorkingPrecision->29,PrecisionGoal->19]/(16Pi^2);
 Print["s=",s," Lambda=",l," target and bare: ",N[{1/prescribed[s],1/prescribed[s]-loop},15]],
 {s,{1,4,16}},{l,{8,64,512}}
];

(* Two momentum blocks. Construct H directly and verify its determinant
   in terms of the two distinct squares (p+a)^2 and (p-a)^2. *)
id=IdentityMatrix[2]; zz=ConstantArray[0,{2,2}];
g4=ArrayFlatten[{{zz,id},{id,zz}}];
g1=ArrayFlatten[{{zz,-I PauliMatrix[1]},{I PauliMatrix[1],zz}}];
mat=KroneckerProduct[g4,PauliMatrix[3]]+amp KroneckerProduct[g1,PauliMatrix[1]];
dets=Table[Factor[Det[(m2+j 16) IdentityMatrix[8]+mat.mat]],{j,0,2}];
expected=Table[((m2+j 16+(1+amp)^2)(m2+j 16+(1-amp)^2))^4,{j,0,2}];
If[Expand[dets-expected]=!={0,0,0},Exit[1]];
coeff={1,-2,1}; masses=Table[m2+j 16,{j,0,2}];
matter=-Sum[coeff[[j]] Log[dets[[j]]],{j,3}]/2;
curv=FullSimplify[D[matter,{amp,2}]/.amp->0];
bare=1/10-curv;
quartic=2 Abs[coeff].(masses^(-2));
Print["Toy matter Hessian, bare and stabilizer: ",N[{curv,bare,quartic},16]];
Do[
 energy=(matter/.amp->a)-(matter/.amp->0)+bare a^2/2;
 Print["a=",a," quadratic+matter and stabilized: ",N[{energy,energy+quartic a^4},16]],
 {a,{1/10,1/4,1/2}}
];
