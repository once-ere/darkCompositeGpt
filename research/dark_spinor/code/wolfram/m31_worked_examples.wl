(* Run from research/dark_spinor in Terminal:
   kernel=/Applications/Wolfram.app/Contents/MacOS/WolframKernel
   "$kernel" -noprompt -script code/wolfram/m31_worked_examples.wl
   Compare stdout with results/m31_worked_examples_wolfram.txt. *)
(* Independent finite examples for M31 and its contextual loop. *)
check[id_,ok_,desc_] := If[TrueQ[ok],Print[id<>" "<>desc<>": PASS"],
  Print[id<>" "<>desc<>": FAIL"];Exit[1]];
p=PauliMatrix /@ Range[3];
one=IdentityMatrix[2];zz=0 one;
triples={{1,2,3},{1,4,5},{2,4,6},{3,4,7},{1,7,6},{2,5,7},{3,6,5}};
(* Represent an octonion unit product by a sign and a basis index.
   Populate the multiplication table from the oriented triples. *)
prod=ConstantArray[{0,0},{8,8}];
Do[prod[[1,j+1]]={1,j};prod[[j+1,1]]={1,j},{j,0,7}];
Do[prod[[j+1,j+1]]={-1,0},{j,1,7}];
Do[Do[{a,b,c}=RotateLeft[t,k];prod[[a+1,b+1]]={1,c};
  prod[[b+1,a+1]]={-1,c},{k,0,2}],{t,triples}];
mul[{s_,a_},{w_,b_}] := {s w,1} prod[[a+1,b+1]];
unit[k_] := {1,k};
check["DS-G22",mul[mul[unit[1],unit[2]],unit[4]]==={1,7} &&
  mul[unit[1],mul[unit[2],unit[4]]]==={-1,7} &&
  And@@Flatten[Table[With[{x=unit[a],y=unit[b],z=unit[c]},
    mul[mul[z,x],mul[y,z]]===mul[mul[z,mul[x,y]],z]],{a,0,7},{b,0,7},{c,0,7}]] &&
  (5/4)^2+(3 I/4)^2===1,
  "explicit nonassociativity, Moufang identity on unit basis, and complex unit-norm example"];

eps=I p[[2]];
quat=Prepend[-I p,one];
images=((-eps.Transpose[#])& /@ quat);
images=Join[images,I images];
(* Split complex two-by-two matrices into real and imaginary components to
   count the real dimensions of the image. *)
independent=Table[Join[Re[Flatten[im]],Im[Flatten[im]]],{im,images}];
s=DiagonalMatrix[{2,1/2}];
lift=ArrayFlatten[{{Inverse[s],zz},{zz,s}}];
u=eps;
check["DS-G23",MatrixRank[independent]===8 &&
  images[[1]]===-eps && images[[3]]===one &&
  And@@(((-one).#===-#)& /@ images) &&
  lift.{1,0,1,0}==={1/2,0,2,0} && u.{1,0}==={0,-1} &&
  u.p[[3]].ConjugateTranspose[u]===-p[[3]],
  "eight real Weyl-coordinate directions, finite spinor boost, and doublet/triplet rotations"];

(* Form the internal and spin factors separately before testing transpose
   symmetry of the combined pair bilinears. *)
sing=ArrayFlatten[{{-eps,zz},{zz,-eps}}];
tri=KroneckerProduct[sing,eps.p[[1]]];
scalar=KroneckerProduct[sing,eps];
spin={0,1,-1,0};
check["DS-G24",Transpose[tri]===-tri && Transpose[scalar]===scalar &&
  tri[[1,3]]-tri[[3,1]]===-2 &&
  And@@((((KroneckerProduct[#,one]+KroneckerProduct[one,#]).spin)==={0,0,0,0})& /@ p),
  "explicit isovector Grassmann pair, vanishing internal singlet contraction, and spin-zero two-spin state"];
