(* DS-G97f: independent exact gauge and plaquette expansion. *)
(* Use the real SL(2,R) subgroup and its invariant (time,x,z) subspace. A
   real spin matrix acts by congruence on real symmetric two-by-two matrices. *)
metric=DiagonalMatrix[{1,-1,-1}];
herm[{t_,x_,z_}] := {{t+z,x},{x,t-z}};
vector[m_] := {Tr[m]/2,m[[1,2]],(m[[1,1]]-m[[2,2]])/2};
act[a_,v_] := vector[a.herm[v].Transpose[a]];
scalar[u_,v_] := u.metric.v;
(* Use determinant-one endpoint transformations with rational entries. Change
   both timelike normals and both ends of the link before comparing the
   transported Lorentz scalar. *)
a={{5,3},{3,5}}/4; b=DiagonalMatrix[{3/2,2/3}];
link={{2,1},{1,1}};
vx={5/4,3/4,0}; vy={5/4,0,-3/4};
ward=Together[scalar[act[a,vx],act[a.link.Inverse[b],act[b,vy]]]-scalar[vx,act[link,vy]]];
If[ward=!=0,Exit[1]];
(* Compute the orientation-antisymmetric plaquette expansion to order h^2,
   then compare with the commutator of the infinitesimal vector actions on a
   basis. *)
ux={{0,1},{1,0}}/2; uz=DiagonalMatrix[{1,-1}]/2;
basis=IdentityMatrix[3];
mat[s_] := Transpose[act[s,#]& /@ basis];
biv[t_] := {{Cosh[t/2],Sinh[t/2]},{Sinh[t/2],Cosh[t/2]}};
diag[t_] := DiagonalMatrix[{Exp[t/2],Exp[-t/2]}];
p=biv[h].diag[h].biv[-h].diag[-h];
pInv=diag[h].biv[h].diag[-h].biv[-h];
series=Map[SeriesCoefficient[#,{h,0,2}]&, (mat[p]-mat[pInv])/2,{2}];
rx=Map[D[#,h]/.h->0&,mat[IdentityMatrix[2]+h ux],{2}];
rz=Map[D[#,h]/.h->0&,mat[IdentityMatrix[2]+h uz],{2}];
res=FullSimplify[series-(rx.rz-rz.rx)];
If[res=!=ConstantArray[0,{3,3}],Exit[2]];
Print["DS-G97f damping_gauge_residual=",ward," plaquette_commutator=",series,
 " series_residual=",res];
Exit[0];
