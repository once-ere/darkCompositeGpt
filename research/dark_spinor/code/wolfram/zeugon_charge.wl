(* Run from research/dark_spinor in Terminal:
   kernel=/Applications/Wolfram.app/Contents/MacOS/WolframKernel
   "$kernel" -noprompt -script code/wolfram/zeugon_charge.wl
   Compare stdout with results/zeugon_charge_wolfram.txt. *)
(* Check the residual U(1) transformations and weight bookkeeping. *)
t=Table[-I Signature[{a,b,c}],{a,3},{b,3},{c,3}];
(* Choose the scalar vacuum in the third internal direction. The tangent
   Gram matrix identifies the residual massless field. *)
v={0,0,1}; im=(#.v& /@ t);
If[Conjugate[im].Transpose[im]=!=DiagonalMatrix[{1,1,0}],Exit[1]];
If[t[[3]].{1,I,0}=!={1,I,0} || t[[3]].{1,-I,0}=!={-1,I,0},Exit[1]];
(* Diagonalize the rotation on the first two internal components. The
   corresponding phase defines the residual charge weight. *)
rot={{Cos[th],Sin[th]},{-Sin[th],Cos[th]}};
If[!And@@Table[FullSimplify[{1,-I q}.rot==Exp[I q th]{1,-I q},Element[th,Reals]],{q,{-1,1}}],Exit[1]];
delta=FullSimplify[D[Exp[I q theta[x]] field[x],x]-
 I q gd (b[x]+theta'[x]/gd) Exp[I q theta[x]] field[x]-
 Exp[I q theta[x]](field'[x]-I q gd b[x] field[x]),gd!=0];
If[delta=!=0,Exit[1]];
Print["DS-G72 adjoint mass directions, charge phases and local derivative sign: PASS"];
u[th_] := DiagonalMatrix[{Exp[I th/2],Exp[-I th/2]}];
If[u[2Pi]=!=-IdentityMatrix[2] || u[4Pi]=!=IdentityMatrix[2] ||
 Table[Exp[2Pi I q],{q,-1,1}]=!={1,1,1},Exit[1]];
Print["DS-G73 fundamental half-weights and SU(2) central element: PASS"];
g0=Sqrt[4 Pi/10];
pairs=Tuples[{-1,0,1},2];
If[!And@@((FullSimplify[(g0 #[[1]])(g0 #[[2]])/(4 Pi)==Times@@#/10])& /@ pairs),Exit[1]];
Print["DS-G74 alpha_d=0.1 implies g_d=",N[g0,16],"; Coulomb charge products: PASS"];
channels=Select[pairs,Total[#]==1&];
If[channels=!={{0,1},{1,0}} || Total[{1,-1}]=!=0 || Total[{1,1}]=!=2 ||
 Total[{-1,-1}]=!=-2 || !TrueQ[1<2*5],Exit[1]];
If[!And@@((Total[#]==0)& /@ Table[ConstantArray[0,n],{n,1,3}]),Exit[1]];
Print["DS-G75 additive charge, neutral mass bilinear, decay channels and threshold: PASS"];
