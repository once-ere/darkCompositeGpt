(* Independent metric variation formula evaluated from the FLRW connection. *)
coord={t,x,y,z};
g=DiagonalMatrix[{1,-a[t]^2,-a[t]^2,-a[t]^2}];
inv=Inverse[g];
connection=Simplify[Table[Sum[inv[[i,l]] (D[g[[l,k]],coord[[j]]]+D[g[[l,j]],coord[[k]]]-
    D[g[[j,k]],coord[[l]]])/2,{l,4}],{i,4},{j,4},{k,4}]];
ricci=Simplify[Table[Sum[D[connection[[k,i,j]],coord[[k]]]-D[connection[[k,i,k]],coord[[j]]]+
    Sum[connection[[k,k,l]] connection[[l,i,j]]-connection[[k,j,l]] connection[[l,i,k]],{l,4}],
    {k,4}],{i,4},{j,4}]];
r=Simplify[Tr[inv.ricci]];
ein=ricci-g r/2;
hess=Table[D[co[t],coord[[i]],coord[[j]]]-
    Sum[connection[[k,i,j]] D[co[t],coord[[k]]],{k,4}],{i,4},{j,4}];
stress[q_] := Simplify[(vo[t]+q)g+2 co[t] ein+2 (g Tr[inv.hess]-hess)];
tensor=stress[0];
rho=tensor[[1,1]];
p=Simplify[tensor[[2,2]]/a[t]^2];
identity=FullSimplify[D[rho,t]+3 a'[t]/a[t](rho+p)-(vo'[t]-r co'[t])];
If[identity=!=0 || FullSimplify[stress[offset]-tensor-offset g]=!=ConstantArray[0,{4,4}],Exit[1]];
Print["DS-G82 FLRW stress Ward identity and independent constant vacuum shift: PASS"];
