(* Polynomial affine connection in Lord's field-slot-first convention.
   Check the differential and algebraic Bianchi identities with torsion. *)
check[id_, yes_, note_] := If[TrueQ[yes], Print[id <> " " <> note <> ": PASS"],
  Print[id <> " " <> note <> ": FAIL"]; Exit[1]];
zero[expr_] := And @@ ((Expand[#] === 0 &) /@ Flatten[expr]);
coords = {t,x,y,z};
aff = Table[(a-b) (c+1) + t(a c-b) + x(a-b c),{a,4},{b,4},{c,4}];
mat = Table[-aff[[All,k,All]],{k,4}];
comm[a_,b_] := a.b-b.a;
omega = Table[D[mat[[j]],coords[[i]]] - D[mat[[i]],coords[[j]]] +
  comm[mat[[i]],mat[[j]]],{i,4},{j,4}];
tors = aff-Transpose[aff,{2,1,3}];
nablaOperator[k_,i_,j_] := D[omega[[i,j]],coords[[k]]] + comm[mat[[k]],omega[[i,j]]];
nablaTensor[k_,i_,j_] := nablaOperator[k,i,j] - Total[Table[
  aff[[i,k,m]] omega[[m,j]] + aff[[j,k,m]] omega[[i,m]],{m,4}]];
rhsDiff[k_,i_,j_] := -Total[Table[tors[[k,i,m]] omega[[j,m]],{m,4}]];
cyclic[f_,i_,j_,k_] := f[i,j,k]+f[j,k,i]+f[k,i,j];

(* The nested operator commutator acts on a nonconstant covector. *)
cov = {1+t x,2+x^2,3+y,4+z};
op[k_,v_] := D[v,coords[[k]]] + mat[[k]].v;
bracket[i_,j_,v_] := op[i,op[j,v]]-op[j,op[i,v]];
nested[k_,i_,j_] := op[k,bracket[i,j,cov]]-bracket[i,j,op[k,cov]];
check["L-D35",
  zero[cyclic[nested,1,2,3]] &&
  zero[Table[cyclic[nablaOperator,k,i,j],{k,4},{i,4},{j,4}]] &&
  zero[Table[cyclic[nablaTensor,k,i,j]-cyclic[rhsDiff,k,i,j],{k,4},{i,4},{j,4}]] &&
  !zero[cyclic[nablaTensor,1,2,3]],
  "operator Jacobi cyclic sum gives zero; tensor Bianchi has the printed sign"];

derivativeTors[k_,i_,j_] := Table[D[tors[[i,j,out]],coords[[k]]] +
  Total[Table[aff[[m,k,out]] tors[[i,j,m]] - aff[[i,k,m]] tors[[m,j,out]] -
      aff[[j,k,m]] tors[[i,m,out]],{m,4}]],{out,4}];
rhsAlg[k_,i_,j_] := derivativeTors[k,i,j] +
  Total[Table[tors[[k,i,m]] tors[[j,m]],{m,4}]];
leftAlg[k_,i_,j_] := omega[[k,i,j]];
check["L-D36",
  zero[Table[cyclic[leftAlg,k,i,j]-cyclic[rhsAlg,k,i,j],{k,4},{i,4},{j,4}]] &&
  !zero[cyclic[leftAlg,1,2,3]+cyclic[rhsAlg,1,2,3]],
  "algebraic Bianchi has the opposite overall sign to (4-51)"];
