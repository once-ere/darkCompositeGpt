(* Exact occupation counting and first excitation of the fully paired system. *)
check[id_,ok_,desc_] := If[TrueQ[ok],Print[id<>" "<>desc<>": PASS"],
  Print[id<>" "<>desc<>": FAIL"];Exit[1]];
move[state_,a_,b_] := If[!MemberQ[state,b],Null,
  With[{left=DeleteCases[state,b]},If[MemberQ[left,a],Null,Sort[Append[left,a]]]]];
basis[m_,n_] := Subsets[Range[m],{n}];
density[m_,n_] := Module[{states=basis[m,n]},
  Table[Count[(move[#,a,b]& /@ states),_List]/Length[states],{a,m},{b,m}]];
check["DS-B24", Sort[Eigenvalues[density[4,2]]]==={1/6,1/6,1/6,3/2} &&
  And@@Flatten[Table[With[{rho=density[m,n]},
    rho[[1,1]]===n/m && rho[[1,2]]===n (m-n)/(m (m-1)) &&
    Total[rho[[1]]]===n (m-n+1)/m],{m,2,8},{n,1,m-1}]],
  "exact pair density: M=4 N=2 gives eigenvalues 3/2 and 1/6 (multiplicity 3)"];
states=basis[4,2];
p=Table[Sum[Boole[move[state,a,b]===target],{a,4},{b,4}],{target,states},{state,states}];
check["DS-B25", Sort[Eigenvalues[-p/4]]==={-3/2,-1/2,-1/2,-1/2,0,0},
  "exact fully paired H/g spectrum: -3/2 (1), -1/2 (3), 0 (2); first gap g"];
