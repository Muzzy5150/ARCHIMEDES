"""Bounded molecule calculations. Input is a single JSON request on stdin."""

import collections
import json
import math
import sys
from rdkit import Chem, rdBase
from rdkit.Chem import (
    AllChem,
    Crippen,
    Descriptors,
    rdFingerprintGenerator,
    rdMolDescriptors,
)

VERSION = "2026.09.3"


def properties(mol):
    mol = Chem.RemoveHs(mol)
    expanded_count = mol.GetNumAtoms() + sum(
        atom.GetNumImplicitHs() + atom.GetNumExplicitHs() for atom in mol.GetAtoms()
    )
    if expanded_count > 384:
        raise ValueError("Expanded hydrogen geometry exceeds 384 atoms")
    full = Chem.AddHs(mol)
    fp = rdFingerprintGenerator.GetMorganGenerator(
        radius=2, fpSize=2048
    ).GetFingerprint(mol)
    return {
        "engine": "RDKit " + rdBase.rdkitVersion,
        "formula": rdMolDescriptors.CalcMolFormula(mol),
        "mean_mass_g_mol": Descriptors.MolWt(mol),
        "exact_mass_Da": Descriptors.ExactMolWt(mol),
        "charge_e": Chem.GetFormalCharge(mol),
        "element_counts": dict(
            sorted(collections.Counter(a.GetSymbol() for a in full.GetAtoms()).items())
        ),
        "atoms_including_h": full.GetNumAtoms(),
        "heavy_atoms": mol.GetNumHeavyAtoms(),
        "heavy_bonds": sum(
            b.GetBeginAtom().GetAtomicNum() > 1 and b.GetEndAtom().GetAtomicNum() > 1
            for b in mol.GetBonds()
        ),
        "rings": rdMolDescriptors.CalcNumRings(mol),
        "aromatic_atoms": sum(a.GetIsAromatic() for a in mol.GetAtoms()),
        "donors": rdMolDescriptors.CalcNumHBD(mol),
        "acceptors": rdMolDescriptors.CalcNumHBA(mol),
        "rotatable_bonds": rdMolDescriptors.CalcNumRotatableBonds(mol, strict=True),
        "tpsa_A2": rdMolDescriptors.CalcTPSA(mol),
        "crippen_logP": Crippen.MolLogP(mol),
        "smiles": Chem.MolToSmiles(mol),
        "inchi": Chem.MolToInchi(mol),
        "inchi_key": Chem.MolToInchiKey(mol),
        "fragments": len(Chem.GetMolFrags(mol)),
        "unspecified_stereocenters": [
            int(c.centeredOn)
            for c in Chem.FindPotentialStereo(mol)
            if c.type == Chem.StereoType.Atom_Tetrahedral
            and c.specified == Chem.StereoSpecified.Unspecified
        ],
        "morgan_radius2_2048": list(fp.GetOnBits()),
    }


def evaluate(req):
    if rdBase.rdkitVersion != VERSION:
        raise ValueError("Install the RDKit version in adapters/life/requirements.txt")
    source = req["input"]
    kind = req["format"]
    if not isinstance(source, str) or len(source) > 65536 or not source.isascii():
        raise ValueError("Expected a bounded ASCII molecule")
    if kind in ("smiles", "inchi"):
        if not 0 < len(source) <= 512 or any(
            ord(c) < 33 or ord(c) > 126 for c in source
        ):
            raise ValueError("Invalid molecular identifier")
        mol = (
            Chem.MolFromSmiles(source)
            if kind == "smiles"
            else Chem.MolFromInchi(source)
        )
    elif kind == "sdf":
        mol = Chem.MolFromMolBlock(source, removeHs=False, strictParsing=True)
    else:
        raise ValueError("Unsupported molecular encoding")
    if mol is None or not 0 < mol.GetNumAtoms() <= 96 or mol.GetNumBonds() > 144:
        raise ValueError(
            "Invalid molecule, unsupported valence, or structure exceeds bounds"
        )
    if any(
        a.GetAtomicNum() == 0 or abs(a.GetFormalCharge()) > 4 for a in mol.GetAtoms()
    ):
        raise ValueError("Unsupported atom or formal charge")
    if req["operation"] == "construct" and kind in ("smiles", "inchi"):
        if len(source) > 496:
            raise ValueError("Identifier exceeds the molecular document title limit")
        mol.SetProp("_Name", kind.upper() + " " + source)
        AllChem.Compute2DCoords(mol)
        return {
            "sdf": Chem.MolToMolBlock(mol),
            "origin": "Calculated 2D layout",
            "input": source,
            "format": kind,
            "engine": rdBase.rdkitVersion,
        }
    if req["operation"] == "standardize":
        mol = Chem.RemoveHs(mol)
        result = properties(mol)
        result.update(
            original=source,
            original_format=kind,
            canonical_isomeric_smiles=Chem.MolToSmiles(mol, isomericSmiles=True),
            isotopes=[
                (a.GetIdx(), a.GetIsotope()) for a in mol.GetAtoms() if a.GetIsotope()
            ],
            stereo=Chem.FindMolChiralCenters(mol, includeUnassigned=True),
            transformations=[
                "RDKit parse and sanitize",
                "remove ordinary explicit hydrogens",
                "canonical isomeric SMILES serialization",
            ],
            assumption="All fragments retained. No neutralization, salt stripping or tautomer enumeration. Standard InChI is a separate derived identifier.",
        )
        return result
    if req["operation"] == "properties":
        return properties(mol)
    if (
        req["operation"] != "optimize"
        or kind != "sdf"
        or len(Chem.GetMolFrags(mol)) != 1
    ):
        raise ValueError("Optimization requires a connected V2000 structure")
    if any(a.GetNumImplicitHs() for a in mol.GetAtoms()):
        raise ValueError("Provide all hydrogen coordinates for optimization")
    if not mol.GetConformer().Is3D() or not AllChem.MMFFHasAllMoleculeParams(mol):
        raise ValueError(
            "MMFF94 parameters or three-dimensional coordinates unavailable"
        )
    if AllChem.MMFFOptimizeMolecule(mol, maxIters=250, mmffVariant="MMFF94") != 0:
        raise ValueError("MMFF94 did not converge within 250 iterations")
    return {
        "sdf": Chem.MolToMolBlock(mol),
        "model": "MMFF94 local minimum, supplied conformer",
        "engine": rdBase.rdkitVersion,
    }


if __name__ == "__main__":
    try:
        import signal

        signal.alarm(8)
        raw = sys.stdin.buffer.read(140001)
        if len(raw) > 140000:
            raise ValueError("Request too large")
        with rdBase.BlockLogs():
            result = evaluate(json.loads(raw))
        print(json.dumps(result, allow_nan=False))
    except (ValueError, RuntimeError, KeyError, TypeError) as err:
        sys.exit(str(err))
