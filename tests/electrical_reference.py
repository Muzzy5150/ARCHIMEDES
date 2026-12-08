"""Independent electrical acceptance against analytical cases, a direct DFT and ngspice."""
import cmath
import json
import math
import os
from pathlib import Path
import shutil
import subprocess
import tempfile
import unittest

BIN = Path(__file__).resolve().parents[1] / "target/release/archimedes"
def cli(*args,check=True):
    return subprocess.run([BIN,"electrical",*map(str,args)],text=True,capture_output=True,check=check)
def read(*args):
    return json.loads(cli(*args).stdout)
def solve(mode,name,*args):
    return read("solve",mode,name,*args)

class Electrical(unittest.TestCase):
    def test_dc(self):
        for name in ("divider","parallel","bridge","led","switch","inverting","noninverting","follower"):
            d=solve("dc",name)
            self.assertLess(abs(sum(d["power"].values())),1e-11)
        for name,gain in (("inverting",-2),("noninverting",3),("follower",1)):
            self.assertAlmostEqual(solve("dc",name)["voltage"]["out"],5*gain,places=12)
        self.assertAlmostEqual(solve("dc","parallel")["current"]["V1"],-0.0075,places=13)
        self.assertAlmostEqual(solve("dc","bridge")["current"]["R5"],0,places=14)
        val=solve("dc","led")["current"]["D1"]
        self.assertLess(abs(val-(5-1.8)/1001),2e-9)
        self.assertAlmostEqual(solve("dc","switch")["voltage"]["out"],5*10/1010,places=11)
    def test_transient_refinement(self):
        for name in ("rc","rl"):
            err=[]
            for samples in (256,512,1024):
                d=solve("transient",name,f"samples={samples}")
                e=max(abs(x-(5*math.exp(-t/.001) if name=="rl" else 5*(-math.expm1(-t/.001)))) for t,x in zip(d["time_s"],d["output_v"]))
                err.append(e)
            print(name,"maximum transient voltage errors at 256/512/1024",err)
            self.assertLess(err[2],.008);self.assertGreater(err[0]/err[1],1.95)
    def test_ac(self):
        for name in ("lowpass","highpass","rlc"):
            peak=0.; phase=0.
            for row in solve("ac",name):
                jw=2j*math.pi*row["hz"]
                z=(1/(1+jw*.001) if name=="lowpass" else jw*.001/(1+jw*.001) if name=="highpass" else 40/(40+jw*.01+1/(jw*1e-6)))
                peak=max(peak,abs(row["gain"]-abs(z)));phase=max(phase,abs(row["phase_deg"]-math.degrees(cmath.phase(z))))
            print(name,"gain and phase error",peak,phase)
            self.assertLess(peak,1e-11);self.assertLess(phase,1e-9)
    def test_fft(self):
        args=("drive=sine","hz=117","span=0.016","samples=64")
        t=solve("transient","lowpass",*args)["output_v"]; bins=solve("fft","lowpass",*args);n=len(t)
        win=[0.5-0.5*math.cos(2*math.pi*i/n) for i in range(n)]
        errs=[]
        for k,row in enumerate(bins):
            v=sum(x*w*cmath.exp(-2j*math.pi*k*i/n) for i,(x,w) in enumerate(zip(t,win)))
            errs.append(abs(row["peak_v"]-abs(v)/sum(win)*(1 if k in (0,n//2) else 2)))
            self.assertAlmostEqual(row["hz"],k/.016)
        print("DFT comparison maximum V peak",max(errs));self.assertLess(max(errs),1e-12)
    def test_logic_and_cpu(self):
        table=read("truth","adder")
        for k,row in enumerate(table):
            self.assertEqual(row["SUM"],["Zero","One"][k.bit_count()%2]);self.assertEqual(row["CARRY"],["Zero","One"][k.bit_count()//2])
        events=read("timing","dff");self.assertEqual(events[-1]["signals"]["Q"],"One")
        cpu=read("run","sum");self.assertEqual(cpu["data_words"][32],55);self.assertTrue(cpu["halted"])
        ref=[0,1]+[2,3,4]*10+[5,6];self.assertEqual([t["pc"] for t in cpu["trace"]],ref)
        self.assertEqual(read("run","fibonacci")["registers"][0],55)
        with tempfile.TemporaryDirectory() as d:
            f=Path(d)/"loop.asm";f.write_text("forever: JMP forever\n");bounded=read("run",f,8);self.assertEqual(len(bounded["trace"]),8);self.assertFalse(bounded["halted"])
    def test_clocked_register_and_rollover(self):
        events=read("timing","counter")
        seq=[e["signals"] for e in events if e["tick"]%8==5]
        self.assertEqual([(r["Q1"],r["Q0"]) for r in seq[:5]],[
            ("Zero","Zero"),("Zero","One"),("One","Zero"),("One","One"),("Zero","Zero")])
        last=read("timing","register")[-1]["signals"]
        self.assertEqual((last["Q0"],last["Q1"]),("One","One"))
    def test_rejection_and_interchange(self):
        with tempfile.TemporaryDirectory() as root:
            f=Path(root)/"drawing.cir";f.write_text("Four resistor test\nV1 a 0 3\nR1 a b 3k\nR2 b 0 6k\n.end\n")
            self.assertAlmostEqual(solve("dc",f)["voltage"]["b"],2.)
            dest=Path(root)/"c.json";cli("convert",f,dest);self.assertEqual(solve("dc",dest),solve("dc",f))
            for body in ("V1 a 0 1\n.include unsafe","X1 a b model",".control\nshell echo blocked","R1 a 0 NaN",".end\n.unexpected"):
                f.write_text("invalid\n"+body+"\n.end");self.assertNotEqual(cli("solve","dc",f,check=False).returncode,0)
            f.write_text("floating\nV1 a 0 3\nR1 x y 1k\n.end");self.assertNotEqual(cli("solve","dc",f,check=False).returncode,0)
    @unittest.skipUnless(shutil.which("ngspice"),"optional independent ngspice executable")
    def test_spice_reference(self):
        # Only these fixed reviewable fixtures are passed to the external QA tool.
        with tempfile.TemporaryDirectory() as directory:
            root=Path(directory)
            def spice(lines,control):
                (root/"case.cir").write_text("ARCHIMEDES reference\n"+lines+"\n.control\nset numdgt=15\n"+control+"\nquit\n.endc\n.end\n")
                run=subprocess.run(["ngspice","-n","-b","case.cir"],cwd=root,capture_output=True,text=True)
                self.assertEqual(run.returncode,0,run.stderr)
                return [list(map(float,l.split())) for l in (root/"values").read_text().splitlines()]
            divider=spice("V1 in 0 5\nR1 in out 1k\nR2 out 0 2k","op\nwrdata values v(out)")
            err=abs(divider[0][-1]-solve("dc","divider")["voltage"]["out"]);print("ngspice divider voltage error",err);self.assertLess(err,1e-12)
            rows=spice("V1 in 0 AC 1\nR1 in out 1k\nC1 out 0 1u","ac dec 20 1 1meg\nwrdata values v(out)")
            local=solve("ac","lowpass");self.assertEqual(len(rows),len(local));mag=max(abs(abs(complex(*v[-2:]))-l["gain"]) for v,l in zip(rows,local));print("ngspice sweep gain error",mag);self.assertLess(mag,1e-11)
            rows=spice("V1 in 0 5\nR1 in out 1k\nC1 out 0 1u IC=0","tran 2u 8m uic\nwrdata values v(out)")
            tr=solve("transient","rc","samples=1024");j=0;errors=[]
            for t,v in zip(tr["time_s"],tr["output_v"]):
                while j+1<len(rows)-1 and rows[j+1][0]<t:j+=1
                a,b=rows[j:j+2];ref=a[1]+(b[1]-a[1])*(t-a[0])/(b[0]-a[0]);errors.append(abs(v-ref))
            print("ngspice RC maximum voltage error",max(errors));self.assertLess(max(errors),.008)
if __name__=="__main__":unittest.main()
