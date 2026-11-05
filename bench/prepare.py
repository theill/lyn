#!/usr/bin/env python3
"""Prepare an isolated shell/probe folder without altering application settings."""
import argparse, pathlib, shutil, subprocess
p=argparse.ArgumentParser()
p.add_argument('--root',type=pathlib.Path,required=True)
p.add_argument('--lyn',type=pathlib.Path,default=pathlib.Path('target/release/lyn'))
p.add_argument('--ghostty',type=pathlib.Path,required=True,help='Official Ghostty.app path')
p.add_argument('--baseline',type=pathlib.Path)
a=p.parse_args();root=a.root.resolve();source=pathlib.Path(__file__).resolve().parent
for directory in ['shell','results','apps']:(root/directory).mkdir(parents=True,exist_ok=True)
for name in ['probe','memory']:
 subprocess.run(['cc','-O2','-Wall','-Wextra',str(source/f'{name}.c'),'-o',str(root/name)],check=True)
shutil.copy2(a.lyn,root/'lyn')
if a.baseline:shutil.copy2(a.baseline,root/'lyn-v01')
if not (root/'apps/Ghostty.app').exists():
 subprocess.run(['ditto',str(a.ghostty),str(root/'apps/Ghostty.app')],check=True)
(root/'shell/.zshrc').write_text('if [[ -n $LYN_BENCH_SOCKET ]]; then\n exec "$LYN_BENCH_ROOT/probe"\nfi\n')
print(f'Prepared {root}. Run with LYN_BENCH_ROOT set to this directory.')
