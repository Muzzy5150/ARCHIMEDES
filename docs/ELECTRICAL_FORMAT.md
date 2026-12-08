# Circuit documents and numerical models

A native circuit is a UTF-8 JSON document with `version: 1`. Export a complete editable example with `archimedes electrical convert divider divider.json`. The schematic and solver consume the same explicit topology.

| Field | Meaning |
|---|---|
| name, nodes | Display title and named junctions. Each junction has a stable ASCII ID and integer drawing coordinates x and y from −100 to 100. Node 0 is the potential reference. |
| parts | Ordered components. Each has a unique uppercase ID, electrical terminal references a and b and a numeric SI value. M has a control gate. O has control and minus input references. |
| probe | ID of the node measured by CH2 relative to node 0. CH1 measures V1 from a to b. |
| drive, hz, offset, duty, phase | Generator waveform enum, frequency in Hz, offset in V, high-time fraction and initial phase in degrees. Drives are Dc, Sine, Square, Triangle and Pulse. |
| span, samples | Acquisition duration in seconds and number of evenly spaced solved samples. The first sample occurs at Δt and the last at span. |

Node IDs are the electrical nets. A two-terminal connection is identified by component ID and terminal a or b. Drawing position and numerical matrix row numbers are independent of the node ID. Wires are branches with their own W identifiers. Each document has independent history and recovery. A portable project excludes editor history. Loading and storing use bounded reads and atomic writes. Native files reject unknown fields and invalid references.

## Supported component models

| ID prefix | Model and parameter |
|---|---|
| R | Positive ohmic resistance, 1 mΩ–10 GΩ. Iab = (Va−Vb)/R. |
| C | Ideal capacitance, 1 pF–1 kF. Open at DC. AC admittance jωC. |
| L | Ideal inductance, 1 pH–1 kH. Short at DC. AC impedance jωL. |
| V | Ideal independent voltage from a to b, absolute value ≤ 100 kV. V1 is the waveform generator. |
| I | Ideal independent current directed from a to b, absolute value ≤ 100 kA. |
| W | Ideal wire, zero voltage drop. It introduces a branch-current unknown. Redundant loops of ideal constraints may be singular. |
| D | Continuous piecewise-linear diode. Forward knee 0.05–10 V, on-slope 1 S, off-slope 1 nS. The LED experiment uses a higher knee. |
| M | Gate-controlled drain-to-source resistance. Source is b. Below threshold Roff = 1 GΩ. At or above threshold Ron = 10 Ω. Threshold range 0.05–10 V. |
| O | Ideal feedback op-amp constraint. V(control) = V(minus), both input currents are zero. Unlimited output voltage and current. Terminals a and b are the output port and return. Value is zero. |

A typed scalar accepts decimal, scientific notation or a suffix from p, n, u, m, k, meg and g. Following SPICE convention, case-insensitive M means milli. Use meg for mega. Native JSON stores the resulting numeric SI value. The differential voltage and positive branch current both follow a to b; signed power is their product. Negative power denotes delivery to the rest of the circuit.

## Solving and instruments

Modified nodal analysis adds one current unknown per independent voltage source, wire, inductor or op-amp output. A complex dense matrix with partial pivoting solves the linear system. Replacing the reference-node equation enforces ground. Magnitudes of pivots at or below 10⁻¹⁵ or solutions at or above 10¹⁶ trigger a diagnostic. These limits describe the implementation's numerical envelope.

DC solving uses nominal sources, an open capacitor and a short inductor. AC solves 121 logarithmically spaced frequencies from 1 Hz through 1 MHz with a unit V1 phasor and all other independent small-signal sources zero. Nonlinear AC bias linearization is outside the supported subset. Transient analysis uses implicit backward Euler with Δt = span/samples and zero capacitor voltage and inductor current. It is first-order accurate and introduces numerical damping. Check convergence at smaller steps, especially at resonance and switching edges. Nonlinear analysis iterates the piecewise-linear states, accepting a result only after all active regions agree with the calculated voltages. An unresolved state after 16 solves per sample returns an error.

RMS is computed from acquired samples. Linear interpolation locates level crossings. A time-limited record may contain insufficient cycles for a frequency estimate. FFT bins use k/(NΔt). The periodic Hann window is 0.5−0.5 cos(2πn/N); the rectangular window uses unit weights. Magnitudes divide by the sum of window weights. Interior positive-frequency bins are doubled. An out-of-band tone can alias into the displayed spectrum. [Independent comparisons](ELECTRICAL_ACCEPTANCE.md)

## Limits and interchange

- Each circuit permits 16 nodes, 32 components and 32 MNA unknowns. Transient acquisition accepts 16–2,048 samples over 1 ns to 10 s and requires matrix dimension³ × samples ≤ 8,000,000. Generator frequency is 1 mHz–10 MHz. These ranges bound computation; a coarse sampling rate can still alias the waveform.
- Circuit inputs are bounded to 64 KiB. SPICE `.cir` accepts a title on line one, whole-line asterisk comments, four-field R, C, L, V and I cards, and a terminating `.end`. Sources are constant numeric values. Node names are case-insensitive on import. SPICE import creates schematic positions. Export requires the supported linear component subset and a DC generator with zero offset. Waveform cards, models, hierarchy and control directives receive explicit errors. The native importer never executes netlist commands.
- SVG and PNG are drawing exports. JSON circuit projects preserve editable topology. A JSON study export separately preserves acquired samples and derived readings. CSV describes the current time record or frequency sweep.
- Digital networks accept up to four primary inputs and 32 single-driver gates. Delays are 1–8 integer ticks. At one timestamp changes are applied together, then affected gates schedule future output updates using transport delay. A D flip-flop samples the settled input vector on an explicit 0→1 clock transition. DFFR adds synchronous active-high reset. History begins at X. Z on a Boolean input behaves as unknown, except when the other inputs determine the result; the buffer can preserve Z. There is no multi-driver bus resolution.
- A network file contains `inputs`, `gates` and `delay`. Each gate has `out`, `gate` and ordered `inputs`. A stimulus file contains `[[tick,{"A":"Zero","B":"One"}], ...]`, with enum strings Zero, One, X or Z. Up to 64 input timestamp groups are accepted through the shell. Digital runs stop after 8,192 processed assignments. Combinational feedback and multiple drivers are rejected. [CPU memory and execution bounds](ARC16.md)
