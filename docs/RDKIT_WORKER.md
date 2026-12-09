# Molecular descriptor worker

Install the pinned optional dependency into a separate Python environment, then pipe a JSON request into the worker from the repository root.

```sh
python -m pip install -r adapters/life/requirements.txt
printf '%s\n' '{"operation":"standardize","format":"smiles","input":"C[C@H](O)F"}' | python -I adapters/life/rdkit_model.py
python tests/rdkit_worker.py
```

The response preserves the original input. Canonical SMILES, atom indices, stereo assignments and descriptors use the same hydrogen-normalized graph. Isotopic hydrogens retain RDKit's default handling. The unspecified stereocenter list contains indices of tetrahedral atoms. The executable laboratory integration follows the standalone worker.
