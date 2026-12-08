# ARC16 instruction set and assembler

ARC16 is an original, deterministic, instruction-level teaching machine. The machine has eight 16-bit unsigned registers, a program counter, a zero flag Z, a negative flag N and a carry flag C. Program ROM contains up to 256 instructions. Data RAM contains 256 independently addressable 16-bit words. Reset sets the PC, flags, registers and RAM to zero. Programs can access data RAM only through LOAD and STORE. There are no host calls, devices or mapped host addresses.

## Encoding

Each instruction occupies two 16-bit words. In the first word bits 15…11 hold the opcode, bits 10…8 hold the destination register and bit 7 selects a register source (1) or literal source (0). Bits 6…0 are reserved and emitted as zero. The second word is the operand. For a register source it holds an index from 0 to 7. Branch targets are instruction indices. JSON uses ordered pairs of integer words and is independent of host byte order. The release has no raw binary instruction import or byte-addressed memory interface.

| Opcode | Mnemonic | Effect |
|---:|---|---|
| 0 | HALT | Retire, advance PC and stop. |
| 1 | MOV Rd, src | Copy a literal or register to Rd. Flags unchanged. |
| 2 | LOAD Rd, [addr] | Read one data word into Rd. |
| 3 | STORE Rs, [addr] | Write one register to a data word. |
| 4–6 | ADD, SUB, MUL | Replace Rd with the low 16 bits of the unsigned operation on Rd and src. |
| 7–9 | AND, OR, XOR | Apply bitwise operation to Rd and src. |
| 10 | NOT Rd | Complement all 16 bits. |
| 11–12 | SHL, SHR | Logical shift Rd by 0–15 positions. |
| 13 | CMP Rd, src | Set flags as for subtraction. Preserve Rd. |
| 14–17 | JMP, JZ, JNZ, JC | Jump unconditionally, on Z, on clear Z or on C, respectively. |

Arithmetic, bitwise operations, shifts and comparison update Z from a zero result and N from bit 15. C signals unsigned carry on ADD, an unsigned product above 65535 on MUL, and **no borrow** on SUB and CMP. Shifts place the last bit shifted out in C. A zero-count shift clears C. Logical instructions clear C. MOV, loads, stores, control transfers and halt preserve the flags. Signed overflow has no separate flag. A failing instruction leaves the last retired state available for inspection.

The PC addresses instruction pairs. Fetch reads the pair from ROM, the decoder interprets it, and one step retires a complete instruction. The inspector displays the last data address, direction and data word for LOAD or STORE. A fetch outside the assembled program or a data address above 255 produces an error. The application executes a maximum of 4,096 instructions between resets and bounds the retained trace to that size.

## Assembling a program

```asm
# Sum ten integers and store the result in RAM word 32.
MOV R0, 10
MOV R1, 0
loop: ADD R1, R0
SUB R0, 1
JNZ loop
STORE R1, [32]
HALT
```

Labels are case-insensitive ASCII identifiers and begin with a letter. Use decimal unsigned literals or hexadecimal literals with a `0x` prefix. Registers run from R0 through R7. Branches accept a label or a valid numeric ROM instruction index. Bracketed addresses may be direct (`[32]`) or register-indirect (`[R2]`). Source accepts comments beginning with `#`. The assembler bounds input to 16 KiB, 100 characters per instruction and 256 instructions. It rejects invalid opcodes and unresolved or duplicate symbols.

Run `archimedes electrical assemble sum` to print the encoded words and source statements, or `archimedes electrical run sum 256` to obtain a JSON trace. The example halts after **34 instructions** with R1 and RAM[32] equal to **55**. `ADD R2,R1` encodes as `2280 0001` in hexadecimal.

At the workbench, load an example or local file with `:el program sum` or `:el program path/to/file.asm`. Replace a source line with `:el line 1 MOV R0, 12`. Type a whole short program with `:el asm MOV R0,3 | ADD R0,4 | HALT`. Successful assembly resets execution. A rejected replacement preserves the previous program. **.** steps once, `:el run 100` executes up to 100 instructions, and **Space** toggles paced execution. `:el reset` returns to the power-on state.

| Bundled program | Expected result after HALT |
|---|---|
| arithmetic | R0 = RAM[32] = 20 |
| fibonacci | R0 = 55 |
| sum | R1 = RAM[32] = 55 |
| array | R0 = 10 |
| multiply | R2 = 117 by repeated addition |
| branch | R1 = 1 |
| copy | RAM[32] = RAM[33] = 42 |
| bits | R0 = 134 |

Instruction-level timing, the data bus and the digital gate network have separate semantics. ARC16 has no modeled pipeline stages, cache, branch prediction, stack, instruction-cycle timing or transistor-level execution. [Reference tests](../tests/electrical_reference.py) · [Workstation controls](ELECTRICAL.md)
