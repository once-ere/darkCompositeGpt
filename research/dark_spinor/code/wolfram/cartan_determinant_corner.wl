(* DS-G97a. From research/dark_spinor run the next two lines in Terminal.
   kernel=/Applications/Wolfram.app/Contents/MacOS/WolframKernel
   "$kernel" -noprompt -script code/wolfram/cartan_determinant_corner.wl
   Compare standard output with results/cartan_determinant_corner_wolfram.txt. *)
(* DS-G97a: confirm the determinant-only soft channels and exact integral. *)
(* When the mixed quadratic term cancels, C is proportional to the adjugate
   alone. With B=diag(1,1,z), two mixed coefficients are proportional to z
   and the third stays finite. *)
diag=DiagonalMatrix[{1,1,z}];
adj=DiagonalMatrix[{z,z,1}];
If[Expand[diag.adj-Det[diag] IdentityMatrix[3]]=!=ConstantArray[0,{3,3}],Exit[1]];
(* After integrating the auxiliary Gaussian variables, the remaining
   variable d has a Gaussian envelope and the two soft factors yield d^2+4
   eps^2. Take eps to zero from above only after multiplying by eps. *)
answer=Integrate[Exp[-d^2/(4eps)]/(d^2+4eps^2),{d,-Infinity,Infinity},
 Assumptions->eps>0];
scaled=FullSimplify[eps answer/(2 Sqrt[Pi]),eps>0];
expected=Sqrt[Pi] Exp[eps] Erfc[Sqrt[eps]]/4;
If[FullSimplify[scaled-expected,eps>0]=!=0,Exit[2]];
limit=Limit[scaled,eps->0,Direction->"FromAbove"];
Print["DS-G97a exact_scaled_integral=",scaled," limit=",limit,
 " sample_1e_minus_8=",N[scaled/.eps->1/10^8,14]];
If[limit=!=Sqrt[Pi]/4,Exit[3]];
Exit[0];
