"""Offline converter for research images. Produces a bounded, geometry-only JSON volume."""

import argparse
import base64
import hashlib
import io
import json
import os
import stat
import struct
from pathlib import Path

import numpy as np

MAX_VOXELS = 2_097_152


def require(ok, reason):
    if not ok:
        raise ValueError(reason)


def read_file(path, limit):
    with os.fdopen(
        os.open(path, os.O_RDONLY | os.O_NOFOLLOW | os.O_NONBLOCK), "rb"
    ) as f:
        info = os.fstat(f.fileno())
        require(
            stat.S_ISREG(info.st_mode) and info.st_size <= limit,
            "Expected bounded regular file",
        )
        raw = f.read(limit + 1)
        require(len(raw) <= limit, "Input exceeds limit")
        return raw


def make_volume(array, spacing, origin, unit, hashes):
    require(
        0 < array.size <= MAX_VOXELS and max(array.shape) <= 512,
        "Volume exceeds grid limit",
    )
    require(
        np.all(np.isfinite(origin)) and np.max(np.abs(origin)) < 1e5, "Invalid origin"
    )
    require(
        np.all(np.isfinite(spacing)) and min(spacing) >= 0.001 and max(spacing) <= 1000,
        "Invalid spacing",
    )
    require(
        np.isfinite(array).all()
        and array.min() >= -32768
        and array.max() <= 32767
        and np.equal(array, np.trunc(array)).all(),
        "Lossless signed int16 samples required",
    )
    return dict(
        schema=1,
        shape_xyz=list(reversed(array.shape)),
        spacing_mm=list(spacing),
        origin_lps_mm=list(origin),
        unit=unit,
        source_sha256=hashes,
        samples_le_i16=base64.b64encode(array.astype("<i2").tobytes()).decode(),
    )


def dicom(files, step, zstep, modality="CT"):
    import pydicom

    require(2 <= len(files) <= 192, "Expected 2–192 conventional CT or MR slices")
    slices = []
    identity = None
    tags = (
        "Rows Columns SamplesPerPixel PhotometricInterpretation NumberOfFrames BitsAllocated "
        "BitsStored HighBit PixelRepresentation Modality SOPClassUID SOPInstanceUID ImageType "
        "SeriesInstanceUID FrameOfReferenceUID ImageOrientationPatient PixelSpacing "
        "ImagePositionPatient RescaleSlope RescaleIntercept RescaleType PixelData PixelPaddingValue PixelPaddingRangeLimit ModalityLUTSequence MultienergyCTAcquisition EchoTime RepetitionTime FlipAngle ScanningSequence EchoNumbers TemporalPositionIdentifier BurnedInAnnotation"
    ).split()
    for path in files:
        raw = read_file(path, 2_097_152)
        f = io.BytesIO(raw)
        require(raw[128:132] == b"DICM", "Part 10 files only")
        f.seek(132)
        # Reject deflated and encapsulated transfer syntaxes before dataset parsing.
        from pydicom.filereader import _read_file_meta_info

        meta = _read_file_meta_info(f)
        require(
            str(meta.TransferSyntaxUID) in ("1.2.840.10008.1.2", "1.2.840.10008.1.2.1"),
            "Uncompressed little-endian DICOM required",
        )
        ds = pydicom.dcmread(io.BytesIO(raw), specific_tags=tags)
        uid = "1.2.840.10008.5.1.4.1.1." + ("2" if modality == "CT" else "4")
        require(
            str(ds.SOPClassUID) == uid
            and ds.Modality == modality
            and ds.ImageType[:2] == ["ORIGINAL", "PRIMARY"],
            "Incompatible SOP class, modality or image type",
        )
        require(
            not any(
                k in ds
                for k in (
                    "PixelPaddingValue",
                    "PixelPaddingRangeLimit",
                    "ModalityLUTSequence",
                )
            )
            and getattr(ds, "BurnedInAnnotation", "NO") != "YES",
            "Padding, modality LUT or annotated pixels unsupported",
        )
        if modality == "CT":
            require(
                ds.ImageType[2] == "AXIAL"
                and getattr(ds, "RescaleType", "HU") == "HU"
                and getattr(ds, "MultienergyCTAcquisition", "NO") == "NO",
                "Only conventional axial CT in HU",
            )
        require(
            np.allclose(
                ds.ImageOrientationPatient, [1, 0, 0, 0, 1, 0], rtol=0, atol=1e-8
            ),
            "Only cardinal LPS axial orientation supported",
        )
        pos = np.asarray(ds.ImagePositionPatient, dtype=float)
        require(pos.shape == (3,) and np.isfinite(pos).all(), "Invalid image position")
        key = (
            ds.SeriesInstanceUID,
            ds.FrameOfReferenceUID,
            ds.Rows,
            ds.Columns,
            tuple(ds.PixelSpacing),
            tuple(
                str(ds.get(k, ""))
                for k in (
                    "ImageType",
                    "EchoTime",
                    "RepetitionTime",
                    "FlipAngle",
                    "ScanningSequence",
                    "EchoNumbers",
                    "TemporalPositionIdentifier",
                )
            ),
        )
        if identity is None:
            identity = key
        require(identity == key, "Mixed series, frame, spacing or dimensions")
        require(
            ds.PhotometricInterpretation == "MONOCHROME2"
            and ds.SamplesPerPixel == 1
            and int(getattr(ds, "NumberOfFrames", 1)) == 1
            and ds.BitsAllocated == 16
            and 0 < ds.BitsStored <= 16
            and ds.HighBit == ds.BitsStored - 1
            and ds.PixelRepresentation in (0, 1)
            and 1 <= ds.Rows <= 512
            and 1 <= ds.Columns <= 512
            and len(ds.PixelData) == ds.Rows * ds.Columns * 2,
            "Unsupported pixel encoding",
        )
        # Enforce a memory bound before accumulating subsampled slices.
        require(
            len(files)
            * ((ds.Rows + step - 1) // step)
            * ((ds.Columns + step - 1) // step)
            <= MAX_VOXELS * zstep
            and len(files)
            * ((ds.Rows + step - 1) // step)
            * ((ds.Columns + step - 1) // step)
            <= 8_388_608,
            "Increase sampling stride for this series",
        )
        samples = ds.pixel_array[::step, ::step].astype(float)
        slope, intercept = (
            (float(ds.RescaleSlope), float(ds.RescaleIntercept))
            if modality == "CT"
            else (
                float(getattr(ds, "RescaleSlope", 1)),
                float(getattr(ds, "RescaleIntercept", 0)),
            )
        )
        require(
            np.isfinite(slope) and slope != 0 and np.isfinite(intercept),
            "Invalid rescale",
        )
        slices.append(
            (
                pos,
                samples * slope + intercept,
                hashlib.sha256(raw).hexdigest(),
                str(ds.SOPInstanceUID),
            )
        )
    slices.sort(key=lambda s: s[0][2])
    coords = np.stack([s[0] for s in slices])
    dz = np.diff(coords[:, 2])
    require(
        len({s[3] for s in slices}) == len(files)
        and np.allclose(coords[:, :2], coords[0, :2], atol=0.0001, rtol=0)
        and dz[0] > 0
        and np.allclose(dz, dz[0], atol=0.0001, rtol=0),
        "Irregular, repeated or tilted slice stack",
    )
    chosen = slices[::zstep]
    return make_volume(
        np.stack([s[1] for s in chosen]),
        (
            float(identity[4][1]) * step,
            float(identity[4][0]) * step,
            float(dz[0]) * zstep,
        ),
        coords[0],
        "HU" if modality == "CT" else "signal",
        [s[2] for s in chosen],
    )


def nifti(path):
    import nibabel as nib

    raw = read_file(path, 8_388_608)
    require(
        len(raw) >= 352 and raw[344:348] == b"n+1\x00",
        "Uncompressed single-file NIfTI-1 required",
    )
    endian = "<" if struct.unpack_from("<i", raw)[0] == 348 else ">"
    off = struct.unpack_from(endian + "f", raw, 108)[0]
    require(
        np.isfinite(off) and 352 <= off <= len(raw) and raw[348:352] == bytes(4),
        "Extensions or invalid offset",
    )
    img = nib.Nifti1Image.from_bytes(raw)
    require(
        len(img.shape) == 3
        and all(0 < n <= 512 for n in img.shape)
        and np.prod(img.shape) <= MAX_VOXELS
        and img.header.get_xyzt_units()[0] == "mm"
        and int(img.header["sform_code"]) > 0
        and img.get_data_dtype().kind in "iu"
        and img.get_data_dtype().itemsize <= 2,
        "Expected bounded integer 3D research volume with mm sform",
    )
    # RAS -> LPS. Reorient signed/permuted cardinal axes, reject shear/obliquity.
    if int(img.header["qform_code"]) > 0:
        require(
            np.allclose(img.get_qform(), img.get_sform(), atol=1e-4, rtol=0),
            "Conflicting NIfTI coordinate frames",
        )
    lps = np.diag([-1.0, -1.0, 1.0, 1.0]) @ img.get_sform()
    transform = nib.orientations.io_orientation(lps)
    affine = lps @ nib.orientations.inv_ornt_aff(transform, img.shape)
    spacing = np.diag(affine)[:3]
    require(
        np.allclose(affine[:3, :3], np.diag(spacing), atol=1e-7, rtol=0),
        "Oblique NIfTI unsupported",
    )
    arr = nib.orientations.apply_orientation(np.asanyarray(img.dataobj), transform)
    return make_volume(
        arr.T, spacing, affine[:3, 3], "signal", [hashlib.sha256(raw).hexdigest()]
    )


if __name__ == "__main__":
    import resource

    # Applies only to this isolated converter process, never the workstation.
    soft, hard = resource.getrlimit(resource.RLIMIT_CPU)
    ceiling = min([60] + [n for n in (soft, hard) if n != resource.RLIM_INFINITY])
    resource.setrlimit(resource.RLIMIT_CPU, (ceiling, hard))
    p = argparse.ArgumentParser(description=__doc__)
    p.add_argument("format", choices=["ct", "mr", "nifti"])
    p.add_argument("output", type=Path)
    p.add_argument("files", type=Path, nargs="+")
    p.add_argument("--stride", type=int, choices=range(1, 17), default=1)
    p.add_argument("--slice-stride", type=int, choices=range(1, 9), default=1)
    a = p.parse_args()
    require(
        a.format != "nifti" or len(a.files) == a.stride == a.slice_stride == 1,
        "NIfTI requires one input with unit strides",
    )
    volume = (
        dicom(a.files, a.stride, a.slice_stride, a.format.upper())
        if a.format != "nifti"
        else nifti(a.files[0])
    )
    encoded = json.dumps(volume, separators=(",", ":"), allow_nan=False) + "\n"
    with os.fdopen(os.open(a.output, os.O_CREAT | os.O_EXCL | os.O_WRONLY, 0o600), "w") as out:
        out.write(encoded)
