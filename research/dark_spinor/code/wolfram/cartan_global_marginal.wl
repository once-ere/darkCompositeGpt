(* Run from research/dark_spinor in Terminal:
   kernel=/Applications/Wolfram.app/Contents/MacOS/WolframKernel
   "$kernel" -noprompt -script code/wolfram/cartan_global_marginal.wl
   Compare stdout with results/cartan_global_marginal_wolfram.txt. *)
ClearAll["Global`*"];
eye=IdentityMatrix[3];
adj[m_] := Table[(-1)^(i+j) Det[Delete[Transpose[Delete[m,j]],i]],{i,3},{j,3}];
(* Normalize the mixed auxiliary matrix to C=I+adj(M). Use the
   determinant, trace, and trace of the adjugate to test the
   characteristic identities. *)
m=Array[x,{3,3}]; tt=Tr[m]; dd=Det[m]; cc=eye+adj[m]; ss=Tr[adj[m]];
identity=Expand[Det[cc]-(1+ss+dd(tt+dd))];
char=Expand[Det[z eye-m]-(z^3-tt z^2+ss z-dd)];
factor=Expand[z^3-tt z^2-z+tt-(z-tt)(z^2-1)];
derivative=Expand[Table[D[tt+dd,m[[j,i]]],{i,3},{j,3}]-cc];
If[identity=!=0 || char=!=0 || factor=!=0 ||
 derivative=!=ConstantArray[0,{3,3}],Exit[1]];
wedge[a_,b_] := With[{f=Flatten[a],g=Flatten[b]},
   Total[Flatten[Table[(f[[i]] g[[j]]-f[[j]] g[[i]])^2,{i,1,8},{j,i+1,9}]]]];
cases={
 DiagonalMatrix[{3,1,-1}],DiagonalMatrix[{0,1,-1}],
 {{1,1,0},{0,1,0},{0,0,-1}},{{-1,1,0},{0,-1,0},{0,0,1}},
 DiagonalMatrix[{1,1,-1}],DiagonalMatrix[{-1,-1,1}]};
(* Conjugate the representative matrices by an invertible shear to verify
   rank constraints away from diagonal coordinates. *)
shear={{1,3,1},{0,1,4},{0,0,1}};
classes=Table[
  Module[{v=shear.x.Inverse[shear]},
  {MatrixRank[eye+adj[v]],wedge[eye+adj[v],Tr[v] eye-v]}],{x,cases}];
If[classes[[All,1]]=!= {2,2,2,2,1,1} ||
 !AllTrue[classes[[1;;4,2]],Positive] || classes[[5;;6,2]]=!= {0,0},Exit[2]];
h=Array[hh,{2,2}]; adj2[p_] := Tr[p] IdentityMatrix[2]-p;
chart[s_] := Module[{p=s IdentityMatrix[2]+t h,w,soft},
 w=-Tr[p]/(1+Det[p]); soft=IdentityMatrix[2]+w adj2[p];
 Det[D[Flatten[FullSimplify[D[soft,t]/.t->0]],{Flatten[h]}]]];
chartDets=chart /@ {1,-1};
If[chartDets=!= {-1,-1},Exit[3]];
Print["DS-G99y determinant=",identity," char=",char," factor=",factor,
 " chart_dets=",chartDets," rank_and_wedge2=",classes];
(* DS-G99z: direct soft integral and non-isometric boost. *)
(* Take the finite part of the same positive-damping integral after
   rescaling the damping profile. The boost check tests the Lorentz metric
   and Euclidean matrix norm separately. *)
rr=FullSimplify[Limit[2 ArcSinh[1/(scale eps)]-2 Log[2/eps],eps->0,
  Direction->"FromAbove",Assumptions->scale>0],scale>0];
boost={{5,3},{3,5}}/4;
frameResidual=Transpose[boost].DiagonalMatrix[{1,-1}].boost-DiagonalMatrix[{1,-1}];
conjugate=boost.DiagonalMatrix[{1,0}].Inverse[boost];
norm=Tr[Transpose[conjugate].conjugate];
If[FullSimplify[rr+2 Log[scale],scale>0]=!=0 ||
 frameResidual=!=ConstantArray[0,{2,2}] || norm=!=289/64,Exit[4]];
Print["DS-G99z finite_profile_shift=",rr," boost_norm_squared=",norm,
 " boost_metric_residual=",frameResidual];
Exit[0];
