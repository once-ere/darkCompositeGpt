(* DS-B98b. Exact evaluation of the three prepared integrands with
   gamma matrices and transfer Taylor polynomials. *)
id=IdentityMatrix[2]; zz=ConstantArray[0,{2,2}]; unit=IdentityMatrix[4];
g=I Join[Table[With[{v=PauliMatrix[j]},ArrayFlatten[{{zz,-I v},{I v,zz}}]],{j,3}],
 {ArrayFlatten[{{zz,id},{id,zz}}]}];
five=Dot@@g; v=g[[1]]; m=1/2;
slash[p_]:=Sum[p[[i]]g[[i]],{i,4}];
line[p_]:=(m unit-slash[p])/(m^2+p.p);
jet[s_,p_]:=With[{q=slash[p]},{s,-s.q.s,s.q.s.q.s}];
jmul[a_,b_]:=Table[Sum[a[[k]].b[[j+1-k]],{k,1,j}],{j,1,3}];
map[1,k_,x_]:=x;
map[2,k_,x_]:=-five.x.five;
map[3,k_,x_]:=Sum[g[[j]].x.g[[j]],{j,4}]-slash[k].x.slash[k]/(k.k);
l={3/10,-1/5,1/10,3/20}; h={1/2,-1/5,2/5,3/10}; q={4/5,2/5,1/10,-3/10};

prepared[r_,ch_,t_,dir_]:=Module[{k,p,pp,pm,sp,sm,lp,lm,z,sigp,sigm,dp,dm,w,u,xw,
 vertex,linep,linem,w0,u0},
 k=r h; p=l+k; pp=p+t q/2; pm=p-t q/2; z=line[-k];
 sp=jet[line[pp],dir/2]; sm=jet[line[pm],-dir/2];
 lp=jet[line[pp-k],dir/2]; lm=jet[line[pm-k],-dir/2];
 sigp=((-map[ch,k,#])& /@ (lp+{z.slash[pp].z-z,z.slash[dir/2].z,0 unit}));
 sigm=((-map[ch,k,#])& /@ (lm+{z.slash[pm].z-z,z.slash[-dir/2].z,0 unit}));
 dp=-jmul[jmul[sp,sigp],sp]; dm=-jmul[jmul[sm,sigm],sm];
 linep=jmul[(v.#.v& /@ dp),sm]; linem=jmul[(v.#.v& /@ sp),dm];
 w=jmul[(#.v& /@ lp),lm]; u=jmul[(#.v& /@ sm),sp];
 xw=map[ch,k,#]& /@ w; w0=z.v.z; u0=line[k].v.line[k];
 vertex=jmul[xw,u]-(map[ch,k,w0].#& /@ u);
 Table[Tr /@ {linep[[j]]+linem[[j]],vertex[[j]],vertex[[j]]-xw[[j]].u0},{j,3}]
];
Do[
 result=512^2 (First[prepared[512,j,1,{0,0,0,0}]]-Total[prepared[512,j,0,q]]);
 Print["Channel ",j," r=512 line, single and double: ",N[result,16]],
 {j,3}
];

(* Independent pointwise Ward check before multiplying by the spectrum. *)
k=h; pp=l+k+q/2; pm=l+k-q/2; z=line[-k]; sp=line[pp]; sm=line[pm];
Do[
 cp=-map[j,k,line[pp-k]-z+z.slash[pp].z];
 cm=-map[j,k,line[pm-k]-z+z.slash[pm].z];
 dp=-sp.cp.sp; dm=-sm.cm.sm;
 vv=map[j,k,line[pp-k].slash[q].line[pm-k]-z.slash[q].z];
 dif=dp.slash[q].sm+sp.slash[q].dm+sp.vv.sm-dm+dp;
 If[dif=!=ConstantArray[0,{4,4}],Exit[1]];
 Print["Channel ",j," exact Ward residual: ",Max[Abs[Flatten[dif]]]],
 {j,3}
];

(* The hard limit simplifies to two homogeneous free lines with the
   exact low-momentum Taylor remainder at the other vertex. *)
low=line[l+q/2].v.line[l-q/2]-Total[jmul[(#.v& /@ jet[line[l],q/2]),jet[line[l],-q/2]]];
hard=-slash[h]/(h.h);
coef=Table[Tr[map[j,h,low].hard.v.hard],{j,3}];
mass={69.3992924838465,103.6583870382396,172.8910931804929};
Print["Hard-limit coefficients and weighted sum: ",{N[coef,16],coef.mass/(h.h)}];
