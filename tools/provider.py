"""Version 1 bridge to IBM Quantum Compute. No network on fixture or credential actions."""

import contextlib
import datetime as dt
import getpass
import hashlib
import importlib.metadata
import json
import logging
import math
import os
import re
import sys
import warnings

VERSION = 1
_active_secret = None


class BridgeError(Exception):
    """Only predefined machine-readable error codes cross the bridge."""


SERVICE = "org.archimedes.quantum.ibm"
NAME = re.compile(r"[A-Za-z0-9_-]{1,128}\Z")


def digest(obj):
    data = json.dumps(obj, sort_keys=True, separators=(",", ":"), allow_nan=False)
    return hashlib.sha256(data.encode()).hexdigest()


def vault():
    if sys.platform == "darwin":
        from keyring.backends.macOS import Keyring
    elif os.name == "nt":
        from keyring.backends.Windows import WinVaultKeyring as Keyring
    else:
        from keyring.backends.SecretService import Keyring
    return Keyring()


def get_token(instance):
    token = os.environ.get("IBM_QUANTUM_TOKEN") or vault().get_password(
        SERVICE, instance
    )
    if not token:
        raise BridgeError("credential_missing")
    global _active_secret
    _active_secret = token
    return token


def instance_name(value):
    if not isinstance(value, str) or not re.fullmatch(
        r"crn:[A-Za-z0-9:/._-]{10,450}", value
    ):
        raise ValueError("supply explicit instance CRN")
    return value


def optional(fn):
    try:
        return fn()
    except Exception:
        return None


def number(v):
    return v if isinstance(v, (float, int)) and math.isfinite(v) else None


def backend_info(b, details):
    if not 1 <= b.num_qubits <= 4096:
        raise ValueError("backend outside display limits")
    status = optional(b.status)
    info = dict(
        backend=b.name,
        qubits=b.num_qubits,
        operational=getattr(status, "operational", None),
        pending_jobs=getattr(status, "pending_jobs", None),
        status_message=getattr(status, "status_msg", None),
    )
    if not details:
        return info
    target = b.target
    props = optional(b.properties)
    stamp = getattr(props, "last_update_date", None)
    cmap = target.build_coupling_map()
    edges = None if cmap is None else sorted([list(x) for x in cmap.get_edges()])
    nodes = []
    for i in range(b.num_qubits):
        q = target.qubit_properties[i] if target.qubit_properties else None
        readout = target["measure"].get((i,)) if "measure" in target else None
        nodes.append(
            dict(
                id=i,
                calibration_dates={
                    k: optional(lambda k=k: props.qubit_property(i, k)[1].isoformat())
                    for k in ("T1", "T2", "readout_error")
                }
                if props
                else {},
                t1_s=number(getattr(q, "t1", None)),
                t2_s=number(getattr(q, "t2", None)),
                readout_error=number(getattr(readout, "error", None)),
            )
        )
    gates = [
        {
            "gate": name,
            "edge": list(q),
            "error": number(v.error),
            "calibration": optional(
                lambda: props.gate_property(name, list(q), "gate_error")[1].isoformat()
            )
            if props
            else None,
        }
        for name in sorted(target.operation_names)
        for q, v in target[name].items()
        if q and len(q) == 2 and v is not None
    ]
    info.update(
        nodes=nodes,
        edges=edges,
        gate_errors=gates,
        layout="connectivity graph",
        instructions=sorted(target.operation_names),
        calibration=stamp.isoformat() if stamp else None,
    )
    return info


def prepare(b, req, instance, plan):
    import qiskit
    from qiskit import qasm2, qasm3
    from qiskit.transpiler import generate_preset_pass_manager

    original = qasm2.loads(
        req["qasm"], custom_instructions=qasm2.LEGACY_CUSTOM_INSTRUCTIONS
    )
    n = original.num_qubits
    shots, level = req["shots"], req["optimization"]
    if not (
        1 <= n <= min(10, b.num_qubits)
        and 1 <= shots <= 256
        and level in range(4)
        and len(original.data) <= 256
    ):
        raise ValueError("outside hardware limits")
    circuit = original.copy()
    measured = set()
    for inst in circuit.data:
        if inst.operation.name == "measure":
            q, c = (
                circuit.find_bit(inst.qubits[0]).index,
                circuit.find_bit(inst.clbits[0]).index,
            )
            if q != c or c in measured:
                raise ValueError("same-index terminal measurements required")
            measured.add(c)
        elif measured:
            raise ValueError("hardware workbench accepts terminal measurements only")
    if measured and measured != set(range(n)):
        raise ValueError("explicit measurements must cover register")
    if not measured:
        for q in range(n):
            circuit.measure(q, q)
    isa = generate_preset_pass_manager(
        backend=b, optimization_level=level, seed_transpiler=7
    ).run(circuit)
    mapping = list(isa.layout.final_index_layout(filter_ancillas=True))
    readout = {
        isa.find_bit(i.clbits[0]).index: isa.find_bit(i.qubits[0]).index
        for i in isa.data
        if i.operation.name == "measure"
    }
    if (
        [readout.get(i) for i in range(n)] != mapping
        or isa.depth() > 512
        or len(isa.data) > 2048
    ):
        raise ValueError("mapping or ISA limits")
    detail = backend_info(b, True)
    binding = dict(
        provider="IBM Quantum Compute",
        instance=instance,
        plan=plan,
        backend=b.name,
        original_qasm=req["qasm"],
        logical_digest=hashlib.sha256(req["qasm"].encode()).hexdigest(),
        original_depth=original.depth(),
        original_gates=dict(original.count_ops()),
        qubits=n,
        original_two_qubit=sum(len(i.qubits) == 2 for i in original.data),
        final_readout="existing terminal Z"
        if measured
        else "append terminal Z on all wires",
        depth=isa.depth(),
        physical_qasm=qasm3.dumps(isa),
        gates=dict(isa.count_ops()),
        two_qubit=sum(len(i.qubits) == 2 for i in isa.data),
        logical_to_physical=mapping,
        cbit_to_physical=mapping,
        shots=shots,
        optimization=level,
        seed_transpiler=7,
        versions={
            "qiskit": qiskit.__version__,
            "runtime": importlib.metadata.version("qiskit-ibm-runtime"),
        },
        calibration=detail["calibration"],
        mode="single job",
        primitive="Sampler",
    )
    return isa, dict(binding=binding, digest=digest(binding), backend_metadata=detail)


def transport_limits():
    # Runtime's retry policy includes POST. Scope this guard to our isolated bridge.
    import requests
    from urllib3.util.retry import Retry

    from urllib.parse import urlsplit

    dispatched = False
    original = requests.adapters.HTTPAdapter.send

    def bounded(adapter, request, **kw):
        nonlocal dispatched
        if request.method == "POST" and urlsplit(request.url).path.rstrip("/").endswith(
            "/jobs"
        ):
            if dispatched:
                raise BridgeError("duplicate_dispatch")
            dispatched = True
        adapter.max_retries = Retry(total=0, connect=0, read=0, redirect=0, status=0)
        kw["timeout"] = (5, 25)
        return original(adapter, request, **kw)

    requests.adapters.HTTPAdapter.send = bounded
    send = requests.Session.send

    def no_redirect(session, request, **kw):
        if request.method == "POST":
            kw["allow_redirects"] = False
        return send(session, request, **kw)

    requests.Session.send = no_redirect


def run(req):
    if req.get("version") != VERSION:
        raise ValueError("bridge version")
    action = req["action"]
    if action == "fixture":
        from qiskit_ibm_runtime.fake_provider import FakeManilaV2

        _, reply = prepare(FakeManilaV2(), req, "OFFLINE REFERENCE", "fixture")
        return dict(origin="OFFLINE SDK FIXTURE", **reply)
    if action == "doctor":
        versions = {
            k: optional(lambda k=k: importlib.metadata.version(k))
            for k in ("qiskit", "qiskit-ibm-runtime", "keyring")
        }
        return {"packages": versions, "network": "disabled"}
    instance = instance_name(req["instance"])
    if action in ("configure", "remove"):
        store = vault()
        if action == "remove":
            if store.get_password(SERVICE, instance) is not None:
                store.delete_password(SERVICE, instance)
        else:
            with (
                open("CONOUT$" if os.name == "nt" else "/dev/tty", "w") as tty,
                warnings.catch_warnings(),
            ):
                warnings.simplefilter("error", getpass.GetPassWarning)
                token = getpass.getpass("IBM API key (hidden): ", stream=tty)
            if not token or not token.isascii() or len(token) > 2048:
                raise ValueError("invalid credential")
            store.set_password(SERVICE, instance, token)
        return {"stored": action == "configure"}
    transport_limits()
    from qiskit_ibm_runtime import QiskitRuntimeService, Sampler

    s = QiskitRuntimeService(
        channel="ibm_quantum_platform", token=get_token(instance), instance=instance
    )
    if action in ("connect", "backends"):
        available = s.backends(instance=instance, simulator=False, include_mocks=False)
        return dict(
            origin="IBM PROVIDER METADATA",
            backends=[backend_info(b, False) for b in available if not b.is_mock],
            usage=optional(s.usage),
            instances=[
                {k: r.get(k) for k in ("crn", "name", "plan")} for r in s.instances()
            ],
        )
    if action == "reconcile":
        jobs = s.jobs(
            limit=2,
            instance=instance,
            backend_name=req["backend"],
            job_tags=[req["tag"]],
        )
        if len(jobs) != 1:
            raise BridgeError("no_unique_receipt")
        return {"job": jobs[0].job_id()}
    if action in ("status", "results", "cancel"):
        job = s.job(req["job"])
        b = job.backend()
        if (
            job.instance != instance
            or b.name != req["backend"]
            or b.is_mock
            or b.configuration().simulator
        ):
            raise ValueError("job identity mismatch")
        if action == "cancel":
            job.cancel()
        state = str(job.status()).upper().rsplit(".", 1)[-1]
        metrics = optional(job.metrics) or {}
        reply = dict(
            job=job.job_id(),
            backend=b.name,
            status=state,
            usage=metrics.get("usage"),
            timestamps=metrics.get("timestamps"),
            reason_code=getattr(job, "_reason_code", None)
            if state == "ERROR"
            else None,
        )
        if state in ("ERROR", "CANCELLED", "DONE"):
            reply["resource_units"] = number(
                optional(lambda: job.usage(resource_units=True))
            )
        if state == "ERROR":
            # SDK messages can contain traces and request content. Return only its error code.
            reply["error_category"] = "Provider job failed"
        if action == "results":
            if state != "DONE":
                raise BridgeError("job_pending")
            bits = job.result(timeout=20)[0].data.c
            if not (1 <= bits.num_shots <= 4096 and 1 <= bits.num_bits <= 10):
                raise ValueError("unexpected result dimensions")
            reply.update(
                counts=bits.get_counts(),
                retrieved=dt.datetime.now(dt.timezone.utc).isoformat(),
                origin="PHYSICAL QUANTUM HARDWARE",
            )
            if req.get("raw_bits"):
                reply["raw_measurements"] = bits.get_bitstrings()
        return reply
    if not NAME.fullmatch(req["backend"]):
        raise ValueError("backend name")
    b = s.backend(req["backend"], instance=instance)
    if b.configuration().simulator or b.is_mock:
        raise ValueError("physical backend required")
    if action == "topology":
        return backend_info(b, True)
    plan = next(
        (i.get("plan") for i in s.instances() if i.get("crn") == instance), None
    )
    isa, preparation = prepare(b, req, instance, plan)
    if action == "prepare":
        return dict(
            origin="IBM PROVIDER PREPARATION", usage=optional(s.usage), **preparation
        )
    if (
        action != "submit"
        or req.get("approval") != preparation["digest"]
        or not req.get("tag")
    ):
        raise BridgeError("approval_changed")
    if plan != "open" and req.get("paid_approval") != preparation["digest"]:
        raise ValueError("paid approval required")
    sampler = Sampler(mode=b, options={"environment": {"job_tags": [req["tag"]]}})
    job = sampler.run([isa], shots=req["shots"])
    return {"job": job.job_id()}


if __name__ == "__main__":
    logging.disable(logging.CRITICAL)
    warnings.filterwarnings("ignore")
    try:
        request = json.load(sys.stdin)
        with (
            open(os.devnull, "w") as silent,
            contextlib.redirect_stdout(silent),
            contextlib.redirect_stderr(silent),
        ):
            reply = run(request)
        payload = json.dumps(
            {"version": VERSION, "data": reply}, allow_nan=False, default=str
        )
        if _active_secret and _active_secret in payload:
            raise BridgeError("sensitive_reply")
        print(payload)
    except BridgeError as error:
        print(json.dumps({"version": VERSION, "error": str(error)}))
    except Exception as error:
        # Exception text may contain a token, HTTP header, URL or private account data.
        print(json.dumps({"version": VERSION, "error": type(error).__name__}))
        sys.exit(1)
