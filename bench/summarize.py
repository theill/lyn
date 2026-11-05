#!/usr/bin/env python3
"""Medians/ranges of trials, not incorrectly pooled latency percentiles."""
import argparse,json,pathlib,statistics
p=argparse.ArgumentParser();p.add_argument('results',type=pathlib.Path);p.add_argument('--start',type=int,default=40);p.add_argument('--trials',type=int,default=7);a=p.parse_args()
def summary(values):
 return {'median':statistics.median(values),'min':min(values),'max':max(values),'trials':len(values)}
output={}
for terminal in ['lyn-v01','lyn','ghostty']:
 paths=[a.results/f'{terminal}-{n}.json' for n in range(a.start,a.start+a.trials)]
 if not all(path.exists() for path in paths):continue
 runs=[json.loads(path.read_text()) for path in paths]
 if any(r.get('incomplete') or any(e['event']=='error' for e in r['events']) for r in runs):raise SystemExit(f'Incomplete {terminal} trial')
 out={'startup_ready_ms':summary([r['startup_ready_ms'] for r in runs])}
 for phase in ['idle','loaded']:
  events=[next(e for e in r['events'] if e['event']==phase) for r in runs]
  for metric in ['rss_bytes','footprint_bytes']:
   out[f'{phase}_{metric[:-6]}_mib']=summary([e['memory']['main'][metric]/1048576 for e in events])
  out[f'{phase}_tree_footprint_mib']=summary([e['memory']['tree_footprint_bytes']/1048576 for e in events])
 for phase in ['idle','after_20k_lines']:
  events=[next(e for e in r['events'] if e['event']=='latency' and e['phase']==phase) for r in runs]
  for metric in ['p50_us','p95_us','p99_us']:
   out[f'{phase}_pty_{metric}']=summary([e[metric] for e in events])
  out[f'{phase}_response_errors']=sum(e['errors'] for e in events)
 events=[next(e for e in r['events'] if e['event']=='throughput') for r in runs]
 out['pty_output_mib_s']=summary([e['bytes']/1048576/(e['elapsed_ms']/1000) for e in events])
 output[terminal]=out
print(json.dumps(output,indent=2))
