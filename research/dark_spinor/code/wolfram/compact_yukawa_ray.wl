(* Run from research/dark_spinor in Terminal:
   kernel=/Applications/Wolfram.app/Contents/MacOS/WolframKernel
   "$kernel" -noprompt -script code/wolfram/compact_yukawa_ray.wl
   Compare stdout with results/compact_yukawa_ray_wolfram.txt. *)
(* Exact Weyl contractions and fixed-ratio Jacobian. *)
(* Build the adjoint matrices from the alternating symbol. The Weyl spin
   tensor contributes the separate antisymmetric two-by-two factor. *)
g=Table[Table[-I Signature[{a,b,c}],{b,3},{c,3}],{a,3}];
ys=KroneckerProduct[{{0,1},{-1,0}},#]& /@ g;
dag[x_]:=ConjugateTranspose[x];
If[Table[Tr[dag[ys[[a]]].ys[[b]]],{a,3},{b,3}]=!=4 IdentityMatrix[3],Exit[1]];
(* The Yukawa sandwich contracts a sum over all scalar components. Check
   its output as a matrix identity before using the reduced beta
   equations. *)
If[Table[Sum[ys[[b]].dag[ys[[a]]].ys[[b]],{b,3}],{a,3}]=!=ys,Exit[1]];
If[Table[Tr[MatrixPower[dag[a].a,2]],{a,ys}]=!={4,4,4},Exit[1]];
Do[
 b=(21-8 n)/3;
 q={2 z((4+4n)z+b-12),22 r^2+(2b-24+16 n z)r+12-16n z^2};
 zs=(12-b)/(4+4n);
 roots=r/.Solve[(q[[2]]/.z->zs)==0,r,Reals];
 rs=SelectFirst[roots,#>0&];
 matrix={{D[q[[1]],z],D[q[[1]],r]},{D[q[[2]],z],D[q[[2]],r]}}/.{z->zs,r->rs};
 eig=Eigenvalues[matrix];
 If[!And@@Thread[eig>0],Exit[1]];
 Print["DS-G83 adjoints=",n," z=",N[zs,22]," r=",N[rs,22]];
 Print["DS-G84 adjoints=",n," positive_ratio_flow_slopes=",N[eig,22]," mass_split_over_mz=",N[Sqrt[zs],22]];
,{n,1,2}];
