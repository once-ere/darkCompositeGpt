(* Run from research/dark_spinor in Terminal:
   kernel=/Applications/Wolfram.app/Contents/MacOS/WolframKernel
   "$kernel" -noprompt -script code/wolfram/zeugon_vacuum_kernel.wl
   Compare stdout with results/zeugon_vacuum_kernel_wolfram.txt. *)
(* Direct angular integration and independent numerical stationarity. *)
a=1/10; mu=5/2; p=3/10; k=1/2;
(* Integrate the massive and massless propagators over the relative polar
   angle at the selected external and source radii. *)
proj[m_] := Integrate[1/(2(p^2+k^2-2p k y+m^2)),{y,-1,1}];
massive=N[proj[1],23]; massless=N[proj[0],23];
If[Abs[massive-0.759125881138]>10^-12 || Abs[massless-4.620981203733]>10^-12,Exit[1]];
Print["DS-B36 massive=",massive," massless=",massless];
(* Use normalized exponentials with separate inverse lengths for the
   charged and neutral components. Find the stationary lower eigenvalue of
   their variational matrix. *)
ep=x^2/(2mu)-a x; en=z^2/(2mu);
cross=-4 Sqrt[2] a (x z)^(3/2)/(x+z+1)^2;
energy=(ep+en-Sqrt[(ep-en)^2+4cross^2])/2;
stationary=FindRoot[{D[energy,x]==0,D[energy,z]==0},{{x,28/100},{z,62/100}},WorkingPrecision->35];
lower=-mu a^2/(2(1-(2mu Sqrt[2] a)^2));
opt=energy/.stationary;
If[!TrueQ[lower<opt<-mu a^2/2] || Abs[opt+0.013737720082]>10^-12,Exit[1]];
Print["DS-B37 lower=",lower," trial_upper=",N[opt,24]," charged_range=",N[x/.stationary,20]," neutral_range=",N[z/.stationary,20]];
