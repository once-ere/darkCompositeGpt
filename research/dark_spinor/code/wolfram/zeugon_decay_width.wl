(* Run from research/dark_spinor in Terminal:
   kernel=/Applications/Wolfram.app/Contents/MacOS/WolframKernel
   "$kernel" -noprompt -script code/wolfram/zeugon_decay_width.wl
   Compare stdout with results/zeugon_decay_width_wolfram.txt. *)
(* Compact spin-one ladder vertices and vector current trace. *)
check[id_,ok_,desc_] := If[TrueQ[ok],Print[id<>" "<>desc<>": PASS"],
  Print[id<>" "<>desc<>": FAIL"];Exit[1]];
g[a_] := Table[-I Signature[{a,b,c}],{b,3},{c,3}];
up=g[1]+I g[2];
(* Normalize the adjoint charge eigenvectors and contract the raising
   operator between adjacent weights. *)
modes={{1,-I,0}/Sqrt[2],{0,0,1},{1,I,0}/Sqrt[2]};
check["DS-G29",g[3].Transpose[modes]===Transpose[modes].DiagonalMatrix[{-1,0,1}] &&
  FullSimplify[(Conjugate[#].#& /@ (up.#& /@ modes))]==={2,2,0},
  "two adjacent adjoint charges have vector vertex magnitude g_d"];
one=IdentityMatrix[2];zz=0 one;
block[a_,b_,c_,d_] := ArrayFlatten[{{a,b},{c,d}}];
(* Form the Dirac gamma matrices for the vector-current trace and apply
   equal daughter masses in the threshold factor. *)
g0=block[zz,one,one,zz];
gs=(block[zz,#,-#,zz]& /@ (PauliMatrix /@ Range[3]));
u=ee g0-pp gs[[3]]+mm IdentityMatrix[4];
v=ee g0+pp gs[[3]]-mm IdentityMatrix[4];
total=Expand[Expand[Total[Tr[u.#.v.#]& /@ gs]] /. pp^2->ee^2-mm^2];
x=3/10;
w=2 (1/10)/3 (1+2 x^2) Sqrt[1-4 x^2];
check["DS-G30",Expand[total-4 ((2 ee)^2+2 mm^2)]===0 && w===118/1875 && 1-4 5^2<0,
  "one-adjoint tree width at m_d/m_Z=0.3: 0.062933333333; closed at 5"];
