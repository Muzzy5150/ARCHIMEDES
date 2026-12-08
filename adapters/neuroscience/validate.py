"""Independent subthreshold and delay tests for the optional fly engine."""

import numpy as np
from scipy.sparse import csr_matrix
from brian2 import (
    NeuronGroup,
    StateMonitor,
    Network,
    defaultclock,
    prefs,
    start_scope,
    ms,
    mV,
)
from fly import Brain, DT

start_scope()
prefs.codegen.target = "numpy"
defaultclock.dt = DT * ms
reference = NeuronGroup(
    1, "dv/dt=(-v+g)/(20*ms):volt\ndg/dt=-g/(5*ms):volt", method="exact"
)
reference.g = 2.75 * mV
record = StateMonitor(reference, "v", record=True, when="end")
Network(reference, record).run(10 * ms)
brain = Brain(csr_matrix((2, 2)))
brain.g[1] = 2.75
volt = []
for _ in range(100):
    brain.step(None, None)
    volt.append(brain.v[1])
error = np.max(np.abs(np.array(volt) - record.v[0] / mV))
assert error < 1e-11
brain = Brain(csr_matrix(([10], ([0], [1])), shape=(2, 2)))
brain.step(0, None)
for _ in range(17):
    brain.step(None, None)
assert brain.v[1] == 0
brain.step(None, None)
assert brain.v[1] > 0
print(f"Brian2 exact, 100 samples, max voltage difference {error:.12g} mV")
print("Directed event delivered after 18 ticks (1.8 ms).")

# Brian2 independently schedules threshold detection, reset and state integration.
# Apply arriving conductances before integration and current pulses after integration,
# matching the workstation's explicitly discrete clock.
from brian2 import SpikeMonitor, network_operation

for protocol in ((0, 1, 2, 24, 48, 80, 124), (0, 4, 8, 41, 91, 160)):
    start_scope()
    group = NeuronGroup(
        4,
        "dv/dt=(-v+g)/(20*ms):volt\ndg/dt=-g/(5*ms):volt\neligible:integer",
        threshold="v>7*mV and timestep(t,dt)>=eligible",
        reset="v=0*mV;g=0*mV;eligible=timestep(t,dt)+23",
        method="exact",
    )
    edges = [
        (0, 1, 700),
        (1, 2, 720),
        (2, 1, 540),
        (2, 3, 330),
        (0, 3, -510),
        (3, 0, 260),
    ]
    mon = SpikeMonitor(group)
    voltages = StateMonitor(group, "v", record=True, when="end")

    @network_operation(when="start")
    def transmit(t):
        tick = round(float(t / (DT * ms)))
        fired = np.array(mon.i)[np.rint(np.array(mon.t / ms) / DT) == tick - 18]
        for src, dst, w in edges:
            if src in fired and tick >= group.eligible[dst]:
                group.g[dst] += w * 0.275 * mV

    @network_operation(when="after_groups")
    def drive(t):
        tick = round(float(t / (DT * ms)))
        if tick in protocol and tick >= group.eligible[0]:
            group.v[0] += 68.75 * mV

    Network(group, mon, voltages, transmit, drive).run(30 * ms)
    graph = csr_matrix(
        (
            [w for _, _, w in edges],
            ([a for a, _, _ in edges], [b for _, b, _ in edges]),
        ),
        shape=(4, 4),
    )
    brain = Brain(graph)
    observed = []
    times = []
    for tick in range(300):
        spikes = brain.step(0 if tick in protocol else None, None)
        times.extend((tick, int(i)) for i in spikes)
        observed.append(brain.v.copy())
    expected = list(zip(np.rint(mon.t / ms / DT).astype(int), np.asarray(mon.i)))
    assert times == expected, (times, expected)
    err = float(np.max(np.abs(np.array(observed).T - voltages.v / mV)))
    assert err < 1e-10 and len(times) > 12 and any(i == 2 for _, i in times)
    print(
        f"4 cells, 300 ticks, signed recurrent network, {len(times)} spikes matched; maximum {err:.4g} mV"
    )
