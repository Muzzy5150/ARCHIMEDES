# Atomic states and spectroscopy

The real hydrogen orbitals use radii measured in Bohr radii and an infinitely heavy nucleus. The separated energies in Hartree are −1/(2n²). The sampled field is an amplitude, positive or negative. The equal-density surface shows |ψ|² at the reported threshold. Brass and blue encode the sign. Nodes are mathematical zeros. The surface depends on its threshold and sampling grid.

| State | Wavefunction in atomic units |
|---|---|
| 1s | exp(−r)/√π |
| 2s | (2−r) exp(−r/2)/(4√(2π)) |
| 2pz | z exp(−r/2)/(4√(2π)) |
| 3s | (27−18r+2r²) exp(−r/3)/(81√(3π)) |
| 3pz | √2 z (6−r) exp(−r/3)/(81√π) |
| 3dz2 | (3z²−r²) exp(−r/3)/(81√(6π)) |
| 3dxy | √2 xy exp(−r/3)/(81√π) |

Use `archimedes matter orbitals 3dxy` for the viewport or `archimedes matter orbitals sample 2pz 0 0 1 --json` for amplitude, density and phase. The radial-node count is n−l−1. The 3dxy real basis combines m=±2. The displayed pz and dz2 states have m=0. Numerical normalization integrates |ψ|² r² dr d(cos θ) dφ. The image uses a uniform 28³-cell grid split into tetrahedra. Complex basis visualization, radial distributions and editable resolution remain future work.

The offline Balmer experiment uses the finite-mass hydrogen Rydberg approximation for n=3…12 to n=2. Its wavelengths are vacuum wavelengths. An operator with an ASD CSV can run `archimedes matter spectra open H FILE`. The supported ASD export has observed air wavelength in nm, uncertainties, both level energies in cm⁻¹, configurations, J, Aki and line reference. Missing numeric observations are excluded from the drawing. The entire input remains in the notebook study. The register identifies the wavelength medium. Level separation times c gives the corresponding vacuum frequency when both levels are available. Photon energy equals hν. Uniform line height is illustrative. Tab returns to the analytical series.

`:matter lineshift 0.01` applies a longitudinal recessional Doppler shift of 0.01c. The output includes shifted vacuum wavelengths. X opens the existing blackbody experiment. The ASD compilation is subject to NIST's Standard Reference Data permissions. The distributed application includes the local reader and analytical series. [NIST Atomic Spectra Database](https://www.nist.gov/pml/atomic-spectra-database) · [NIST SRD terms](https://www.nist.gov/srd/public-law)
