#!/usr/bin/env python3
"""Run INSIDE a terminal chosen and opened by the user. Never launches an app."""
import argparse,json,os,pathlib,socket,subprocess,sys,time
ROOT=pathlib.Path(__file__).resolve().parent
os.environ['LYN_BENCH_ROOT']=str(ROOT)
from run import memory
p=argparse.ArgumentParser(description=__doc__)
p.add_argument('--app-pid',type=int)
p.add_argument('--trial',type=int,default=1)
a=p.parse_args()
def warp_ancestor():
 pid=os.getpid();found=None
 for _ in range(20):
  row=subprocess.check_output(['ps','-p',str(pid),'-o','ppid=,comm='],text=True).strip()
  if not row:break
  parent,command=row.split(None,1)
  if '/Warp.app/Contents/MacOS/' in command:found=pid
  pid=int(parent)
  if pid<=1:break
 return found
app_pid=a.app_pid or warp_ancestor()
if not app_pid:raise SystemExit('Run this command inside Warp, or pass its main PID with --app-pid (find it in Activity Monitor).')
if not sys.stdin.isatty():raise SystemExit('An interactive terminal is required.')
results=ROOT/'manual-results';results.mkdir(exist_ok=True)
path=results/f'warp-{a.trial}.json'
if path.exists():raise SystemExit(f'{path} already exists. Use a different --trial number.')
socket_path=str(ROOT/f'manual-{os.getpid()}.sock')
sock=socket.socket(socket.AF_UNIX,socket.SOCK_DGRAM);sock.bind(socket_path);sock.settimeout(.25)
result={'terminal':'warp','manual':True,'trial':a.trial,'app_pid':app_pid,'started_at':time.time(),'startup_ready_ms':None,'events':[],
 'notes':['User-opened existing app: application startup NOT measured.','Grid recorded, not forced.','Main process memory is comparable; tree also contains the Python benchmark driver.','One trial; use a fresh app session for independent repetitions.']}
env=dict(os.environ,LYN_BENCH_SOCKET=socket_path,LYN_BENCH_ANY_GRID='1')
start=time.monotonic_ns();probe=subprocess.Popen([str(ROOT/'probe-manual')],env=env)
try:
 deadline=time.monotonic()+45
 while time.monotonic()<deadline:
  try:raw=sock.recv(8192)
  except socket.timeout:
   if probe.poll() is not None:break
   continue
  event=json.loads(raw);event['probe_elapsed_ms']=(time.monotonic_ns()-start)/1e6
  if event['event'] in ('idle','loaded'):event['memory']=memory(app_pid)
  result['events'].append(event)
  if event['event'] in ('done','error'):break
 if not any(e['event']=='done' for e in result['events']):result['incomplete']=True
finally:
 try:probe.wait(timeout=3)
 except subprocess.TimeoutExpired:probe.terminate();probe.wait(timeout=3)
 sock.close();os.unlink(socket_path)
 path.write_text(json.dumps(result,indent=2)+'\n')
print(f'\nSaved {path}\nApplication startup was not measured.')
for event in result['events']:
 if event['event']=='ready':print(f"Grid: {event['cols']} columns × {event['rows']} rows")
 if event['event']=='latency':print(event)
 if 'memory' in event and event['memory']['main']:
  m=event['memory']['main'];print(f"{event['event']}: RSS {m['rss_bytes']/1048576:.1f} MiB; physical footprint {m['footprint_bytes']/1048576:.1f} MiB")
if result.get('incomplete'):raise SystemExit('Probe incomplete; retain the JSON for diagnosis.')
