# Scientific validation · 1.1.0

The macOS ARM64 binary comes from private development commit `20dfea45063292531faad1f0431ae04a9c77c1e6`. The inaugural public history begins with a screened snapshot. Presentation and packaging documentation are added to that snapshot. The executable digest identifies the application across both histories.

| Comparison | Result on the certified source |
|---|---|
| Qiskit | All 30 circuits of 32 gates on 1–6 wires agreed within 2 × 10⁻¹² for complex amplitudes. |
| ngspice | The divider agreed to reported precision. Maximum sweep gain error was 1.55 × 10⁻¹⁵. The RC transient differed by at most 0.00717 V on the tested grid. |
| Engineering | Supported CAD exchange cases, mechanical analytical references, notebook migrations and reconstruction tests passed. Restricted interoperability and educational-model assumptions remain documented. |
| JPL and ERFA | Held-out Horizons interpolation had a worst position discrepancy of 0.848 km in the tested data. The tested ERFA azimuth and altitude discrepancies were each below 0.00072 arcsec. |
| RDKit, Gemmi and CMS | Molecular coordinates were checked independently. Gemmi recovered eight conventional silicon sites. The maximum difference from the rounded CMS pair-mass column was 0.000816 GeV. |
| Brian2 | Both signed recurrent protocols matched the 17- and 16-spike reference trains. Maximum absolute voltage discrepancies were 1.208 × 10⁻¹³ and 4.974 × 10⁻¹⁴ mV. |
| Shiu sugar stimulation | Thirty modeled MN9 trials gave 68.57 ± 5.43 Hz against 67.03 ± 6.71 Hz in the pinned example (mean ± sample SD). The 95% Welch interval for the mean difference was −1.62 to +4.69 Hz. |
| AllenSDK | Ten matched GLIF sweeps reproduced the reference simulator sample for sample. Comparisons to experimentally recorded voltages retain their residual errors. |
| Ghostty | A blank-frame defect in image replacement was corrected. A final 562-frame native fly recording contained zero blank viewport frames. The scientific packs and footage used for that private verification are excluded. |
| Core regression | 81 ordinary Rust tests passed. The two profile tests and six-specimen morphology test passed separately. The network-denied Python suite ran 76 cases, including one panic case exercised separately by the Rust PTY harness. |
| Release artifacts | Two clean ARM64 builds agreed byte for byte on the executable and archive. The independent filtered-source build reproduced the executable. |

Source comparisons test numerical implementations within specified conditions. Hardware execution on IBM, natural fly behavior, full mammalian brain simulation and native acceptance on secondary platforms remain unverified. The local security review covered imports, resource bounds, pack installation and checkpoint handling. The unavailable hosted scanner did not issue a result. [Model and data documentation](MATTER_SOURCES.md) · [Electrical assumptions](ELECTRICAL.md) · [Astronomical data](ASTRONOMY_DATA.md) · [Neural model and controls](NEUROSCIENCE_DEV3.md)
