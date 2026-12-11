(* DS-G99v. From research/dark_spinor run the next two lines in Terminal.
   kernel=/Applications/Wolfram.app/Contents/MacOS/WolframKernel
   "$kernel" -noprompt -script code/wolfram/cartan_rank_cycle.wl
   Compare standard output with results/cartan_rank_cycle_wolfram.txt. *)
(* Exact full auxiliary-block identities and real-cycle logarithm. *)
ClearAll["Global`*"];
(* Write the four-by-four auxiliary matrix in blocks B,u,v,t. The adjugate
   is the transpose of the cofactor matrix and is polynomial even at
   singular B. *)
b=Array[bb,{3,3}]; uv=Array[u,3]; vv=Array[v,3];
adj[m_] := Transpose[Table[(-1)^(i+j) Det[Delete[Transpose[Delete[m,i]],j]],
 {i,3},{j,3}]];
(* Build the final row explicitly to avoid array-flatten column conventions. *)
f=Join[Table[Append[b[[i]],uv[[i]]],{i,3}],{Append[vv,tt]}];
c=4 af IdentityMatrix[3]+24 adj[b];
d=4 af Tr[b]+24 Det[b];
bulk=2 af(Tr[b]^2-Tr[b.b]);
original=2 af (Tr[f]^2-Tr[f.f])+24 Det[f];
identity=Expand[original-bulk-tt d+vv.c.uv];
(* Test the determinant identity in the normalized mixed block C=I+adj(B)
   with symbolic entries of B. *)
normalized=IdentityMatrix[3]+adj[b];
detIdentity=Expand[Det[normalized]-1-Tr[adj[b]]-Det[b](Tr[b]+Det[b])];
If[identity=!=0 || detIdentity=!=0,Exit[1]];
(* At the diagonal witness the rank counts linearly independent columns.
   Differentiate g and det(C) along x and z at fixed y to check whether
   they give local coordinates. *)
bDiag=DiagonalMatrix[{x,y,z}];
h=Det[IdentityMatrix[3]+adj[bDiag]];
g=x+y+z+x y z;
witness={x->1,y->6/5,z->-1};
chartJac=Det[{{D[g,x],D[g,z]},{D[h,x],D[h,z]}}]/.witness;
rank=MatrixRank[(IdentityMatrix[3]+adj[bDiag])/.witness];
onConstraint=Factor[h/.z->-(x+y)/(1+x y)];
Print["DS-G99v expansion_residual=",identity," determinant_residual=",detIdentity,
 " witness_rank=",rank," witness_g=",g/.witness," chart_jacobian=",chartJac,
 " diagonal_constraint_determinant=",onConstraint];
If[chartJac=!=-22/25||rank=!=2||(g/.witness)=!=0,Exit[2]];

(* Check the product from each damped (u,v) pair by its 2x2 Gaussian determinant. *)
qmat={{eps,I alpha s/2},{I alpha s/2,eps}};
pair=FullSimplify[Pi/Sqrt[Det[qmat]],eps>0&&alpha>0&&Element[s,Reals]];
sym=FullSimplify[pair-2Pi/Sqrt[4eps^2+alpha^2 s^2],eps>0&&alpha>0&&Element[s,Reals]];
(* Integrate the factor in the one vanishing direction and extract the
   coefficient of Log[1/eps] as positive damping tends to zero. *)
soft=Integrate[1/Sqrt[4eps^2+alpha^2 s^2],{s,-rr,rr},
 Assumptions->eps>0&&alpha>0&&rr>0];
limit=FullSimplify[Limit[soft/Log[1/eps],eps->0,Direction->"FromAbove",
 Assumptions->alpha>0&&rr>0],alpha>0&&rr>0];
Print["DS-G99v gaussian_pair_residual=",sym," soft_integral=",soft," scaled_limit=",limit];
If[sym=!=0 || FullSimplify[limit-2/alpha,alpha>0]=!=0,Exit[3]];
Exit[0];
