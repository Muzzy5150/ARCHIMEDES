use anyhow::{Context, Result, bail, ensure};
use serde::Serialize;
use std::collections::BTreeMap;
const OPS: &[&str] = &[
    "HALT", "MOV", "LOAD", "STORE", "ADD", "SUB", "MUL", "AND", "OR", "XOR", "NOT", "SHL", "SHR",
    "CMP", "JMP", "JZ", "JNZ", "JC",
];
pub const PROGRAMS: &[(&str, &str)] = &[
    (
        "arithmetic",
        "MOV R0, 12\nMOV R1, 8\nADD R0, R1\nSTORE R0, [32]\nHALT",
    ),
    (
        "fibonacci",
        "MOV R0, 0\nMOV R1, 1\nMOV R2, 10\nloop: MOV R3, R0\nADD R3, R1\nMOV R0, R1\nMOV R1, R3\nSUB R2, 1\nJNZ loop\nHALT",
    ),
    (
        "sum",
        "MOV R0, 10\nMOV R1, 0\nloop: ADD R1, R0\nSUB R0, 1\nJNZ loop\nSTORE R1, [32]\nHALT",
    ),
    (
        "array",
        "MOV R0, 3\nSTORE R0, [40]\nMOV R0, 7\nSTORE R0, [41]\nMOV R2, 40\nLOAD R1, [R2]\nADD R2, 1\nLOAD R0, [R2]\nADD R0, R1\nHALT",
    ),
    (
        "multiply",
        "MOV R0, 13\nMOV R1, 9\nMOV R2, 0\nloop: ADD R2, R0\nSUB R1, 1\nJNZ loop\nHALT",
    ),
    (
        "branch",
        "MOV R0, 9\nCMP R0, 9\nJZ equal\nMOV R1, 0\nHALT\nequal: MOV R1, 1\nHALT",
    ),
    (
        "copy",
        "MOV R0, 42\nSTORE R0, [32]\nLOAD R1, [32]\nSTORE R1, [33]\nHALT",
    ),
    (
        "bits",
        "MOV R0, 0x00f0\nXOR R0, 0x33\nSHL R0, 1\nAND R0, 255\nHALT",
    ),
];
#[derive(Clone, Serialize)]
pub struct Program {
    pub words: Vec<[u16; 2]>,
    pub lines: Vec<String>,
}
fn reg(s: &str) -> Option<usize> {
    (s.len() == 2 && s.as_bytes()[0] == b'R' && (b'0'..=b'7').contains(&s.as_bytes()[1]))
        .then(|| (s.as_bytes()[1] - b'0') as usize)
}
fn literal(s: &str) -> Result<u16> {
    if let Some(h) = s.strip_prefix("0X") {
        Ok(u16::from_str_radix(h, 16)?)
    } else {
        Ok(s.parse()?)
    }
}
fn encode(line: &str, symbols: &BTreeMap<String, u16>) -> Result<[u16; 2]> {
    let normalized = line.to_ascii_uppercase().replace(',', " ");
    let fields: Vec<_> = normalized.split_whitespace().collect();
    let opcode = fields.first().copied().context("Missing opcode")?;
    let op = OPS
        .iter()
        .position(|s| *s == opcode)
        .context("Unknown opcode")?;
    let mut dst = 0;
    let mut mode = 0;
    let mut arg = 0;
    match op {
        0 => ensure!(fields.len() == 1, "HALT takes no operands"),
        14.. => {
            ensure!(fields.len() == 2, "Expected target");
            arg = if let Some(n) = symbols.get(fields[1]) {
                *n
            } else {
                literal(fields[1])?
            }
        }
        _ => {
            let unary = op == 10;
            ensure!(
                fields.len() == if unary { 2 } else { 3 },
                "Incorrect operand count"
            );
            dst = reg(fields[1]).context("Expected R0–R7")?;
            if !unary {
                let operand = if matches!(op, 2 | 3) {
                    fields[2]
                        .strip_prefix('[')
                        .and_then(|s| s.strip_suffix(']'))
                        .context("Expected [address] or [register]")?
                } else {
                    fields[2]
                };
                if let Some(r) = reg(operand) {
                    mode = 1;
                    arg = r as u16
                } else {
                    arg = literal(operand)?;
                }
                if matches!(op, 2 | 3) && mode == 0 {
                    ensure!(arg < 256, "Address must be 0–255")
                }
            }
        }
    }
    Ok([((op as u16) << 11) | ((dst as u16) << 8) | (mode << 7), arg])
}
pub fn assemble(text: &str) -> Result<Program> {
    ensure!(
        text.len() <= 16384
            && text
                .chars()
                .all(|x| x.is_ascii_graphic() || matches!(x, ' ' | '\t' | '\n' | '\r')),
        "Invalid or oversized assembly"
    );
    let mut labels = BTreeMap::new();
    let mut lines = vec![];
    let mut numbers = vec![];
    for (i, raw) in text.lines().enumerate() {
        let mut s = raw.split('#').next().unwrap().trim();
        if s.is_empty() {
            continue;
        }
        if let Some((name, tail)) = s.split_once(':') {
            ensure!(
                super::circuit::ident(name)
                    && name.as_bytes()[0].is_ascii_alphabetic()
                    && labels
                        .insert(name.to_ascii_uppercase(), lines.len() as u16)
                        .is_none(),
                "Invalid label on line {}",
                i + 1
            );
            s = tail.trim();
        }
        if !s.is_empty() {
            ensure!(
                lines.len() < 256 && s.len() <= 100,
                "Program or line length limit"
            );
            lines.push(s.to_string());
            numbers.push(i + 1)
        }
    }
    ensure!(!lines.is_empty(), "Empty program");
    let mut words = vec![];
    for (s, i) in lines.iter().zip(numbers) {
        let w = encode(s, &labels).with_context(|| format!("Assembly line {i}"))?;
        ensure!(
            w[0] >> 11 < 14 || (w[1] as usize) < lines.len(),
            "Invalid branch target on line {i}"
        );
        words.push(w)
    }
    Ok(Program { words, lines })
}
#[derive(Default, Clone, Copy, Serialize)]
pub struct Flags {
    pub zero: bool,
    pub negative: bool,
    pub carry: bool,
}
#[derive(Clone, Serialize)]
pub struct Retired {
    pub pc: usize,
    pub ir: [u16; 2],
    pub next_pc: usize,
    pub registers: [u16; 8],
    pub flags: Flags,
    pub bus: Option<(String, u16, u16)>,
}
pub struct Cpu {
    pub program: Program,
    pub regs: [u16; 8],
    pub pc: usize,
    pub flags: Flags,
    pub memory: [u16; 256],
    pub trace: Vec<Retired>,
    pub halted: bool,
}
impl Cpu {
    pub fn new(p: Program) -> Self {
        Self {
            program: p,
            regs: [0; 8],
            pc: 0,
            flags: Flags::default(),
            memory: [0; 256],
            trace: vec![],
            halted: false,
        }
    }
    pub fn step(&mut self) -> Result<()> {
        ensure!(!self.halted, "Processor halted");
        ensure!(self.trace.len() < 4096, "4096-instruction budget reached");
        let pc = self.pc;
        let ir = *self
            .program
            .words
            .get(pc)
            .context("Fetch outside program ROM")?;
        let op = usize::from(ir[0] >> 11);
        let dst = usize::from((ir[0] >> 8) & 7);
        let arg = if ir[0] & 128 != 0 {
            *self
                .regs
                .get(ir[1] as usize)
                .context("Invalid register encoding")?
        } else {
            ir[1]
        };
        let a = self.regs[dst];
        let mut next = pc + 1;
        let mut bus = None;
        match op {
            0 => self.halted = true,
            1 => self.regs[dst] = arg,
            2 | 3 => {
                let m = self
                    .memory
                    .get_mut(usize::from(arg))
                    .context("Address outside 256-word RAM")?;
                if op == 2 {
                    self.regs[dst] = *m
                } else {
                    *m = a
                };
                bus = Some((if op == 2 { "READ" } else { "WRITE" }.into(), arg, *m));
            }
            4..=13 => {
                let (v, carry) = match op {
                    4 => a.overflowing_add(arg),
                    5 | 13 => (a.wrapping_sub(arg), a >= arg),
                    6 => a.overflowing_mul(arg),
                    7 => (a & arg, false),
                    8 => (a | arg, false),
                    9 => (a ^ arg, false),
                    10 => (!a, false),
                    11 | 12 => {
                        ensure!(arg <= 15, "Shift count outside 0–15");
                        if op == 11 {
                            (a << arg, arg > 0 && a >> (16 - arg) & 1 != 0)
                        } else {
                            (a >> arg, arg > 0 && (a >> (arg - 1)) & 1 != 0)
                        }
                    }
                    _ => unreachable!(),
                };
                self.flags = Flags {
                    zero: v == 0,
                    negative: v & 0x8000 != 0,
                    carry,
                };
                if op != 13 {
                    self.regs[dst] = v
                }
            }
            14..=17 => {
                if op == 14
                    || op == 15 && self.flags.zero
                    || op == 16 && !self.flags.zero
                    || op == 17 && self.flags.carry
                {
                    next = arg as usize
                }
            }
            _ => bail!("Invalid instruction"),
        };
        self.pc = next;
        self.trace.push(Retired {
            pc,
            ir,
            next_pc: next,
            registers: self.regs,
            flags: self.flags,
            bus,
        });
        Ok(())
    }
    pub fn run(&mut self, budget: usize, breakpoint: Option<usize>) -> Result<()> {
        ensure!(
            (1..=4096).contains(&budget),
            "Instruction budget must be 1–4096"
        );
        for i in 0..budget {
            if self.halted || i > 0 && Some(self.pc) == breakpoint {
                break;
            }
            self.step()?
        }
        Ok(())
    }
    pub fn report(&self) -> serde_json::Value {
        serde_json::json!({"model":"ARC16 instruction-level v1","registers":self.regs,"flags":self.flags,"pc":self.pc,"halted":self.halted,"data_words":self.memory.as_slice(),"trace":self.trace,"program":self.program})
    }
}
pub fn source(name: &str) -> Result<String> {
    if let Some((_, s)) = PROGRAMS.iter().find(|(n, _)| *n == name) {
        return Ok((*s).into());
    }
    Ok(String::from_utf8(crate::geometry::read_limited(
        std::path::Path::new(name),
        16384,
    )?)?)
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn rejects_separator_only_instructions() {
        for source in [",", ", ,", "start: , # comment", "MOV R0, 1\n,\nHALT"] {
            let err = assemble(source).err().expect("Malformed assembly accepted");
            assert!(format!("{err:#}").contains("Missing opcode"));
        }
        assert_eq!(assemble("ADD R2,R1").unwrap().words[0], [0x2280, 1]);
    }

    #[test]
    fn results() {
        for ((_, s), (r, n)) in PROGRAMS.iter().zip([
            (0, 20),
            (0, 55),
            (1, 55),
            (0, 10),
            (2, 117),
            (1, 1),
            (1, 42),
            (0, 134),
        ]) {
            let mut c = Cpu::new(assemble(s).unwrap());
            c.run(256, None).unwrap();
            assert!(c.halted);
            assert_eq!(c.regs[r], n)
        }
        assert_eq!(assemble("ADD R2,R1").unwrap().words[0], [0x2280, 1]);
        assert!(assemble("LOAD R0,[256]").is_err());
        let mut c = Cpu::new(assemble("MOV R0,65535\nADD R0,1\nHALT").unwrap());
        c.run(4, None).unwrap();
        assert!(c.flags.zero && c.flags.carry);
    }
}
