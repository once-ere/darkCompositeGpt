(* Run from research/dark_spinor in Terminal:
   kernel=/Applications/Wolfram.app/Contents/MacOS/WolframKernel
   "$kernel" -noprompt -script code/wolfram/auxiliary_cartan_branches.wl
   Compare stdout with results/auxiliary_cartan_branches_wolfram.txt. *)
(* DS-G94: exact stationary equations for the isotropic-curvature
   auxiliary potential in 16 independent real f components. *)
f=Array[ff,{4,4}]; vars=Flatten[f];
(* Use the isotropic curvature coefficient a and retain all sixteen
   independent auxiliary matrix entries when differentiating the action. *)
action=2 a (Tr[f]^2-Tr[f.f])+24 Det[f];
grad=Table[D[action,x],{x,vars}];
hess=Table[D[action,x,y],{x,vars},{y,vars}];
diag=DiagonalMatrix[{1,1,-1,-1}];
rules=Thread[vars->Flatten[diag]];
expected=Flatten[DiagonalMatrix[{-4 a t + 24 t^3,-4 a t + 24 t^3,4 a t - 24 t^3,4 a t - 24 t^3}]];
If[!TrueQ[Simplify[(grad /. Thread[vars -> Flatten[t diag]])-expected]==ConstantArray[0,16]],Exit[1]];
If[(grad/.rules/.a->6)=!=ConstantArray[0,16],Exit[1]];
(* Evaluate the Hessian at the diagonal stationary branch. Its rank is the
   number of nonzero eigenvalues here because the Hessian is real
   symmetric. *)
curvature=hess/.rules/.a->6;
eigs=Sort[Eigenvalues[curvature]];
origin=action/.Thread[vars->ConstantArray[0,16]]/.a->6;
competing=action/.rules/.a->6;
If[origin=!=0 || competing=!=-24 || MatrixRank[curvature]=!=8,Exit[1]];
Print["DS-G94 stationary_split_branch=True normalized_action_density=",competing,
      " rank=",MatrixRank[curvature]," eigenvalues=",eigs];
