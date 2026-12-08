# Molecular interchange in 0.9.0

`archimedes matter molecule open FILE` imports one structure. Append `--json` to inspect its original record, coordinate array, parsed connectivity and source digest. The working unit is Å. The reader supports printable ASCII with lines up to 512 bytes, at most 65,536 input bytes, 96 atoms and 144 bonds. Imported ZIP/gzip containers are unsupported.

| Format | Semantics and limits |
|---|---|
| XYZ | Count, one comment line, then one element symbol and three finite Cartesian coordinates per line. The bonds array is empty. An extra frame or an extra column produces an error. |
| MOL / SDF | Single fixed-width V2000 record with Cartesian atom block, integer atom charge codes and bond orders 1–3. SDF supports a final record delimiter. Coordinates, charge codes and bond indices are interpreted. Other atom/bond flags and the three-line header remain in the original record. Stereo perception, isotopic interpretation, property records, data fields and multiple conformers are outside this subset. Additional records are rejected. |
| PDB archive models | The viewer projects the pinned 1CRN and 1BNA entries. It retains the complete original PDB. Crambin uses chain A alpha carbons. The B-DNA dodecamer uses the sugar C4′ positions in chains A and B. Segments connect successive sites within each chain. Both entries are fitted X-ray structural models. General PDB and PDBx/mmCIF import, alternate conformer selection and density maps remain future work. |
| Native JSON | Version 1 visualization study with a Matter source. The source contains the original file, ordered edit history, applied-edit count and measurement indices. The existing project writer includes the camera and framing. Maximum project size is 4 MiB. |

`:matter export FILE` writes the original format for an unedited structure. Edited coordinates and connectivity travel together in the native JSON project. Read the `original` field to inspect uninterpreted source metadata. Imported names never select another file. Editing supports 64 operations and validates the resulting scene before replacing the current study. Unsupported geometries report errors. Display radii are approximate and generic for less common elements.

For independent validation run `python tests/matter_reference.py` after building the release. Install RDKit and Gemmi in a separate test environment to enable independent readers. The molecular comparison reads every CCD SDF in RDKit and creates an independent methanol fixture.
