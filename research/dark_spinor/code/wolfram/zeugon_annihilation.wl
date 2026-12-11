(* Run from research/dark_spinor in Terminal:
   kernel=/Applications/Wolfram.app/Contents/MacOS/WolframKernel
   "$kernel" -noprompt -script code/wolfram/zeugon_annihilation.wl
   Compare stdout with results/zeugon_annihilation_wolfram.txt. *)
(* Threshold tensor, Ward contractions and spin decomposition for Z+ Z- -> A3 A3. *)
check[id_,ok_,desc_] := If[TrueQ[ok],Print[id<>" "<>desc<>": PASS"],
  Print[id<>" "<>desc<>": FAIL"];Exit[1]];
eta={1,-1,-1,-1};
metric[a_,b_] := eta[[a]] KroneckerDelta[a,b];
p={1,0,0,0}; k1={1,0,0,1}; k2={1,0,0,-1};
(* Use all-incoming momenta in the cubic gauge vertex. The two exchange
   orderings and the contact graph must enter the same amplitude before
   the Ward test. *)
vert[a_,b_,c_,x_,y_,z_] := metric[a,b] eta[[c]] (x[[c]]-y[[c]])+
  metric[b,c] eta[[a]] (y[[a]]-z[[a]])+metric[c,a] eta[[b]] (z[[b]]-x[[b]]);
contact[a_,b_,i_,j_] := 2 metric[a,b] metric[i,j]-metric[a,i] metric[b,j]-metric[a,j] metric[b,i];
exchange[a_,b_,i_,j_,x_,y_] := Module[{q=p-x},
  Sum[vert[a,m,i,p,-q,-x] (metric[m,n]-q[[m]] q[[n]]) vert[n,b,j,q,p,-y],
    {m,4},{n,4}]/(eta.(q^2)-1)];
(* At the annihilation threshold sum final transverse polarizations and
   decompose the initial vector pair into its spin sectors. *)
amp[a_,b_,i_,j_] := exchange[a,b,i,j,k1,k2]+exchange[a,b,j,i,k2,k1]-contact[a,b,i,j];
ward=Flatten[Table[{Sum[k1[[i]] amp[a,b,i,j],{i,4}],Sum[k2[[i]] amp[a,b,j,i],{i,4}]},
  {a,2,4},{b,2,4},{j,2,3}]];
check["DS-G31",AllTrue[ward,#===0&],
  "both dark-photon Ward contractions cancel among exchange and contact graphs"];
total=Sum[amp[a,b,i,j]^2,{a,2,4},{b,2,4},{i,2,3},{j,2,3}];
check["DS-G32",total===152 && total/9 (4 Pi)^2/(64 Pi)===38 Pi/9,
  "threshold polarization sum is 152; sigma v = (38 pi/9) alpha_d^2/m_Z^2"];
spin0=Sum[(Sum[amp[a,a,i,j],{a,2,4}])^2/3,{i,2,3},{j,2,3}];
spin1=Sum[((amp[a,b,i,j]-amp[b,a,i,j])/2)^2,{a,2,4},{b,2,4},{i,2,3},{j,2,3}];
check["DS-G33",{spin0,spin1,total-spin0-spin1}==={24,0,128},
  "spin-resolved polarization sums are S=0: 24, S=1: 0, S=2: 128"];
