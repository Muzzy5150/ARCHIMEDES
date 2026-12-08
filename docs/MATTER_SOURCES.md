# Matter source inventory

The machine-readable manifest records the byte count and SHA-256 of each scientific file, its source, edition, conditions of use, processing and units. The binary verifies file digests with `archimedes matter datasets`. Imported operator files carry their original records and digests. The operator supplies their provenance. [Scientific manifest](../assets/matter/manifest.json) · [Photographic asset manifest](../assets/manifest.json)

| Product | Edition and distribution | Material retained |
|---|---|---|
| wwPDB Chemical Component Dictionary | Individual CCD revision dates and original filenames in the manifest. Archive data under CC0. | Twelve ideal SDFs. Each structure has source connectivity and formula mass. |
| wwPDB 1CRN and 1BNA | Revision 9 and revision 4 respectively. CC0. | Unmodified structural models, with a bounded backbone projection. |
| Periodic-Table-JSON | Bowserinator and contributors at a4859536499c2cb7ddf2666d8273e4ec98084d0a. Adapted element file under CC BY-SA 3.0. | Properties and layout for 118 elements. Third-party images excluded. |
| Standard weights | Public-domain periodictable 2.1.0 mass table, CIAAW 2021 evaluation. | Numeric values and uncertainty/interval notation. The later CIAAW 2024 edition is a separate evaluation. |
| Materials Project | mp-149, immutable structure 645d2c84bcd30f748b47a1dd, last modified 2023-03-11. CC BY 4.0. | Computed primitive silicon structure standardized to a conventional diamond cell with spglib 2.8.0. |
| Silicon elasticity | Zhang et al., Journal of Synchrotron Radiation 21 (2014), CC BY. | Representative room-temperature directional moduli and measurement-context limits. |
| PDG | S. Navas et al., 2024 MC mass/width release, CC BY 4.0. | Selected masses, widths and asymmetric errors. |
| CERN Open Data | Thomas McCauley, CMS educational records 300 and 301 (2014), CC0. | First 32 dimuon CSV rows and a bounded projection of one diphoton event. |
| Library of Congress | Bain News Service, 25 June 1921, LC-DIG-ggbain-32661. No known restrictions on publication. | Marie Curie and her daughters aboard Olympic. |

PubChem and PUG REST were investigated as potential structure sources. The distributed small-molecule records come from the wwPDB CCD. NIST ASD was queried for observed hydrogen lines and exercised using a local CSV. Distribution of the SRD compilation remains permission-dependent. These services perform no runtime role. [PubChem](https://pubchem.ncbi.nlm.nih.gov/) · [PUG REST](https://pubchem.ncbi.nlm.nih.gov/docs/pug-rest) · [wwPDB CCD](https://www.wwpdb.org/data/ccd) · [RCSB terms](https://www.rcsb.org/pages/usage-policy) · [CIAAW](https://www.ciaaw.org/atomic-weights.htm) · [ASD](https://www.nist.gov/pml/atomic-spectra-database)
