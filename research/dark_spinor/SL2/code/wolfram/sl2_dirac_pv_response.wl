(* DS-B99k. Independently test the Euclidean Dirac traces,
   regulated radial loop, and continuum inverse zeros. *)
sigma=Table[PauliMatrix[j],{j,3}];
id2=IdentityMatrix[2]; z2=ConstantArray[0,{2,2}];
gamma=Join[Table[ArrayFlatten[{{z2,-I sigma[[j]]},{I sigma[[j]],z2}}],{j,3}],
   {ArrayFlatten[{{z2,id2},{id2,z2}}]}];
g5=Dot@@gamma;
id=IdentityMatrix[4];
slash[k_]:=Sum[k[[i]]gamma[[i]],{i,4}];
aa={a1,a2,a3,a4};bb={b1,b2,b3,b4};
num[k_]:=m id-I slash[k];
pairs=Table[FullSimplify[
 -Tr[num[aa].(I gamma[[i]]).num[bb].(I gamma[[j]])]
 -4 (KroneckerDelta[i,j](aa.bb+m^2)-aa[[i]]bb[[j]]-aa[[j]]bb[[i]])],{i,4},{j,4}];
If[pairs=!=ConstantArray[0,{4,4}],Exit[1]];
If[Expand[-Tr[num[aa].(I g5).num[bb].(I g5)]-4(aa.bb+m^2)]=!=0,Exit[2]];
q=aa-bb;
If[Expand[Sum[q[[i]] I gamma[[i]],{i,4}]-
   ((I slash[aa]+m id)-(I slash[bb]+m id))]=!=ConstantArray[0,{4,4}],Exit[3]];
Print["Pseudoscalar and vector traces and bare Ward contraction verified."];

(* Direct momentum quadrature at one finite PV mass. *)
masses={1,17,33}; c={1,-2,1};
radial=NIntegrate[p^3 Sum[c[[j]]/(p^2+masses[[j]]+3/4)^2,{j,3}]/(8 Pi^2),
   {p,0,1,Infinity},WorkingPrecision->28,PrecisionGoal->14];
exact=N[-Sum[c[[j]]Log[masses[[j]]+3/4],{j,3}]/(16 Pi^2),18];
If[Abs[radial-exact]>10^-13,Exit[4]];
Print["PV common radial check: ",radial];

(* Adaptive Feynman-parameter quadrature for the independent root check. *)
loop[s_?NumericQ,n_]:=NIntegrate[(x(1-x))^n Log[1+s x(1-x)],{x,0,1},
   WorkingPrecision->25,PrecisionGoal->17];
pair[s_?NumericQ]:=1/(50s)+1/50-loop[s,0]/(8 Pi^2);
vector[s_?NumericQ]:=1/100-loop[s,1]/(2 Pi^2);
r1=q2/.FindRoot[pair[q2],{q2,SetPrecision[20,25]},WorkingPrecision->25,PrecisionGoal->15];
r2=q2/.FindRoot[vector[q2],{q2,SetPrecision[20,25]},WorkingPrecision->25,PrecisionGoal->15];
Print["Independent inverse zeros: ",N[{r1,r2},17]];
Print["Moments at Q^2=4: ",N[{loop[4,0],loop[4,1]},17]];
