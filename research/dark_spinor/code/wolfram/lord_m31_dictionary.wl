(* Run from research/dark_spinor in Terminal:
   kernel=/Applications/Wolfram.app/Contents/MacOS/WolframKernel
   "$kernel" -noprompt -script code/wolfram/lord_m31_dictionary.wl
   Compare stdout with results/lord_m31_dictionary_wolfram.txt. *)
(* Generic complex determinant-one chart for the Lord–M31 dictionary. *)
eq[x_,y_] := AllTrue[Flatten[Together[x-y]], # === 0&];
check[id_,ok_,desc_] := If[TrueQ[ok],Print[id<>" "<>desc<>": PASS"],
  Print[id<>" "<>desc<>": FAIL"];Exit[1]];
one=IdentityMatrix[2];zz=0 one;
p=Prepend[PauliMatrix /@ Range[3],one];
eps=I p[[3]];
signs={1,-1,-1,-1};
adj[m_] := -eps.Transpose[m].eps;
block[a_,b_,c_,d_] := ArrayFlatten[{{a,b},{c,d}}];
gam[m_] := block[zz,m,adj[m],zz];
swap=gam[one];
(* Use a determinant-one chart with the lower-right entry fixed by the
   determinant condition. The independent barred chart lets the algebra be
   checked without machine conjugation. *)
s={{a,b},{c,(1+b c)/a}};
sh={{aa,cc},{bb,(1+bb cc)/aa}};
d=block[s,zz,zz,adj[sh]];
ll=block[adj[sh],zz,zz,s];
lli=block[sh,zz,zz,adj[s]];
g5=I (Dot@@(gam /@ p));
charge=I gam[p[[3]]].swap;
x=Sum[xx[j] p[[j]],{j,4}];
y=s.x.sh;
(* Extract the components of a Hermitian vector matrix with Pauli traces
   and apply the same Lorentz signs in the slashed form. *)
gammaLL[m_] := Sum[signs[[j]] Tr[p[[j]].m] gam[p[[j]]]/2,{j,4}];
check["L-S08",eq[swap.d.swap,ll] && eq[swap.gam[x].swap,gammaLL[x]] &&
  eq[ll.gammaLL[x].lli,gammaLL[y]] &&
  eq[g5,DiagonalMatrix[{-1,-1,1,1}]] && eq[swap.g5.swap,-g5] && eq[swap.charge.swap,-charge] &&
  eq[swap.charge.g5.swap,charge.g5],
  "M31 block permutation, Lorentz covariance and singlet congruence"];

bf=Array[bf0,{2,2}];
v=Array[v0,{2,2}];
encode[m_] := Inverse[eps].Transpose[m];
check["L-S09",eq[encode[v.bf.adj[s]],s.encode[bf].Transpose[v]] &&
  And@@(eq[(-one).#.(-one),#]& /@ p) &&
  eq[block[-one,zz,zz,-one],-IdentityMatrix[4]],
  "super-loop Weyl action agrees with right-handed block and compact adjoint center acts trivially"];
