(* Run from research/dark_spinor in Terminal:
   kernel=/Applications/Wolfram.app/Contents/MacOS/WolframKernel
   "$kernel" -noprompt -script code/wolfram/residual_lorentz_kinetic.wl
   Compare stdout with results/residual_lorentz_kinetic_wolfram.txt. *)
(* Residual Lorentz representation and invariant kinetic forms. *)
check[id_,ok_,desc_] := If[TrueQ[ok],Print[id<>" "<>desc<>": PASS"],
  Print[id<>" "<>desc<>": FAIL"];Exit[1]];
same[a_,b_] := AllTrue[Flatten[Together[a-b]], #===0&];
one=IdentityMatrix[2]; zz=0 one;
p=Prepend[PauliMatrix /@ Range[3],one];
sgn={1,-1,-1,-1};
(* The signature sets the quadratic invariant and the raising and lowering
   signs for the component checks. *)
eta=DiagonalMatrix[sgn];
block[a_,b_,c_,d_] := ArrayFlatten[{{a,b},{c,d}}];
s={{a,b},{c,(1+b c)/a}};
sh={{aa,cc},{bb,(1+bb cc)/aa}};
(* Use the two Weyl blocks of the Lorentz spin transformation. Apply it to
   the separate vector and complementary representations. *)
lift=block[s,zz,zz,Inverse[sh]];
li=block[Inverse[s],zz,zz,sh];
xx=Sum[v[j] p[[j]],{j,4}]; yy=s.xx.sh;
up[m_] := block[zz,I m,zz,zz];
down[m_] := block[zz,zz,I m,zz];
adj[m_] := {{m[[2,2]],-m[[1,2]]},{-m[[2,1]],m[[1,1]]}};
grade=block[one,zz,zz,-one];
check["DS-G17",same[lift.up[xx].li,up[yy]] &&
  same[lift.down[adj[xx]].li,down[adj[yy]]] && same[lift.grade.li,grade],
  "both off-diagonal complements transform as real Lorentz vectors; the grading is scalar"];

gens=Join[Rest[p],-I Rest[p]];
vectorMaps=Table[Table[Tr[p[[j]].(t.p[[k]]+p[[k]].ConjugateTranspose[t])]/2,
  {j,4},{k,4}],{t,gens}];
augment[r_] := ArrayFlatten[{{{{0}},ConstantArray[0,{1,4}],ConstantArray[0,{1,4}]},
  {ConstantArray[0,{4,1}],r,0 r},{ConstantArray[0,{4,1}],0 r,r}}];
acts=augment /@ vectorMaps;
gram=Table[gg[Min[i,j],Max[i,j]],{i,9},{j,9}];
vars=DeleteDuplicates[Flatten[gram]];
constraints=Flatten[(Transpose[#].gram+gram.#)& /@ acts];
matrix=Table[Coefficient[component, variable],{component,constraints},{variable,vars}];
norm=ArrayFlatten[{{{{z}},ConstantArray[0,{1,4}],ConstantArray[0,{1,4}]},
  {ConstantArray[0,{4,1}],k11 eta,k12 eta},{ConstantArray[0,{4,1}],k12 eta,k22 eta}}];
check["DS-G18",Length[vars]-MatrixRank[matrix]===4 &&
  And@@(same[Transpose[#].norm+norm.#,0 norm]& /@ acts) &&
  norm[[2,6]]===k12 && norm[[3,7]]===-k12,
  "residual invariant symmetric forms are the singlet norm plus a two-copy Gram matrix times Minkowski metric"];
