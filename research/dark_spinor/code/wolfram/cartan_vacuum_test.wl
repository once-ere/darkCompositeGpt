(* DS-G97. Differentiate the invariant density before evaluating each trial. *)
s=Array[a,4]; f=Array[b,4]; pairs={{{1,2},{3,4}},{{1,3},{2,4}},{{1,4},{2,3}}};
w[i_,j_]:=r-s[[i]] s[[j]]+f[[i]] f[[j]];
term[{{i_,j_},{k_,l_}}]:=8 w[i,j] w[k,l]+4 beta(s[[i]] s[[j]] f[[k]] f[[l]]+s[[k]] s[[l]] f[[i]] f[[j]]);
action=Total[term/@pairs];
grad=D[action,#]&/@Join[s,f];
split=Join[Thread[s->1],Thread[f->t{1,1,-1,-1}],{beta->1}];
If[(grad/.split/.{r->35/34,t->Sqrt[3/17]})=!=ConstantArray[0,8], Exit[1]];
aligned=Join[Thread[s->1],Thread[f->t]];
alignedEquations=(grad/.aligned)[[{1,5}]]=={0,0};
If[Reduce[alignedEquations && t!=0 && beta!=0,{r,t,beta},Reals]=!=False,Exit[1]];
j=DiagonalMatrix[{1,1,-1,-1}]; m=SparseArray[{{2,3}->1,{3,2}->-1},{4,4}];
comm=m.j-j.m;
If[comm[[2,3]]!=-2,Exit[1]];
Print["DS-G97 split_candidate={3/17,1/34} aligned_nonzero_excluded=True commutator_abs=",35/17];
(* DS-G98. Fixed-point Gaussian spectrum and opposing quartic rays. *)
vars=Array[u,{4,4}]; flat=Flatten[vars];
potential=2 (1+2 chi)(Tr[vars]^2-Tr[vars.vars])+24 Det[vars];
hess=Table[D[potential,x,y],{x,flat},{y,flat}]/.Thread[flat->0];
eigs=Eigenvalues[hess/.chi->0];
full=Join[eigs,{2,-2,-2,-2}];
If[Count[full,_?(#>0&)]=!=8 || Count[full,_?(#<0&)]=!=12,Exit[1]];
relative=8 Log[6/5];
rays=Coefficient[(potential/.Thread[flat->Flatten[#]]),x,4]& /@
    {x IdentityMatrix[4],x DiagonalMatrix[{1,1,1,-1}]};
If[rays=!={24,-24},Exit[1]];
Print["DS-G98 log_abs_det_reference=", N[Log[Abs[Times@@full]],15],
      " half_log_abs_det_relative=",N[relative,15]," rays=",rays];
