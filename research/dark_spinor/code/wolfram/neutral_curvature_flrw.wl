(* Run from research/dark_spinor in Terminal:
   kernel=/Applications/Wolfram.app/Contents/MacOS/WolframKernel
   "$kernel" -noprompt -script code/wolfram/neutral_curvature_flrw.wl
   Compare stdout with results/neutral_curvature_flrw_wolfram.txt. *)
(* Independent metric variation formula evaluated from the FLRW connection. *)
coord={t,x,y,z};
(* Use proper time and the spatially flat homogeneous metric. Compute its
   connection and Ricci tensor before forming the stress. *)
g=DiagonalMatrix[{1,-a[t]^2,-a[t]^2,-a[t]^2}];
inv=Inverse[g];
connection=Simplify[Table[Sum[inv[[i,l]] (D[g[[l,k]],coord[[j]]]+D[g[[l,j]],coord[[k]]]-
    D[g[[j,k]],coord[[l]]])/2,{l,4}],{i,4},{j,4},{k,4}]];
ricci=Simplify[Table[Sum[D[connection[[k,i,j]],coord[[k]]]-D[connection[[k,i,k]],coord[[j]]]+
    Sum[connection[[k,k,l]] connection[[l,i,j]]-connection[[k,j,l]] connection[[l,i,k]],{l,4}],
    {k,4}],{i,4},{j,4}]];
r=Simplify[Tr[inv.ricci]];
ein=ricci-g r/2;
(* For the time-dependent curvature coefficient use the full covariant
   second derivative, including the connection acting on the first
   derivative. *)
hess=Table[D[co[t],coord[[i]],coord[[j]]]-
    Sum[connection[[k,i,j]] D[co[t],coord[[k]]],{k,4}],{i,4},{j,4}];
stress[q_] := Simplify[(vo[t]+q)g+2 co[t] ein+2 (g Tr[inv.hess]-hess)];
tensor=stress[0];
rho=tensor[[1,1]];
p=Simplify[tensor[[2,2]]/a[t]^2];
identity=FullSimplify[D[rho,t]+3 a'[t]/a[t](rho+p)-(vo'[t]-r co'[t])];
If[identity=!=0 || FullSimplify[stress[offset]-tensor-offset g]=!=ConstantArray[0,{4,4}],Exit[1]];
Print["DS-G82 FLRW stress Ward identity and independent constant vacuum shift: PASS"];
