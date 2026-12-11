id=IdentityMatrix[2];
z=ConstantArray[0,{2,2}];
sig={{{0,1},{1,0}},{{0,-I},{I,0}},{{1,0},{0,-1}}};
gamma=Prepend[ArrayFlatten[{{z,#},{-#,z}}]& /@ sig,ArrayFlatten[{{id,z},{z,-id}}]];
pseudo=-(Dot @@ gamma);
sgn={1,-1,-1,-1};
coeff=Sum[sgn[[j]] Tr[gamma[[j]].pseudo.gamma[[j]].pseudo],{j,4}]/Tr[pseudo.pseudo]^2;
adj=Table[-I Signature[{a,b,c}],{a,3},{b,3},{c,3}];
traceSum=Sum[Tr[adj[[a]].adj[[a]]],{a,2}];
color=traceSum/9;
(* Explicit exchange maps field order bar1,psi2,bar3,psi4 to bar1,psi4,bar3,psi2. *)
oddExchange=Signature[{1,4,3,2}];
If[{coeff,oddExchange,color} =!= {1,-1,4/9},Exit[1]];
Print["DS-G60 matrix coefficient ",coeff,", Grassmann coefficient ",oddExchange,", massive singlet trace fraction ",color];
bare=1/10;
matched=4Pi (1/10) color;
minCritical=2Pi^2/3;
critical=2Pi^2/(3(Sqrt[1+bare^2]-bare^2 ArcSinh[1/bare]));
If[!TrueQ[matched<minCritical<critical],Exit[1]];
Print["DS-G61 matched_g=",N[matched,17]," minimum_critical_g=",N[minCritical,17],
 " ratio_to_critical=",N[matched/critical,17]];
