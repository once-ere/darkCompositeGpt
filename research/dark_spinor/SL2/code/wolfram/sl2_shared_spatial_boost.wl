(* DS-G98p. Multiply a Lorentz boost by a rotation and compute the
   rotation vector at each of the two incident time-space faces. *)
eta=DiagonalMatrix[{-1,1,1,1}];
boost={{cc,ss,0,0},{ss,cc,0,0},{0,0,1,0},{0,0,0,1}};
rotation={{1,0,0,0},{0,0,1,0},{0,-1,0,0},{0,0,0,1}};
u=boost.rotation;
uinv=eta.Transpose[u].eta;
omega[m_]:={m[[3,4]]-m[[4,3]],m[[4,2]]-m[[2,4]],m[[2,3]]-m[[3,2]]};
rotRows={omega[u],omega[uinv]};
If[rotRows=!={{0,0,cc+1},{0,0,-cc-1}},Exit[1]];
gram[r_]:=With[{z=r.Transpose[r]},Tr[z] IdentityMatrix[3]-z];
dets=Factor[Det[gram[{#,{1,0,0},{0,1,0}}]]]& /@ rotRows;
If[FullSimplify[dets-ConstantArray[2((cc+1)^2+1)^2,2]]=!={0,0},Exit[2]];
Print["Incident rotation rows: ",rotRows," Gram determinants: ",dets];
Print["Jacobian at C=2: ",N[Sqrt[dets[[1]]/.cc->2],17]];

(* Use the original radial cosine and integrate out to infinity.
   The scaled tails can be compared directly with the Rust output. *)
pref=Pi^6/8;
Print["Scaled tail limit: ",N[pref/2,17]];
Do[
  value=pref lower^2 NIntegrate[Sqrt[c^2-1]/((c+1)^2+1)^2,
    {c,lower,2 lower,Infinity},WorkingPrecision->28,PrecisionGoal->15];
  Print["C0=",lower," scaled_tail=", N[value,17]],
  {lower,{2,16,256,4096,1048576}}
];
