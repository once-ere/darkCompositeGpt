(* Run from research/dark_spinor in Terminal:
   kernel=/Applications/Wolfram.app/Contents/MacOS/WolframKernel
   "$kernel" -noprompt -script code/wolfram/single_dark_particle_antiparticle.wl
   Compare stdout with results/single_dark_particle_antiparticle_wolfram.txt. *)
(* Independent exact spin and population checks for the one-species channel. *)
check[id_,ok_,desc_] := If[TrueQ[ok],Print[id<>" "<>desc<>": PASS"],
  Print[id<>" "<>desc<>": FAIL"];Exit[1]];
zero[x_] := AllTrue[Flatten[{x}],Expand[#]===0&];
p=PauliMatrix /@ Range[3];one=IdentityMatrix[2];zz=0 one;
g0=ArrayFlatten[{{zz,one},{one,zz}}];
gs=ArrayFlatten[{{zz,#},{-#,zz}}]& /@ p;
(* Use the product of the four Weyl-basis gamma matrices for chirality and
   the antisymmetric Pauli matrix for the spin contraction. *)
g5=I (Dot@@Prepend[gs,g0]);
eps=I p[[2]];
xi={x1,x2}; zzeta={z1,z2};
eta=eps.{zb1,zb2};
(* Construct the row spinor for the antiparticle in the same basis before
   evaluating its bilinear with the particle. *)
vbar=Join[-{z1,z2}.Transpose[eps],{z1,z2}.Transpose[eps]];
u=Join[xi,xi];v=Join[eta,-eta];
check["DS-G25",zero[g0.g5.g0+g5] && zero[g0.u-u] && zero[g0.v+v] &&
  zero[vbar.u] && zero[vbar.(I g5).u-2 I xi.eps.zzeta] &&
  And@@(zero[Transpose[#].eps+eps.#]& /@ p),
  "one-field particle–antiparticle pseudoscalar creates a neutral rest-frame spin singlet"];
check["DS-G26",Reduce[m>=0 && mu>m && -mu>m,{m,mu},Reals]===False &&
  Reduce[x>=0 && mu>x && -mu>x,{x,mu},Reals]===False,
  "a single charge chemical potential cannot populate both zero-temperature Fermi seas"];
