(* Run from research/dark_spinor in Terminal:
   kernel=/Applications/Wolfram.app/Contents/MacOS/WolframKernel
   "$kernel" -noprompt -script code/wolfram/cartan_dressing_covariance.wl
   Compare stdout with results/cartan_dressing_covariance_wolfram.txt. *)
(* Exact symbolic local dressing and Lorentz projection on one coordinate. *)
check[id_,ok_,desc_] := If[TrueQ[ok],Print[id<>" "<>desc<>": PASS"],
  Print[id<>" "<>desc<>": FAIL"];Exit[1]];
same[x_,y_] := AllTrue[Flatten[{x-y}], Expand[#]===0&];
one=IdentityMatrix[2];zz=0 one;
block[a_,b_,c_,d_] := ArrayFlatten[{{a,b},{c,d}}];
j=block[zz,one,one,zz];
ass=Element[t,Reals];
inv[x_] := FullSimplify[j.ConjugateTranspose[x].j,Assumptions->ass];
(* Choose real-coordinate-dependent group transformations on the
   connection and compensator, and a separate two-component Lorentz lift. *)
big=IdentityMatrix[4]+t block[zz,I PauliMatrix[2],zz,zz];
comp=IdentityMatrix[4]+t^2 block[zz,zz,I PauliMatrix[3],zz];
a2={{1,0},{(1+2 I)t,1}};
spin=FullSimplify[block[a2,zz,zz,Inverse[ConjugateTranspose[a2]]],Assumptions->ass];
lorentz=block[I PauliMatrix[3],zz,zz,I PauliMatrix[3]];
tetrad=I block[zz,PauliMatrix[1],-PauliMatrix[1],zz]/2;
dressed=lorentz+tetrad;
(* Undo the compensator dressing by a gauge transformation. The derivative
   pieces are essential because each transformation depends on t. *)
raw=comp.dressed.inv[comp]-D[comp,t].inv[comp];
prime=big.raw.inv[big]-D[big,t].inv[big];
compp=big.comp.inv[spin];
after=inv[compp].prime.compp+inv[compp].D[compp,t];
right=spin.dressed.inv[spin]-D[spin,t].inv[spin];
check["DS-G27",same[big.inv[big],IdentityMatrix[4]] &&
  same[comp.inv[comp],IdentityMatrix[4]] && same[after,right] && !same[after,dressed],
  "full local compensator transformation leaves only the expected Lorentz connection law"];
(* Extract the traceless upper Weyl diagonal block as the Lorentz part and
   compare it with the full transformation. *)
project[m_] := Module[{a=m[[1;;2,1;;2]]},a=a-Tr[a]one/2;
  block[a,zz,zz,-FullSimplify[ConjugateTranspose[a],Assumptions->ass]]];
chi={a+b t,c+d t,f+k t,l+m t};
check["DS-G28",same[project[dressed],lorentz] &&
  same[project[after],spin.lorentz.inv[spin]-D[spin,t].inv[spin]] &&
  same[D[spin.chi,t]+project[after].spin.chi,spin.(D[chi,t]+lorentz.chi)],
  "Lorentz projection removes the tetrad generator from the spin derivative and preserves covariance"];
