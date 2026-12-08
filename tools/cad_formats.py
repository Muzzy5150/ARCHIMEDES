"""Bounded local file adapters. Only regenerated, trusted SVG enters CairoSVG."""

import base64
import hashlib
import io
import json
import math
import sys

MODE = sys.argv[1]
data = sys.stdin.buffer.read(8_000_001 if MODE == "read-dxf" else 32_000_001)
UNITS = {"in": 1, "ft": 2, "mm": 4, "cm": 5, "m": 6}
APP = "ARCHIMEDES_CAD"


def checked(test, msg):
    if not test:
        raise ValueError(msg)


def xy(v):
    checked(len(v) < 3 or abs(v[2]) < 1e-12, "Only planar XY entities are supported")
    return [float(v[0]), float(v[1])]


def read_shape(e):
    t, d = e.dxftype(), e.dxf
    checked(
        tuple(d.get("extrusion", (0, 0, 1))) == (0, 0, 1)
        if d.is_supported("extrusion")
        else True,
        "Unsupported extrusion",
    )
    checked(
        not d.get("thickness", 0) if d.is_supported("thickness") else True,
        "Unsupported entity thickness",
    )
    if t == "LINE":
        return {"Line": [xy(d.start), xy(d.end)]}
    if t == "POINT":
        return {"Point": xy(d.location)}
    if t in ("RAY", "XLINE"):
        a, v = xy(d.start), xy(d.unitvector)
        return {t.capitalize(): [a, [a[0] + v[0], a[1] + v[1]]]}
    if t == "CIRCLE":
        return {"Circle": [xy(d.center), d.radius]}
    if t == "ARC":
        return {
            "Arc": [
                xy(d.center),
                d.radius,
                d.start_angle,
                (d.end_angle - d.start_angle) % 360,
            ]
        }
    if t == "ELLIPSE":
        checked(
            abs(d.end_param - d.start_param - 2 * math.pi) < 1e-8,
            "Partial ellipses unsupported",
        )
        a = xy(d.major_axis)
        return {
            "Ellipse": [
                xy(d.center),
                math.hypot(*a),
                math.hypot(*a) * d.ratio,
                math.degrees(math.atan2(a[1], a[0])),
            ]
        }
    if t == "LWPOLYLINE":
        checked(
            not e.has_arc and not e.has_width and not d.elevation,
            "Bulges, variable widths and elevation unsupported",
        )
        return {
            "Polygon" if e.closed else "Polyline": [xy(p) for p in e.get_points("xy")]
        }
    if t == "TEXT":
        checked(
            not d.halign
            and not d.valign
            and not d.oblique
            and d.width == 1
            and not d.text_generation_flag,
            "Unsupported text alignment or distortion",
        )
        return {"Text": [xy(d.insert), d.height, d.rotation, d.text]}
    if t == "DIMENSION":
        checked(
            d.dimtype & 7 == 1 and d.get("text", "<>") in ("", "<>"),
            "Only aligned dimensions without overrides supported",
        )
        a, b, c = xy(d.defpoint2), xy(d.defpoint3), xy(d.defpoint)
        dx, dy = b[0] - a[0], b[1] - a[1]
        return {
            "Dimension": [
                a,
                b,
                ((c[1] - a[1]) * dx - (c[0] - a[0]) * dy) / math.hypot(dx, dy),
            ]
        }
    raise ValueError(f"Unsupported DXF entity {t}")


def fingerprint(shape):
    def normalized(v):
        if isinstance(v, dict):
            return {k: normalized(w) for k, w in v.items()}
        if isinstance(v, list):
            return [normalized(i) for i in v]
        if isinstance(v, (int, float)):
            return format(float(v), ".13g")
        return v

    return hashlib.sha256(
        json.dumps(normalized(shape), sort_keys=True).encode()
    ).hexdigest()


def emit(m, shape, layer, render=True):
    kind, v = next(iter(shape.items()))
    opts = {"dxfattribs": {"layer": layer}}
    if kind == "Line":
        e = m.add_line(*v, **opts)
    elif kind == "Point":
        e = m.add_point(v, **opts)
    elif kind in ("Ray", "Xline"):
        a, b = v
        e = (m.add_ray if kind == "Ray" else m.add_xline)(
            a, (b[0] - a[0], b[1] - a[1]), **opts
        )
    elif kind == "Circle":
        e = m.add_circle(*v, **opts)
    elif kind == "Arc":
        c, r, s, w = v
        e = m.add_arc(c, r, s if w > 0 else s + w, s + w if w > 0 else s, **opts)
    elif kind == "Ellipse":
        c, a, b, t = v
        if b > a:
            a, b, t = b, a, t + 90
        t = math.radians(t)
        e = m.add_ellipse(c, (a * math.cos(t), a * math.sin(t)), b / a, **opts)
    elif kind in ("Rectangle", "Polygon", "Polyline"):
        if kind == "Rectangle":
            a, b = v
            v = [a, (b[0], a[1]), b, (a[0], b[1])]
        e = m.add_lwpolyline(v, close=kind != "Polyline", **opts)
    elif kind == "Text":
        p, h, t, s = v
        e = m.add_text(
            s, dxfattribs=dict(opts["dxfattribs"], insert=p, height=h, rotation=t)
        )
    elif kind == "Dimension":
        a, b, offset = v
        dimension = m.add_aligned_dim(a, b, offset, **opts)
        dimension.dimension.dxf.dimtype = 33
        if render:
            dimension.render()
        e = dimension.dimension
    else:
        raise ValueError(kind)
    return e


def lineweight(weight):
    from ezdxf.lldxf.const import VALID_DXF_LINEWEIGHTS

    return min(VALID_DXF_LINEWEIGHTS, key=lambda w: abs(w - weight * 22))


def write_dxf(model):
    import ezdxf

    doc = ezdxf.new("R2010", setup=True)
    doc.units = UNITS[model["units"]]
    doc.appids.new(APP)
    meta = dict(model, entities=[])
    record = doc.rootdict.add_xrecord(APP)
    packed = json.dumps(meta, ensure_ascii=True)
    record.extend((1, packed[i : i + 180]) for i in range(0, len(packed), 180))
    m = doc.modelspace()
    for l in model["layers"]:
        name = l["name"]
        layer = doc.layers.get(name) if name in doc.layers else doc.layers.new(name)
        layer.rgb = tuple(l["color"])
        layer.dxf.lineweight = lineweight(l["weight"])
        layer.dxf.linetype = "DASHED" if l["dashed"] else "Continuous"
        if not l["visible"]:
            layer.off()
        if l["locked"]:
            layer.lock()
    for item in model["entities"]:
        e = emit(m, item["shape"], item["layer"])
        packed = json.dumps(
            [item["id"], item["shape"], fingerprint(read_shape(e))], ensure_ascii=True
        )
        e.set_xdata(
            APP, [(1000, packed[i : i + 180]) for i in range(0, len(packed), 180)]
        )
    out = io.StringIO()
    doc.write(out)
    return out.getvalue()


def read_dxf(raw):
    import ezdxf

    checked(
        len(raw) <= 8_000_000 and raw.count(b"\n") <= 400000, "DXF byte or tag limit"
    )
    doc = ezdxf.read(io.StringIO(raw.decode("utf-8-sig")))
    m = doc.modelspace()
    checked(len(m) <= 4096 and len(doc.layers) <= 128, "DXF model limit")
    for layout in doc.layouts:
        if layout.name != "Model":
            checked(
                all(e.dxftype() == "VIEWPORT" for e in layout),
                "Paper-space geometry unsupported",
            )
    unit = next((u for u, c in UNITS.items() if c == doc.units), None)
    checked(unit is not None, "Explicit supported DXF INSUNITS required")
    model = dict(
        version=2,
        entities=[],
        layers=[],
        active="0",
        next_id=1,
        units=unit,
        origin=[0, 0],
        precision=3,
        camera=None,
        description="",
        source="Imported model-space DXF",
        dossier=None,
    )
    if APP in doc.rootdict:
        model = json.loads(
            "".join(t.value for t in doc.rootdict[APP].tags if t.code == 1)
        )
        model.update(entities=[], units=unit)
    prev = {l["name"]: l for l in model["layers"]}
    model["layers"] = []
    ids = set()
    used = {e.dxf.layer for e in m}
    from ezdxf.colors import aci2rgb

    for layer in doc.layers:
        name = layer.dxf.name
        if prev and name not in used and name not in prev:
            continue
        if not prev and name == "Defpoints" and name not in used:
            continue
        lt = layer.dxf.linetype.lower()
        checked(lt in ("continuous", "dashed"), "Unsupported layer line type " + lt)
        rgb = layer.rgb or aci2rgb(abs(layer.color))
        weight = layer.dxf.lineweight
        old = prev.get(name, {})
        if old and weight == lineweight(old["weight"]):
            w = old["weight"]
        else:
            w = 1 if weight < 0 else max(0.25, weight / 22)
        model["layers"].append(
            dict(
                name=name,
                color=list(rgb),
                locked=layer.is_locked(),
                visible=layer.is_on() and not layer.is_frozen(),
                weight=w,
                dashed=lt == "dashed",
            )
        )
    scratch = ezdxf.new("R2010").modelspace()
    for e in m:
        checked(
            e.dxf.color == 256
            and not e.dxf.hasattr("true_color")
            and e.dxf.linetype.upper() == "BYLAYER"
            and e.dxf.lineweight == -1,
            "Per-entity overrides unsupported",
        )
        shape = read_shape(e)
        ident = None
        if e.has_xdata(APP):
            ident, original, mark = json.loads(
                "".join(t.value for t in e.get_xdata(APP) if t.code == 1000)
            )
            if fingerprint(shape) == mark:
                candidate = emit(scratch, original, e.dxf.layer, False)
                if fingerprint(read_shape(candidate)) == mark:
                    shape = original
                scratch.delete_entity(candidate)
        if ident is None:
            ident = model["next_id"]
            model["next_id"] += 1
        checked(ident not in ids, "Duplicate entity ID")
        ids.add(ident)
        model["entities"].append(dict(id=ident, shape=shape, layer=e.dxf.layer))
    model["next_id"] = max([model["next_id"], *(i + 1 for i in ids)])
    return model


try:
    if MODE == "write-dxf":
        sys.stdout.write(write_dxf(json.loads(data)))
    elif MODE == "read-dxf":
        print(json.dumps(read_dxf(data)))
    else:
        if sys.platform == "darwin":
            import os

            os.environ.setdefault(
                "DYLD_FALLBACK_LIBRARY_PATH",
                "/opt/homebrew/opt/cairo/lib:/usr/local/opt/cairo/lib:/usr/local/lib:/usr/lib",
            )
        import cairosvg
        import xml.etree.ElementTree as ET

        box = list(map(float, ET.fromstring(data).attrib["viewBox"].split()))
        if MODE == "png":
            ratio = 1200 / max(box[2:])
            out = cairosvg.svg2png(
                bytestring=data,
                output_width=max(1, round(box[2] * ratio)),
                output_height=max(1, round(box[3] * ratio)),
            )
        else:
            root = ET.fromstring(data)
            checked(
                max(float(root.attrib[k][:-2]) for k in ("width", "height")) < 5000,
                "PDF page exceeds five metres; use SVG",
            )
            out = cairosvg.svg2pdf(bytestring=data)
        print(base64.b64encode(out).decode())
except Exception as exc:
    sys.exit(f"CAD {MODE}: {type(exc).__name__}: {str(exc)[:240]}")
