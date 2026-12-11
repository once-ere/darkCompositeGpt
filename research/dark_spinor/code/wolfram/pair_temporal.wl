(* From dark_spinor under research, run in Terminal:
   kernel=/Applications/Wolfram.app/Contents/MacOS/WolframKernel
   "$kernel" -noprompt -script code/wolfram/pair_temporal.wl
   Compare stdout with results/pair_temporal_wolfram.txt. *)
(* Homogeneous low-frequency response of the symmetric reduced pairing shell. *)
check[id_, ok_, note_] := If[TrueQ[ok], Print[id<>" "<>note<>": PASS"],
  Print[id<>": FAIL"];Exit[1]];
eye = IdentityMatrix[2];
p1 = {{0,1},{1,0}};
p2 = {{0,-I},{I,0}};
p3 = {{1,0},{0,-1}};
en = Sqrt[u^2+d^2];
h = u p3-d p1;
(* The projectors select the two energies of the paired Hamiltonian. The
   first and second Pauli matrices represent the real amplitude and phase
   insertions. *)
plus = (eye+h/en)/2; minus = (eye-h/en)/2;
amplitude = Tr[minus.p1.plus.p1];
phase = Tr[minus.p2.plus.p2];
cross = Tr[minus.p1.plus.p2];
check["DS-B08", FullSimplify[{amplitude-u^2/en^2,phase-1,cross+(cross/.u->-u)},
  Element[u,Reals]&&d>0] === {0,0,0}, "exact transition weights and odd cross-response"];
(* Primitives fixed to zero at the center of the band. *)
intI = u/(d^2 en);
intR = u^3/(3d^2 en^3);
intStatic = u/en;
check["DS-B10", FullSimplify[{D[intI,u]-1/en^3,D[intR,u]-u^2/en^5},
  Element[u,Reals]&&d>0] === {0,0}, "exact temporal radial and phase integrals"];
lam = (5/(2 Pi^2))*(4 Pi/30) Log[5];
x = Csch[1/lam];
s = 1/Sqrt[1+x^2];
phaseMass = 2/lam-2 ArcSinh[1/x];
radialMass = phaseMass+2s;
check["DS-B09", Abs[N[phaseMass]]<10^-12&&N[radialMass]>0&&
  FullSimplify[D[intStatic,u]-d^2/en^3,Element[u,Reals]&&d>0]===0,
  "static phase cancellation and radial Hessian"];
Print[N[{radialMass,phaseMass,s^3/6,s/2},14]];
