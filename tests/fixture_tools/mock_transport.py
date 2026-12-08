#!/usr/bin/env python3
"""Isolated historical writer transport. Ignores interpreter arguments and never opens a socket."""
import hashlib
import json
import os
import sys

request = json.load(sys.stdin)
action = request["action"]
if action == "backends":
    reply = {"instances": [], "backends": []}
elif action in ("prepare","validate"):
    logical = hashlib.sha256(request["qasm"].encode()).hexdigest()
    binding = dict(instance=request["instance"], backend=request["backend"], shots=request["shots"],
                   logical_digest=logical, original_qasm=request["qasm"], plan="open")
    digest = hashlib.sha256(json.dumps(binding, sort_keys=True).encode()).hexdigest()
    reply = dict(binding=binding, digest=digest)
elif action == "submit":
    if request.get("backend") == "mock-uncertain":
        sys.exit(2)
    reply = {"job": "mock-job-" + request["backend"]}
elif action in ("status", "result", "results"):
    reply = {"job":request["job"],"backend":request.get("backend","mock-legacy"),"status":os.getenv("ARCH_TEST_STATUS","DONE"),
             "counts":{"00":4,"11":4},"fixture":"offline synthetic provider"}
    if action == "results":
        # Required by the historical receipt validator. Every record has an explicit mock job identifier.
        reply["origin"] = "PHYSICAL QUANTUM HARDWARE"
else:
    raise ValueError("Unsupported mock operation")
print(json.dumps({"version":1,"data":reply} if request.get("version")==1 else reply))
