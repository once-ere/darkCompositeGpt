(* DS-G99n and DS-G99o. Exact symbolic nonlinear Cartan checks. *)
ClearAll["Global`*"];
e=Array[ee,{3,4}]; f=Array[ff,{3,4}];
pairs=Subsets[Range[4],{2}];
area[x_, i_,{a_,b_}] := Module[{j=Mod[i,3]+1, k=Mod[i+1,3]+1},
  x[[j,a]] x[[k,b]]-x[[j,b]] x[[k,a]]];
flatArea=Flatten[Table[area[e,i,p]-area[f,i,p],{i,3},{p,pairs}]];
mat=D[flatArea,{Join[Flatten[e],Flatten[f]]}];
basis={{0,1,0,0},{0,0,1,0},{0,0,0,1}};
gen={{1,2,0,1},{2,0,3,0},{1,1,1,2}};
data={0 basis,2 basis,DiagonalMatrix[{1,2,3}].basis,gen,gen/64};
jac[x_] := mat/.Thread[Join[Flatten[e],Flatten[f]]->Join[Flatten[basis],Flatten[x]]];
ranks=MatrixRank[jac[#]]& /@ data;
presymplectic[j_] := ArrayFlatten[{{ConstantArray[0,{24,24}],Transpose[j]},
   {-j,ConstantArray[0,{18,18}]}}];
twoFormRanks=MatrixRank[presymplectic[jac[#]]]& /@ data;
zeroFBlock=And@@(PossibleZeroQ /@ Flatten[jac[0 basis][[All,13;;24]]]);
Print["DS-G99n ranks=",ranks," 2form_ranks=",twoFormRanks," vanishing_f_columns=",zeroFBlock];
If[ranks =!= {12,12,15,18,18} || twoFormRanks =!= 2 ranks || !TrueQ[zeroFBlock],Exit[1]];

(* The isotropic algebraic potential retains the full determinant interaction. *)
ffull=Array[aux,{4,4}];
uu=2 af (Tr[ffull]^2-Tr[ffull.ffull])+24 Det[ffull];
zero=Thread[Flatten[ffull]->0];
gradient=D[uu,{Flatten[ffull]}];
hessian=D[gradient,{Flatten[ffull]}]/.zero;
potentialZero=And@@(PossibleZeroQ /@ (gradient/.zero));
hessianFact=Factor[Det[hessian]];
(* Pull back the potential and the area-weighted interaction linear in curvature. *)
curv=Array[rr,18]; eOnly=Flatten[Table[area[e,i,p],{i,3},{p,pairs}]];
kineticDiff=Expand[(curv.flatArea-curv.eOnly)/.Thread[Flatten[f]->0]];
Print["DS-G99o zero_branch_gradient=",potentialZero," hessian_determinant=",hessianFact,
   " kinetic_pullback_residual=",kineticDiff];
If[!TrueQ[potentialZero] || kineticDiff =!= 0 || hessianFact =!= -12884901888 af^16,Exit[2]];
Exit[0];
