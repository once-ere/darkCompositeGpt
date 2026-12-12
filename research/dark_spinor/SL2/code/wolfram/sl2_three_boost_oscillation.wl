(* DS-G98q. Compute the three incident Lorentz blocks in exact
   arithmetic. The cyclic axis convention is e_1 x e_2 = e_3. *)
basis=IdentityMatrix[3];
j[i_]:=Mod[i,3]+1;
k[i_]:=Mod[i+1,3]+1;
block[r_]:=ArrayFlatten[{{{{1}},{{0,0,0}}},{ConstantArray[0,{3,1}],r}}];
lor[i_]:=Module[{n=basis[[j[i]]],m=basis[[k[i]]],a=basis[[i]],rot,boost},
 rot=Outer[Times,n,m]-Outer[Times,m,n]+Outer[Times,a,a];
 boost=ArrayFlatten[{{{{cc}},{ss n}},
    {Transpose[{ss n}],IdentityMatrix[3]+(cc-1)Outer[Times,n,n]}}];
 boost.block[rot]
];
rho[l_]:={l[[3,4]]-l[[4,3]],l[[4,2]]-l[[2,4]],l[[2,3]]-l[[3,2]]};
xb[l_]:=l[[1,2;;4]]+l[[2;;4,1]];
If[Table[rho[lor[i]],{i,3}]=!=(cc+1) basis,Exit[1]];
directions=Table[Expand[xb[lor[i]]/ss],{i,3}];
Print["Rotation rows: ",(cc+1) basis," scaled boost directions: ",directions];

(* Evaluate the homogeneous quadratic on an explicit positive shape
   in the kernel of the leading shift map, which is the symmetric space. *)
shape[d_]:={{1,d,0},{d,1,0},{0,0,1}}/Sqrt[3+2d^2];
q[b_]:=Sum[Cross[b[[All,j[i]]],b[[All,k[i]]]].directions[[i]],{i,3}];
witness=FullSimplify[q[shape[d]]];
If[FullSimplify[witness+2d/(3+2d^2)]=!=0,Exit[2]];
Print["Witness phase: ",witness," values at +/-1/2: ",{q[shape[1/2]],q[shape[-1/2]]}];

(* Multiply two constrained-sphere weights by the radial density for
   three links, including the Jacobian R^2 of the two relative radii. *)
jac=Det[3(cc+1)^2 IdentityMatrix[3]-(cc+1)^2 IdentityMatrix[3]]^(1/2);
density=(Pi^3/(2 jac))^2 cc^2 (cc^2-1)^(3/2);
Print["Equal-ratio logarithmic density limit: ",Limit[cc density,cc->Infinity]];
Do[Print["R=",r," scaled density=",N[(cc density)/.cc->r,16]],{r,{2,16,256,65536}}];
