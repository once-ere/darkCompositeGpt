(* Exact finite-cell invariance and small-spacing Cartan curvature limit. *)
ClearAll["Global`*"];
eta=DiagonalMatrix[{1,-1,-1,-1}];
eye=IdentityMatrix[4];
boost[axis_,s_] := Module[{m=eye,c=(s+1/s)/2,d=(s-1/s)/2},
 m[[1,1]]=c;m[[axis,axis]]=c;m[[1,axis]]=d;m[[axis,1]]=d;m];
gg={boost[4,3/2],boost[3,5/4],boost[2,2],boost[3,6/5]};
links={boost[2,7/5],boost[3,4/3],boost[4,5/6],boost[2,9/8]};
e={{11/10,1/5,0,0},{0,4/5,1/10,0},{1/5,0,6/5,0},{0,1/5,0,9/10}};
f={{0,0,0,1/10},{1/10,2/5,1/10,0},{1/5,0,-3/10,0},{0,1/5,0,1/10}};
b={1/10,2/10,3/10,1/5};
aa=1/4;
plaquette[m_,n_,g_] := Module[{ll={links[[m]],links[[n]],Inverse[links[[m]]],Inverse[links[[n]]]}},
 Dot@@If[g==={},ll,Table[g[[i]].ll[[i]].Inverse[g[[Mod[i,4]+1]]],{i,4}]]];
area[co_,m_,n_] := Outer[Times,co[[m]],co[[n]]]-Outer[Times,co[[n]],co[[m]]];
form[p_] := (p-Inverse[p]).eta/(2 aa^2);
es=Permutations[Range[4]];
action[ee_,ff_,g_] := Module[{w,metric},
 w=Table[form[plaquette[m,n,g]]-area[ee,m,n]+area[ff,m,n],{m,4},{n,4}];
 metric=ee.eta.Transpose[ee];
 aa^4 (Sum[Signature[i]Signature[j] (w[[i[[1]],i[[2]],j[[1]],j[[2]]]]
    w[[i[[3]],i[[4]],j[[3]],j[[4]]]] +
    area[ee,i[[1]],i[[2]]][[j[[1]],j[[2]]]] area[ff,i[[3]],i[[4]]][[j[[3]],j[[4]]]])/4,
    {i,es},{j,es}]+Det[ee] b.Inverse[metric].b)];
base=action[e,f,{}];
cov=action[e.Transpose[gg[[1]]],f.Transpose[gg[[1]]],gg]-base;
tree={links[[1]],links[[2]],links[[3]]};
root=FoldList[Dot,eye,tree];
treeResidual=Table[root[[i]].tree[[i]].Inverse[root[[i+1]]]-eye,{i,3}];
haar=Det[Minors[gg[[1]],2]];

(* Check the independently lifted compensator transformation in a real
   subset of SU(2,2), preserving the off-diagonal Hermitian form J. *)
id2=IdentityMatrix[2]; zero2=ConstantArray[0,{2,2}];
jj=ArrayFlatten[{{zero2,id2},{id2,zero2}}];
skew={{0,1},{-1,0}};
upper[t_] := ArrayFlatten[{{id2,t skew},{zero2,id2}}];
lower[t_] := ArrayFlatten[{{id2,zero2},{t skew,id2}}];
lift[m_] := ArrayFlatten[{{m,zero2},{zero2,Transpose[Inverse[m]]}}];
u=upper[1/2]; v=lower[2/3]; gx=lower[3/5]; gy=upper[-1/4];
hx=lift[{{2,1},{1,1}}]; hy=lift[{{1,0},{2,1}}]; link=lift[{{1,1},{1,2}}];
lx=u.link.Inverse[v];
up=gx.u.Inverse[hx]; vp=gy.v.Inverse[hy];
check=Inverse[up].gx.lx.Inverse[gy].vp-hx.link.Inverse[hy];
hermitianErrors=(Transpose[#].jj.#-jj)&/@{u,v,gx,gy,hx,hy,link};
Print["DS-G99q cell=",N[base,10]," frame_residual=",cov,
 " lift_residual_max=",Max[Abs[Flatten[check]]]," tree_residual_max=",Max[Abs[Flatten[treeResidual]]],
 " haar_adjoint_witness=",haar];
If[cov=!=0 || Max[Abs[Flatten[check]]]=!=0 || Max[Abs[Flatten[hermitianErrors]]]=!=0 ||
 Max[Abs[Flatten[treeResidual]]]=!=0 || haar=!=1,Exit[1]];
gx1=boost[2,Exp[z]]; gy1=boost[3,Exp[z]];
p0=gx1.gy1.boost[2,Exp[-z]].boost[3,Exp[-z]];
pInv=eta.Transpose[p0].eta;
zeroth=Map[SeriesCoefficient[#,{z,0,0}]&,(p0-pInv)/(2z^2),{2}];
ex=D[gx1,z]/.z->0; ey=D[gy1,z]/.z->0;
limitResidual=FullSimplify[zeroth-(ex.ey-ey.ex)];
Print["DS-G99r continuum_curvature_residual=",Max[Abs[Flatten[limitResidual]]]];
If[Max[Abs[Flatten[limitResidual]]]=!=0,Exit[2]];
Exit[0];
