"""Read-only checks for the supported Steam build. Usage: python tools/verify_081.py GAME_DIR"""
import hashlib, re, sys, struct
from pathlib import Path
ROOT=Path(__file__).resolve().parents[1]
BASE=Path(sys.argv[1])
checks={
'TeamfightManager2.exe':'a4e81ecf46ce8ef3e4537574e97e6ee02a4d2f9fd612da9cc826d529a9259435',
'bundle.game_data':'80f396b4fc8ebaf7bafc32f1ee4cde9a4e150c8b74a669f3e3ef8debd101d6a0',
'steam_api64.dll':'dcfaa13aa419a0641917205957dbe15aa472e7cf09a28cf8d3cf429598e67799'}
for name,expected in checks.items():
 with (BASE/name).open('rb') as f:
  h=hashlib.sha256()
  for data in iter(lambda:f.read(4194304),b''):h.update(data)
  if h.hexdigest()!=expected:raise ValueError('Unexpected build: '+name)
  print('OK',name,expected)
exe=(BASE/'TeamfightManager2.exe').read_bytes()
src=ROOT/'src/tactics'
def check(name,rva,sig):
 raw=rva-0xc00
 assert exe[raw:raw+len(sig)]==sig,(name,hex(rva))
 print('OK',name,hex(rva),len(sig))
def read_sig(s):
 return bytes(int(x,0) for x in s.split(',') if x.strip())
s=(src/'shop.rs').read_text()
location=int(re.search(r'const LOCATION: usize = (0x\w+);',s)[1],16)
buf=read_sig(re.search(r'LOCATION_BYTES: .*?= &\[(.*?)\];',s)[1])
check('Location',location,buf)
for i in (11,25,49,59):
 assert buf[i:i+2] in (b'\x0f\x82',b'\x0f\x87')
 assert location+i+6+struct.unpack_from('<i',buf,i+2)[0]==0x18d47a7
sites=re.findall(r'const (\w+): \(usize,&\[u8\]\)=\((0x\w+),&\[(.*?)\]\);',s)
assert len(sites)==7
for k,r,b in sites:check(k,int(r,16),read_sig(b))
for f in ['mod.rs','vanilla_removal.rs','heal_shield.rs']:
 body=(src/f).read_text()
 for k,r in re.findall(r'const (\w+)_RVA: usize = (0x\w+);',body):
  sig=re.search(r'const '+k+r'_(?:SIG|PROLOGUE|SIGNATURE): \[u8; \d+\] = \[(.*?)\];',body,re.S)
  if sig and k!='LANDING':
   b=re.sub(r'//.*','',sig[1])
   check(k,int(r,16),read_sig(b))
print('OK all shop gates and supported signatures examined')