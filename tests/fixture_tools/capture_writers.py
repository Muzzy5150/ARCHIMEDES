import gzip,argparse,tempfile,json,os,pathlib,sys,time,sqlite3,subprocess,select,shutil
from pathlib import Path
root=Path(__file__).resolve().parents[2];sys.path.insert(0,str(root/'tests'));from terminal import TerminalTest
dest=root/'tests/fixtures/release-writers';dest.mkdir(exist_ok=True)
parser=argparse.ArgumentParser(description="Capture release-writer fixtures in empty temporary homes")
parser.add_argument("checkouts", type=Path, help="tag-named clean directories containing their built executable named old")
hist=parser.parse_args().checkouts
tags=['phase-1-accepted','phase-2-baseline-0.2.0']+['v0.%s.0'%i for i in range(3,10)]+['v1.0.0-rc.2']
for n,tag in enumerate(tags):
 old=hist/tag/'old'
 t=TerminalTest();t.setUp()
 folder=Path(t.directory.name);out=dest/tag;out.mkdir(exist_ok=True)
 try:
  t.launch('cad',binary=old);t.expect(b'LOCAL')
  def cmd(s):
   os.write(t.master,(':'+s+'\r').encode())
   end=time.monotonic()+.2
   while time.monotonic()<end:
    if select.select([t.master],[],[],.03)[0]:os.read(t.master,65536)
  cmd('theme blueprint');cmd('line 0,0 80,0')
  if n>=2:
   cmd('layer new Brass');cmd('layer active Brass');cmd('circle 3,4 12');cmd('dim 0,0 80,0 8')
   cmd('saveas absent.arc');cmd('circle 0,0 11');cmd('new Other');cmd('line 7,8 9,10')
  if n>=3:
   cmd('mechanics beam');cmd('capture Beam | Historical writer')
  if n>=5:
   cmd('visualize compound');cmd('capture Assembly | Historical writer')
  if n>=6:
   cmd('astronomy solar');cmd('capture Sky | Historical writer')
  if n>=7:
   cmd('electrical circuit divider');cmd('el set R2 2k');cmd('capture Circuit | Historical writer')
  if n>=8:
   cmd('matter molecules CFF');cmd('capture Caffeine | Historical writer')
  if n>=1:
   cmd('quantum bell');cmd('capture Bell | Historical writer')
  cmd('library');os.write(t.master,b'b');time.sleep(.15)
  if n==9:
   cmd('project Historical');cmd('search silicon');cmd('tour 3')
  # Intentional unclean exit, immediately after committed journal writes.
  t.proc.kill();t.proc.wait(timeout=4)
  cfg=next(folder.rglob('workstation.json'));shutil.copy(cfg,out/'config.json')
  journals=sorted(folder.rglob('drawings-recovery/*.json'))
  for j,f in enumerate(journals):
   # Relocate only the original local directory prefix in a stored path, retaining the wire format.
   raw=f.read_bytes().replace(str(folder.resolve()).encode(),b'/unavailable/archimedes-fixture').replace(str(folder).encode(),b'/unavailable/archimedes-fixture')
   (out/('cad-'+str(j)+'.json')).write_bytes(raw)
  for f in folder.rglob('electrical-recovery/*.json'):shutil.copy(f,out/'electrical.json')
  for f in folder.rglob('recovery.arc'):shutil.copy(f,out/'single.arc')
  with sqlite3.connect(next(folder.rglob('collection.sqlite'))) as c:
   # Exclude the distributable catalogue index from these fixtures, retaining personal records.
   c.execute("delete from article")
   if n==9:c.execute("delete from workstation_state where key='catalog-digest'")
   if 'cad_recent' in {row[0] for row in c.execute("select name from sqlite_master")}:
    for path, in c.execute("select path from cad_recent").fetchall():
     c.execute("update cad_recent set path=? where path=?",(path.replace(str(folder.resolve()),'/unavailable/archimedes-fixture').replace(str(folder),'/unavailable/archimedes-fixture'),path))
   c.commit()
   copy=folder/'snapshot.sqlite';c.execute("vacuum into ?",(str(copy),))
   (out/'collection.sqlite.gz').write_bytes(gzip.compress(copy.read_bytes(),mtime=0))
   v=c.execute('pragma user_version').fetchone()[0]
   tabs={x[0] for x in c.execute("select name from sqlite_master where type='table'")}
   notes=list(c.execute('select title,attachment from research order by id')) if 'research' in tabs else []
   recents=[x[0].replace(str(folder.resolve()),'/unavailable/archimedes-fixture').replace(str(folder),'/unavailable/archimedes-fixture') for x in c.execute('select path from cad_recent')] if 'cad_recent' in tabs else []
  assert json.loads((out/'config.json').read_text())['theme']=='blueprint'
  assert (len(journals)>=2 if n>=2 else (out/'single.arc').is_file()),(tag,journals)
  assert n<7 or (out/'electrical.json').is_file()
  info={'tag':tag,'commit':subprocess.check_output(['git','rev-parse',tag+'^{commit}'],text=True).strip(),'schema':v,'recent_paths':recents,'captures':[title for title,raw in notes]}
  (out/'records.json').write_text(json.dumps(info,separators=(',',':'))+'\n')
  print(tag,v,len(journals),[x[0] for x in notes],flush=True)
 finally:t.doCleanups()
