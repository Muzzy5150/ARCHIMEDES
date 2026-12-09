"""Exercise the standalone descriptor worker through its JSON subprocess contract."""
import json
from pathlib import Path
import subprocess
import sys
import unittest

from rdkit import Chem

WORKER = Path(__file__).resolve().parents[1] / 'adapters/life/rdkit_model.py'


def standardize(kind, source):
    request = {'operation': 'standardize', 'format': kind, 'input': source}
    return json.loads(subprocess.check_output(
        [sys.executable, '-I', WORKER], input=json.dumps(request).encode()
    ))


class Stereo(unittest.TestCase):
    def test_bond_index_is_not_an_atom_center(self):
        self.assertEqual(standardize('smiles', 'CC=CC')['unspecified_stereocenters'], [])
        self.assertEqual(standardize('smiles', 'CC(O)F')['unspecified_stereocenters'], [1])

    def test_explicit_hydrogen_sdf(self):
        source = Chem.MolToMolBlock(Chem.AddHs(Chem.MolFromSmiles('C[C@H](F)O')))
        record = standardize('sdf', source)
        expected = standardize('smiles', 'C[C@H](F)O')
        self.assertEqual(record['original'], source)
        for key in ('canonical_isomeric_smiles', 'stereo', 'inchi_key', 'smiles'):
            self.assertEqual(record[key], expected[key])


if __name__ == '__main__':
    unittest.main()
