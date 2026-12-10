#!/usr/bin/env python3
"""Run INSIDE a terminal chosen and opened by the user. Never launches an app."""
import argparse,fcntl,json,os,pathlib,socket,subprocess,sys,time
ROOT=pathlib.Path(__file__).resolve().parent
os.environ['LYN_BENCH_ROOT']=str(ROOT)
from run import memory
p=argparse.ArgumentParser(description=__doc__)
p.add_argument('--app-pid',type=int)
p.add_argument('--trial',type=int,help='number for the result file; default: the next free one')
p.add_argument('--runs',type=int,default=1,help='repeat the probe and report the median of the runs')
p.add_argument('--name',default='warp',help='terminal label for the result file: warp, rex, lyn, ghostty or iterm')
a=p.parse_args()
APPS={'warp':'/Warp.app/Contents/MacOS/','rex':'/Rex.app/Contents/MacOS/','lyn':'/Lyn.app/Contents/MacOS/Lyn','ghostty':'/Ghostty.app/Contents/MacOS/','iterm':'/iTerm.app/Contents/MacOS/iTerm2'}
def app_ancestor():
 pid=os.getpid();found=None
 for _ in range(20):
  row=subprocess.check_output(['ps','-p',str(pid),'-o','ppid=,comm='],text=True).strip()
  if not row:break
  parent,command=row.split(None,1)
  if APPS.get(a.name,'\0') in command:found=pid
  pid=int(parent)
  if pid<=1:break
 return found
# Terminals that keep shells in a background helper: the shell's ancestor is the helper, not the app.
HELPERS={'rex':'/Rex Server.app/Contents/MacOS/','lyn':'/Lyn.app/Contents/MacOS/lyn-host','iterm':'iTermServer'}
MAINS={'rex':'/Rex.app/Contents/MacOS/Rex','lyn':'/Lyn.app/Contents/MacOS/Lyn','iterm':'/iTerm.app/Contents/MacOS/iTerm2'}
def helper_ancestor():
 pid=os.getpid()
 for _ in range(20):
  row=subprocess.check_output(['ps','-p',str(pid),'-o','ppid=,comm='],text=True).strip()
  if not row:return None
  parent,command=row.split(None,1)
  if a.name in HELPERS and HELPERS[a.name] in command:return pid
  pid=int(parent)
  if pid<=1:return None
def main_pid():
 rows=subprocess.check_output(['ps','-Ao','pid=,comm='],text=True).splitlines()
 return next((int(r.split(None,1)[0]) for r in rows if r.split(None,1)[1].endswith(MAINS.get(a.name,'\0'))),None)
helper_pid=helper_ancestor()
app_pid=a.app_pid or app_ancestor() or (main_pid() if helper_pid else None)
if not app_pid:raise SystemExit(f'Run this command inside {a.name}, or pass its main PID with --app-pid (find it in Activity Monitor).')
if not sys.stdin.isatty():raise SystemExit('An interactive terminal is required.')
def helper_is_older_than_its_file():
 # A pane that outlived an update still runs under the previous version's helper.
 try:
  started=subprocess.check_output(['ps','-p',str(helper_pid),'-o','lstart='],text=True).strip()
  binary=subprocess.check_output(['ps','-p',str(helper_pid),'-o','comm='],text=True).strip()
  return time.mktime(time.strptime(started,'%a %b %d %H:%M:%S %Y'))<os.path.getmtime(binary)
 except (OSError,ValueError,subprocess.CalledProcessError):return False
if helper_pid and helper_is_older_than_its_file():
 raise SystemExit(f'This pane was opened before {a.name} was last updated, so it would measure the previous version. Open a new tab and run the command there.')
results=ROOT/'manual-results';results.mkdir(exist_ok=True)
def run_once(trial):
 path=results/f'{a.name}-{trial}.json'
 if path.exists():raise SystemExit(f'{path} already exists. Use a different --trial number.')
 socket_path=str(ROOT/f'manual-{os.getpid()}.sock')
 sock=socket.socket(socket.AF_UNIX,socket.SOCK_DGRAM);sock.bind(socket_path);sock.settimeout(.25)
 result={'helper_pid':helper_pid,'terminal':a.name,'manual':True,'trial':trial,'app_pid':app_pid,'started_at':time.time(),'startup_ready_ms':None,'events':[],
  'notes':['User-opened existing app: application startup NOT measured.','Grid recorded, not forced.','Main process memory is comparable; tree also contains the Python benchmark driver.','Runs after the first in one tab start with scrollback already filled.']}
 env=dict(os.environ,LYN_BENCH_SOCKET=socket_path,LYN_BENCH_ANY_GRID='1')
 start=time.monotonic_ns();probe=subprocess.Popen([str(ROOT/'probe-manual')],env=env)
 try:
  deadline=time.monotonic()+180  # a terminal that answers on its refresh timer needs minutes
  while time.monotonic()<deadline:
   try:raw=sock.recv(8192)
   except socket.timeout:
    if probe.poll() is not None:break
    continue
   event=json.loads(raw);event['probe_elapsed_ms']=(time.monotonic_ns()-start)/1e6
   if event['event'] in ('idle','loaded'):
    event['memory']=memory(app_pid)
    if helper_pid:event['helper_memory']=memory(helper_pid)['main']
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
  if event['event']=='throughput':print(f"20,000 lines: {event['elapsed_ms']:.1f} ms")
  if 'memory' in event and event['memory']['main']:
   m=event['memory']['main'];print(f"{event['event']}: app RSS {m['rss_bytes']/1048576:.1f} MiB; physical footprint {m['footprint_bytes']/1048576:.1f} MiB")
   h=event.get('helper_memory')
   if h:print(f"{event['event']}: helper RSS {h['rss_bytes']/1048576:.1f} MiB; physical footprint {h['footprint_bytes']/1048576:.1f} MiB")
 if result.get('incomplete'):raise SystemExit('Probe incomplete; retain the JSON for diagnosis.')
 return result
def next_trial():
 n=1
 while (results/f'{a.name}-{n}.json').exists():n+=1
 return n
def median(values):
 values=sorted(values);return values[len(values)//2] if values else float('nan')
def run_alone(trial_offset):
 # One probe at a time on this Mac: started in two terminals at once, the runs take turns.
 with open(ROOT/'manual.lock','w') as lock:
  try:fcntl.flock(lock,fcntl.LOCK_EX|fcntl.LOCK_NB)
  except BlockingIOError:
   print('Waiting for the probe in the other terminal to finish…');fcntl.flock(lock,fcntl.LOCK_EX)
  time.sleep(1)
  return run_once(a.trial+trial_offset if a.trial else next_trial())
runs=[run_alone(i) for i in range(max(1,a.runs))]
if len(runs)>1:
 lat=[e for r in runs for e in r['events'] if e['event']=='latency' and e.get('phase')=='after_20k_lines']
 out=[e['elapsed_ms'] for r in runs for e in r['events'] if e['event']=='throughput']
 print(f"\n{a.name}, median of {len(runs)} runs: query answer p50 {median([e['p50_us'] for e in lat]):.0f} µs, p99 {median([e['p99_us'] for e in lat]):.0f} µs; 20,000 lines in {median(out):.1f} ms (runs: {', '.join(f'{v:.1f}' for v in out)})")
