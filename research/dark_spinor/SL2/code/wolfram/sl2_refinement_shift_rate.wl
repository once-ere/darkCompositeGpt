(* DS-G98r. Exact Cartesian rotations and the Gram limit. *)
rot0[h_] := {{Cos[h],-Sin[h],0},{Sin[h],Cos[h],0},{0,0,1}};
rot1[h_] := {{1,0,0},{0,Cos[h],-Sin[h]},{0,Sin[h],Cos[h]}};
rot2[h_] := {{Cos[h],0,Sin[h]},{0,1,0},{-Sin[h],0,Cos[h]}};
row[p_] := {p[[2,3]]-p[[3,2]],p[[3,1]]-p[[1,3]],p[[1,2]]-p[[2,1]]};
face[a_,b_] := a.b.Transpose[a].Transpose[b];
rho[h_] := {row[face[rot0[h],rot1[h]]],
 row[face[rot0[h],rot2[h]]],{0,0,0}}/h^2;
gram[a_] := With[{b=a.Transpose[a]},Tr[b] IdentityMatrix[3]-b];
scaled=FullSimplify[Table[Limit[rho[h][[i,j]],h->0],{i,3},{j,3}]];
limit=gram[scaled];
If[Sort[Eigenvalues[limit]]=!={4,4,8},Exit[1]];
Print["Curvature limit: ",scaled," Gram: ",limit," inverse trace: ",Tr[Inverse[limit]]];

(* Independent use of Gaussian moments. The omitted cutoff tail is
   bounded by the Gaussian exponential moment for the stated mesh. *)
Do[
 h0=1/n;
 b=Inverse[gram[N[rho[h0],65]]];
 trace=Tr[b];
 fourth=trace^2+2 Tr[b.b];
 vals=Table[With[{eta=4 h0^4 lam},
  Log[1-2 eta trace+eta^2 fourth]/h0^4],{lam,{1/4,1}}];
 Print["n=",n," trace=",N[trace,14]," log ratios=",N[vals,14]],
 {n,{4,16,64,256}}
];
