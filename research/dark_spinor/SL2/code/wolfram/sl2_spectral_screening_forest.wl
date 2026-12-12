(* DS-B99v. Independent Clifford matrix calculation of the overlapping
   vertex forests, with exact Taylor coefficients up to degree two. *)
ii=IdentityMatrix[2]; zz=ConstantArray[0,{2,2}];
g=I Join[Table[With[{v=PauliMatrix[j]},ArrayFlatten[{{zz,-I v},{I v,zz}}]],{j,3}],
 {ArrayFlatten[{{zz,ii},{ii,zz}}]}];
unit=IdentityMatrix[4]; m=1/2;
slash[p_]:=Sum[p[[i]]g[[i]],{i,4}];
line[p_]:=(m unit-slash[p])/(m^2+p.p);
jet[p_,q_]:=With[{s=line[p],a=slash[q]},{s,-s.a.s,s.a.s.a.s}];
jetProduct[a_,b_]:=Table[Sum[a[[k]].b[[j+1-k]],{k,1,j}],{j,1,3}];
pair[p_,q_,v_]:=jetProduct[(#.v& /@ jet[p,q/2]),jet[p,-q/2]];
project[k_,v_]:=Sum[g[[j]].v.g[[j]],{j,4}]-slash[k].v.slash[k]/(k.k);
l={3/10,-1/5,1/10,3/20}; q={4/5,2/5,1/10,-3/10}; h={1/2,-1/5,2/5,3/10};
v=g[[1]];
ward=project[h,line[l+q/2].slash[q].line[l-q/2]]-project[h,line[l-q/2]-line[l+q/2]];
If[ward=!=ConstantArray[0,{4,4}],Exit[1]];
Print["Exact vertex Ward residual: ",Max[Abs[Flatten[ward]]]];
z0=line[-h]; pp=l+h+q/2; pm=l+h-q/2;
sp=line[pp]; sm=line[pm];
self[p_]:=-project[h,line[p-h]-z0+z0.slash[p].z0];
up=-sp.self[pp].sp; um=-sm.self[pm].sm;
vq=project[h,line[l+q/2].slash[q].line[l-q/2]-z0.slash[q].z0];
residual=up.slash[q].sm+sp.slash[q].um+sp.vq.sm-um+up;
If[residual=!=ConstantArray[0,{4,4}],Exit[2]];
Print["Exact prepared Ward residual: ",Max[Abs[Flatten[residual]]]];
f=-slash[h]/(h.h);
lim=Tr[project[h,line[l+q/2].v.line[l-q/2]-Total[pair[l,q,v]]].f.v.f];
Print["Once-subtracted hard-sector limit: ",N[lim,16]];

(* Low momentum l remains fixed and the other fermion line and the
   exchange momentum grow together. Evaluate the prepared trace and
   subtract its first three Taylor coefficients in the transfer. *)
Do[
 k=r h; p=l+k; u0=line[k].v.line[k]; w0=line[-k].v.line[-k];
 w=line[l+q/2].v.line[l-q/2]; u=line[p-q/2].v.line[p+q/2];
 wj=pair[l,q,v]; uj=pair[p,-q,v];
 base=jetProduct[project[k,#]& /@ wj,uj];
 sub1=project[k,w0];
 one=Tr[project[k,w-w0].u]-Total[Table[Tr[base[[j]]-sub1.uj[[j]]],{j,3}]];
 extra=Tr[project[k,w].u0]-Total[Tr[project[k,#].u0]& /@ wj];
 Print["r=",r," scaled traces: ",N[r^2 {one,one-extra},16]],
 {r,{4,16,64,256,512}}
];
