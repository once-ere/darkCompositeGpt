(* Run from research/dark_spinor in Terminal:
   kernel=/Applications/Wolfram.app/Contents/MacOS/WolframKernel
   "$kernel" -noprompt -script code/wolfram/lord_frame_duality.wl
   Compare stdout with results/lord_frame_duality_wolfram.txt. *)
(* Check dual connection slots and distinguish Clifford compatibility
   from a stronger ordered-product claim in Lord's prose. *)
check[id_, yes_, note_] := If[TrueQ[yes], Print[id <> " " <> note <> ": PASS"],
  Print[id <> " " <> note <> ": FAIL"]; Exit[1]];
zero[expr_] := And@@((Expand[#]===0&) /@ Flatten[{expr}]);
(* Use independent vector and covector components with an arbitrary
   connection to check the scalar product rule. *)
conn={{t,x,1,2},{-t,2,y,3},{z,0,t,x},{3,1,-2,x}};
v={1+t,2+t x,3-t^2,z};
u={y+t,3,4+t^2,3+z t};
check["L-D41",zero[(D[u,t]-u.conn).v + u.(D[v,t]+conn.v)-D[u.v,t]] &&
  !zero[u.conn.v],"upper and lower frame derivatives give the ordinary derivative of their contraction"];

i2=IdentityMatrix[2];z2=0 i2;
pauli={{{0,1},{1,0}},{{0,-I},{I,0}},{{1,0},{0,-1}}};
g=Prepend[(ArrayFlatten[{{z2,#},{-#,z2}}]& /@pauli),ArrayFlatten[{{z2,i2},{i2,z2}}]];
sig={1,-1,-1,-1};
low=Table[sig[[n]] g[[n]],{n,4}];
comm[a_,b_] := a.b-b.a;
anti[a_,b_] := a.b+b.a;
rate=comm[g[[2]],g[[3]]]/4;
spin=comm[g[[1]],g[[4]]]/4;
dg=comm[rate,#]& /@low;
(* Project the difference of the derivative of a Clifford matrix and its
   spin commutator back onto the Clifford vector basis using traces. *)
aff=Table[Tr[(dg[[b]]-comm[spin,low[[b]]]).g[[e]]]/4,{b,4},{e,4}].DiagonalMatrix[sig];
check["L-D42",zero[aff+Transpose[aff]] &&
  zero[Table[anti[dg[[b]],low[[e]]]+anti[low[[b]],dg[[e]]],{b,4},{e,4}]] &&
  !zero[dg[[1]].low[[2]]+low[[1]].dg[[2]]],
  "metric skew-symmetry holds; a stronger printed derivative-product assertion fails"];

h={{1,t,x,0},{0,1,0,z},{0,0,2,1},{0,0,0,1}};
frameCov=h.u;
frameVec=Transpose[Inverse[h]].v;
check["L-D43",zero[Inverse[h].frameCov-u] && zero[frameCov.frameVec-u.v],
  "covector projection (4-35) preserves the upper-lower pairing"];
