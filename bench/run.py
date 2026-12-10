#!/usr/bin/env python3
"""Native process + PTY benchmark. Never labels a DSR response as displayed input."""
import argparse,json,os,pathlib,random,signal,socket,subprocess,time
ROOT=pathlib.Path(os.environ.get('LYN_BENCH_ROOT','/tmp/lyn-benchmark-20261105'))
# LYN_BENCH_GRID=COLSxROWS: the grid Ghostty is opened at and every probe waits for.
GRID=tuple(int(n) for n in os.environ.get('LYN_BENCH_GRID','106x31').split('x'))
def memory(pid):
    # All descendants, including helpers; report main and tree separately.
    rows=subprocess.check_output(['ps','-A','-o','pid=,ppid='],text=True).splitlines()
    tree={pid}
    pairs=[tuple(map(int,r.split())) for r in rows]
    while True:
        added={p for p,parent in pairs if parent in tree}-tree
        if not added:break
        tree |= added
    data=subprocess.check_output([str(ROOT/'memory'),*map(str,sorted(tree))],text=True)
    samples=[dict(zip(['pid','rss_bytes','footprint_bytes','cpu_time_raw'],map(int,r.split()))) for r in data.splitlines()]
    return {'main':next((s for s in samples if s['pid']==pid),None),'tree':samples,
            'tree_footprint_bytes':sum(s['footprint_bytes'] for s in samples)}
def command(name):
    if name=='lyn-v01':return [str(ROOT/'lyn-v01'),'--directory','/tmp']
    if name=='lyn':return [str(ROOT/'lyn'),'--directory','/tmp']
    if name=='ghostty':return [str(ROOT/'apps/Ghostty.app/Contents/MacOS/ghostty'),
        '--config-default-files=false','--shell-integration=none','--command=/bin/zsh',
        '--font-family=Menlo','--font-size=14',f'--window-width={GRID[0]}',f'--window-height={GRID[1]}',
        '--scrollback-limit=64000000','--window-save-state=never','--quit-after-last-window-closed=true',
        '--confirm-close-surface=false','--working-directory=/tmp']
    raise ValueError(name)
def run(name,trial):
    sockpath=str(ROOT/'probe.sock')
    try:os.unlink(sockpath)
    except FileNotFoundError:pass
    sock=socket.socket(socket.AF_UNIX,socket.SOCK_DGRAM);sock.bind(sockpath);sock.settimeout(0.25)
    env=dict(os.environ,ZDOTDIR=str(ROOT/'shell'),LYN_BENCH_ROOT=str(ROOT),LYN_BENCH_SOCKET=sockpath,SHELL='/bin/zsh')
    result={'terminal':name,'trial':trial,'command':command(name),'events':[],'started_at':time.time()}
    log=open(ROOT/'results'/f'{name}-{trial}.log','wb')
    start=time.monotonic_ns();proc=subprocess.Popen(command(name),env=env,cwd='/tmp',stdout=log,stderr=log,start_new_session=True)
    result['pid']=proc.pid
    try:
        deadline=time.monotonic()+35
        while time.monotonic()<deadline:
            try:raw=sock.recv(8192)
            except socket.timeout:
                if proc.poll() is not None: result['exit_code']=proc.returncode;break
                continue
            stamp=time.monotonic_ns();event=json.loads(raw);event['parent_ms']=(stamp-start)/1e6
            if event['event']=='ready':result['startup_ready_ms']=event['parent_ms']
            if event['event'] in ('idle','loaded','stress_loaded'):
                event['memory']=memory(proc.pid)
                if os.environ.get('LYN_BENCH_PROFILE'):
                    with open(ROOT/'results'/f'{name}-{trial}-{event["event"]}-vmmap.txt','w') as report:
                        subprocess.run(['vmmap','-summary',str(proc.pid)],stdout=report,stderr=subprocess.STDOUT)
            result['events'].append(event)
            if event['event'] in ('done','error'):break
        if not any(e['event']=='done' for e in result['events']):result['incomplete']=True
    finally:
        # This exact PID was started by this harness; never touches an existing app.
        proc.terminate()
        try:proc.wait(timeout=3)
        except subprocess.TimeoutExpired:proc.kill();proc.wait()
        sock.close();log.close()
    path=ROOT/'results'/f'{name}-{trial}.json';path.write_text(json.dumps(result,indent=2)+'\n')
    print(json.dumps(result),flush=True)
if __name__=='__main__':
    p=argparse.ArgumentParser();p.add_argument('terminals',nargs='+',choices=['lyn','lyn-v01','ghostty']);p.add_argument('--trials',type=int,default=1);p.add_argument('--start',type=int,default=0);a=p.parse_args()
    for trial in range(a.start,a.start+a.trials):
        names=a.terminals[:];random.Random(1651+trial).shuffle(names)
        for name in names:run(name,trial)
