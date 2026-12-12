(* DS-B98d. Independent continuum target at transfers zero and three,
   and exact finite-mode Hessian of the invariant counterterms. *)
m2=1/4; a=1/20; b=1/50; lam=32;
d[s_]:=(Sqrt[1+4m2/s] 2 ArcSinh[Sqrt[s/(4m2)]]-2)/(8Pi^2);
f[1,s_]:=a+b s-(s+4m2)d[s];
f[2,s_]:=s(b-d[s]);
poles=Table[s/.FindRoot[f[j,s],{s,SetPrecision[7,45]},WorkingPrecision->45],{j,2}];
res=Table[1/(D[f[j,s],s]/.s->poles[[j]]),{j,2}];
target0={1/(1/a+res[[1]]/poles[[1]]),0};
target3=Table[1/(1/f[j,3]-res[[j]]/(3-poles[[j]])),{j,2}];
Print["Targets at zero and three: ", N[{target0,target3},16]];
pv[s_]:=NIntegrate[Log[1+lam^4/((m2+x(1-x)s)(m2+x(1-x)s+2lam^2))],
 {x,0,1},WorkingPrecision->30]/(16Pi^2);
base0={8m2 pv[0],0}; base3={2(3+4m2)pv[3],6pv[3]};
zc=target3[[2]]-base3[[2]];
rr={target0[[1]]-base0[[1]],target3[[1]]-base3[[1]]-zc};

(* Check the exact directional Hessian symbolically with the two
   independent kernel eigenvalues in a three-site Fourier basis. *)
pr=ConstantArray[1/3,{3,3}]; per=IdentityMatrix[3]-pr;
z=zk per; r=r0 pr+r1 per;
u={7/10,-1/10,2/10}; v={-3/10,4/10,-2/10};
sigma=ConstantArray[1/2,3]+t u; pi=t v;
chi=sigma^2+pi^2-ConstantArray[m2,3];
act=(sigma.z.sigma+pi.z.pi)/2+chi.r.chi/(8m2);
h=D[act,{t,2}]/.t->0;
direct=FullSimplify[h-u.(z+r).u-v.z.v];
If[direct=!=0,Exit[1]];
rot=(3 sigma-4 pi)/5; rotp=(4 sigma+3 pi)/5;
rotchi=rot^2+rotp^2-ConstantArray[m2,3];
rotact=(rot.z.rot+rotp.z.rotp)/2+rotchi.r.rotchi/(8m2);
If[Expand[rotact-act]=!=0,Exit[2]];
total=h+u.(base0[[1]]pr+base3[[1]]per).u+v.(base0[[2]]pr+base3[[2]]per).v;
Print["Directional Hessian: ", N[total/.{zk->zc,r0->rr[[1]],r1->rr[[2]]},16],
 " exact symmetry and Hessian residuals: ",{Expand[rotact-act],direct}];
