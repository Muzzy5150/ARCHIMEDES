# Electrical Laboratory

Start with `archimedes electrical`. The upper drawing and the lower oscilloscope belong to the same circuit. Brass is the differential voltage across V1. Green is the voltage at the selected node relative to ground. The DC register solves a separate steady operating point using each source's nominal value. The readings are simulated.

## A first measurement

1. Click **Blank**. Node **0** is the reference. Choose **V**, click a new input junction, then click ground. This creates a positive 5 V supply at the first terminal.
2. Choose **R**. Click the input junction and a new output position. Connect a second resistor from the output to ground. The default resistors are both 1 kΩ.
3. Choose **Pick** and click the output junction. The DC register reads **2.50000 V**. Changing the lower resistor with `:el set R2 2k` raises the output to 3.33333 V. **Undo** returns to the equal divider.
4. Save the editable project with `:el save divider.json`. Export separate vector or raster drawings with `:el export divider.svg` or `:el export divider.png`. The drawing page exports the schematic. The scope page exports the waveform to PNG.

The same circuit can be entered at the command register. Each line is one command.

```text
:el blank
:el node vin -5 3
:el node tap 4 3
:el add V1 vin 0 5
:el add R1 vin tap 1k
:el add R2 tap 0 1k
:el set probe tap
```

Two endpoint clicks connect a component by node ID. A crossing without a shared node has no electrical effect. Escape cancels an unfinished connection. **Pick** selects a component or a node probe. **Wire** creates an ideal zero-volt branch. Use a common named junction to fan out. The grid is schematic space. Its spacing has no electrical length or delay.

| Editor action | Command |
|---|---|
| Open an example or project in a new tab | `:el example bridge`, `:el open my-circuit.json`, `:el open network.cir` |
| Switch document | `:el tab 1` (one-based). Each document retains its own edit history. |
| Browse built-in circuits | **Next circuit**, `:el next` or `:el previous` |
| Move a junction | `:el move tap 3 4`; all connected terminals follow |
| Swap a branch’s terminal order | `:el reverse R1`; source polarity and measured current sign follow the new order |
| Copy a component with new terminals | `:el select R1`, `:el copy`, `:el paste R3 tap 0` |
| Delete and restore | `:el delete R3`, `:el undo`, `:el redo` |
| Change the drawing view | `:el zoom 1.5`, `:el pan 2 -1` or scroll over the sheet |
| Save another copy or explicitly replace | `:el save NEW.json`, `:el replace EXISTING.json` |
| Recover work after interruption | `:el recoveries`, then `:el recover ID`. An edit first writes its independent local recovery slot. |
| Close a document | `:el close`. To discard the unsaved in-memory copy, use `:el close confirm`. |

## Analogue experiments and instruments

Open `archimedes electrical analog` for the schematic, equation and model notes. Examples include `ohm`, `series`, `parallel`, `divider`, `bridge`, `rc`, `rl`, `rlc`, `lowpass`, `highpass`, `bandpass`, `rectifier`, `fullwave`, `led`, `follower`, `inverting`, `noninverting` and `switch`. Series resistance and the divider use the same topology. The series RLC resonance and band-pass studies measure the resistor output.

| Instrument | Controls and interpretation |
|---|---|
| Oscilloscope | `archimedes electrical scope`. **Space** repeats or freezes acquisition. **.** takes one acquisition. **[ ]** moves cursor A. `:el cursor 40` selects a sample. Set a second cursor with `:el cursor-b 120` to read Δt and ΔV. `:el gain 2` changes the vertical scale. `:el timezoom 2` and `:el scroll 0.25` choose a horizontal interval. |
| Trigger | `:el trigger rise 0`, `:el trigger fall 1`, `:el trigger off`. A crossing of CH1 anchors the horizontal window within the recorded samples. Zoom in to see the alignment. A missing crossing is labelled. |
| Generator | `:el set drive sine` (also `dc`, `square`, `pulse`, `triangle`). Set V1 for amplitude in volts, `hz`, `offset` in volts, `phase` in degrees and `duty` in fractions of one cycle. Other independent sources remain constant. |
| Acquisition | `:el set span 8m` and `:el set samples 512` set duration and count. Each record starts with zero stored energy. Repeat acquisition advances the generator phase by the record duration and starts a new experiment. |
| Bode | `:el page bode`. The horizontal scale is log₁₀(f/Hz). Inspect 121 gain and phase samples from 1 Hz to 1 MHz. A unit small-signal voltage drives V1. |
| Spectrum | `:el page signals`. Use a power-of-two sample count. `:el window hann` or `:el window rect` chooses the window. The plot gives a single-sided peak-amplitude spectrum in volts. DC and Nyquist have their own normalization. |
| Measurements | DC reports node volts, branch amperes and signed watts. `solve meter` returns extrema, sample RMS, mean, and period/frequency when two rising midlevel crossings exist. RMS includes the DC component. Study JSON includes a signed CH2 midlevel crossing lag in degrees when both channels have crossing periods within 1%. This measures time offset between crossings and can differ from fundamental phase for distorted waveforms. Sparse sampling, nonperiodic transients and spectral leakage affect interpretation. |

For an ideal capacitor charged through a resistor, the analytical step response is V(t) = Vs(1−exp(−t/RC)). Select `rc` and compare the cursor reading at one time constant with 63.2% of the source. Increase the number of samples while preserving the record duration to study integration error. [Circuit models and numerical limits](ELECTRICAL_FORMAT.md) · [OpenStax RC circuits](https://openstax.org/books/university-physics-volume-2/pages/10-5-rc-circuits)

## Logic, processors and devices

Open `archimedes electrical logic` for the five-gate full adder. **Blank** starts an empty graph with primary inputs A, B and C. Choose a gate in the toolbar, then click its input signal names in port order. New outputs become available as ports. Alternatively enter `:el gate SUM XOR A B`. The truth table derives its output columns from the current graph. The timing chart records actual changes at propagation ticks. `:el logic dff`, `:el logic register` and `:el logic counter` demonstrate edge-sensitive storage, a two-bit register and synchronous rollover. `:el delay 2` sets a common gate delay.

Open `archimedes electrical cpu`. Load `:el program fibonacci`, step with **.**, or run to halt with `:el run`. The inspector reports the most recent retired data-bus transaction. `:el memory 32` selects a RAM window. **Space** starts or pauses paced execution. `:el break 4` and `:el speed 4` control stopping and instructions per tick. [ARC16 architecture and assembler](ARC16.md)

The computing archive opens the transistor dossier. Press **I** for the original cross-section and **E** for the switching experiment. The **3D** tab opens a rotatable diagram in Scientific Visualization; **Field** opens an electrostatic dipole. Its glyphs show direction at sample positions. For two opposite charges of 1 nC separated by 1 m, the midpoint field is 71.900 N/C. The original quantum circuit workbench remains available through the classical and quantum computing dossier.

## Research records

Use `:capture Switching run | Notes #switch`, `:notes` and `:read-note ID`. `:electrical-note ID` opens a working copy. `:compare-electrical FIRST SECOND` compares stored RMS readings, common-grid gains or retired processor traces according to the study. `:export-note ID report.md` and `:export-note ID record.json` export stored results. Notes retain the model version and original readings across later edits. The live workbench can export new acquisitions or frequency sweeps, spectra, logic changes and retired instructions as CSV, a schematic as SVG, a schematic or scope as PNG, and complete study records as JSON. Use `:el save NEW.json` for a portable circuit project.

## Shell reference

```sh
archimedes electrical circuit divider
archimedes electrical analog
archimedes electrical instruments
archimedes electrical signals
archimedes electrical semiconductor
archimedes electrical model
archimedes electrical fields
archimedes electrical field 0 0 0 1
archimedes electrical archive
archimedes electrical notes
archimedes electrical open drawing.json
archimedes electrical solve dc divider R2=2k
archimedes electrical solve transient rc samples=1024 > charge.json
archimedes electrical solve ac lowpass > response.json
archimedes electrical solve meter lowpass
archimedes electrical solve fft lowpass samples=256
archimedes electrical convert divider divider.cir
archimedes electrical convert divider.cir imported.json
archimedes electrical truth adder
archimedes electrical timing counter
archimedes electrical events network.json stimulus.json
archimedes electrical assemble fibonacci
archimedes electrical run sum 256 > trace.json
archimedes electrical benchmark
```

The numerical commands run without the TUI. Unknown commands or invalid parameters return a nonzero exit status. The ngspice comparison and historical reference links belong to development and documentation. The installed laboratory operates offline.
