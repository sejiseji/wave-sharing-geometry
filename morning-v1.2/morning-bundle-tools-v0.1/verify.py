#!/usr/bin/env python3
"""Offline verification of the trusted morning research bundle, not a sandbox."""
import argparse
import hashlib
import json
import os
from pathlib import Path
import re
import shutil
import subprocess
import sys
import tempfile
import time

# Explicitly reviewed, bounded tasks; never discover and execute arbitrary files.
CRATES = '''release-v1.0-candidate/wsg-core overnight-v1.1/temporal-factor ecws-rust-v0.1 dcws-rust-v0.1 dcws-rust-peer dcws-physics-v0.1 tdcws-rust-v0.1 tdcws-rust-peer tdcws-overlay-v0.1 tdcws-overlay-peer tdcws-game-hearing-v0.1 taws-rust-v0.1 taws-rust-peer taws-weighted-v0.1 taws-weighted-peer adaptive-plan-v0.3-preflight wsg-adaptive-api-v0.1 wsg-adaptive-api-peer'''.split()
LEAN = '''ecws-theory-v0.1/ErrorContract.lean tdcws-theory-v0.1/TemporalDifference.lean tecws-theory-v0.1/EnergyContract.lean tecws-constant-mode-v0.1/ConstantSplit.lean taws-rust-v0.1/TemporalAdjoint.lean adaptive-plan-v0.1/Selection.lean adaptive-plan-v0.3-preflight/Preflight.lean tdcws-overlay-peer/lean/OverlayLookup.lean overnight-v1.1/temporal-factor/TemporalFactor.lean'''.split()
PYTHON = '''ecws-theory-v0.1/oracle.py tdcws-theory-v0.1/oracle.py tecws-theory-v0.1/oracle.py tecws-constant-mode-v0.1/oracle.py taws-rust-v0.1/oracle.py adaptive-plan-v0.1/planner_oracle.py adaptive-plan-v0.2/selftest.py dcws-physics-v0.1/exact_oracle.py dcws-physics-peer/verify.py tdcws-rust-peer/verify_bench.py tdcws-rust-peer/exhaustive.py tdcws-game-hearing-peer/check.py'''.split()
EXCLUDE = {'target','.git','__pycache__','.DS_Store','.idea','.vscode'}
CODE_EXT = {'.rs','.py','.lean','.toml','.sh','.json'}
ABS = re.compile(r'(?<![\w:/])(?:/Users/|/home/|/tmp/|/private/tmp/|~[/\\]|[A-Za-z]:\\\\)')
HASH = re.compile(r'^([a-fA-F0-9]{64})\s+\*?(.*)$')


def selected_roots():
    return sorted(set(x for x in CRATES if '/' not in x) |
                  {x.split('/')[0] for x in LEAN + PYTHON if not x.startswith('overnight-v1.1/')} |
                  {'release-v1.0-candidate/wsg-core','release-v1.0-candidate/lean','overnight-v1.1/temporal-factor'})


def inside(root, p):
    try:
        p.resolve().relative_to(root.resolve()); return True
    except ValueError:
        return False


def has_symlink(base):
    for root, dirs, names in os.walk(base,followlinks=False):
        dirs[:] = [d for d in dirs if d not in EXCLUDE]
        if any((Path(root)/name).is_symlink() for name in [*dirs,*names] if name not in EXCLUDE):return True
    return False


def files(base):
    for root, dirs, names in os.walk(base,followlinks=False):
        dirs[:] = sorted(d for d in dirs if d not in EXCLUDE and not (Path(root)/d).is_symlink())
        for name in sorted(names):
            p=Path(root)/name
            if name not in EXCLUDE and not p.is_symlink(): yield p


def main():
    ap=argparse.ArgumentParser(description=__doc__)
    ap.add_argument('--root',type=Path,default=Path(__file__).resolve().parent.parent)
    ap.add_argument('--out',type=Path,required=True,help='new directory outside source bundle for logs')
    ap.add_argument('--cargo',default=os.environ.get('CARGO','cargo'))
    ap.add_argument('--lean',default=os.environ.get('LEAN','lean'))
    ap.add_argument('--python',default=os.environ.get('PYTHON',sys.executable))
    ap.add_argument('--archive-license-check',action='store_true',help='require the two scoped public dependency license documents (final archive)')
    ap.add_argument('--strict',action='store_true',help='unavailable or skipped registered checks fail overall')
    ap.add_argument('--in-place-safe',action='store_true',help='trusted disposable extraction only; run directly, build products remain temporary')
    ap.add_argument('--release',action='store_true',help='also repeat Cargo tests in release (default debug only)')
    ap.add_argument('--timeout',type=int,default=180,help='seconds per command, default 180')
    ap.add_argument('--inventory-only',action='store_true',help='only inventory, portable hashes and path scan; no commands')
    a=ap.parse_args(); root=a.root.resolve(); out=a.out.resolve()
    if not root.is_dir(): ap.error('root not found')
    if inside(root,out): ap.error('--out must be outside source bundle')
    if a.timeout < 1: ap.error('positive timeout required')
    out.mkdir(parents=True,exist_ok=False)
    records=[]; inventory=[]; path_hits=[]
    def record(kind, subject, status, detail=''):
        rec=dict(kind=kind,subject=subject,status=status,detail=detail)
        records.append(rec); print(f'{status:11} {kind:12} {subject}',flush=True)
    def run(kind, subject, cmd, cwd, env):
        if a.inventory_only:
            record(kind,subject,'SKIP','inventory-only');return False
        if shutil.which(cmd[0]) is None:
            record(kind,subject,'UNAVAILABLE','executable not found');return False
        log=f'{len(records):03d}-{kind}.log'; start=time.monotonic()
        with (out/log).open('wb') as f:
            try:
                r=subprocess.run(cmd,cwd=cwd,env=env,stdout=f,stderr=subprocess.STDOUT,timeout=a.timeout,check=False)
                ok=r.returncode==0; detail=f'exit={r.returncode}'
            except (subprocess.TimeoutExpired,OSError) as e:
                ok=False; detail=type(e).__name__
        record(kind,subject,'PASS' if ok else 'FAIL',f'{detail}; {time.monotonic()-start:.2f}s; {log}')
        return ok
    def digest(p):
        h=hashlib.sha256()
        with p.open('rb') as f:
            for chunk in iter(lambda:f.read(1<<20),b''): h.update(chunk)
        return h.hexdigest()
    # Known public dependency provenance; license files are optional for loose research tree,
    # mandatory when --strict is used on the portable archive (pass --archive-license-check).
    selected=selected_roots()
    provenance={
        'release-v1.0-candidate/wsg-core/src/lib.rs':'366b58c978789fbd77ece816c924aa2b38c085ecba7f8f21c7402e6fccdc6f8e',
        'overnight-v1.1/temporal-factor/src/lib.rs':'13a79c7baec036a4767db3e91f23fbd1ddc27b2a7fcae05e20db5aef610bd1a1',
        'PUBLIC-DEPENDENCIES-LICENSE':'0676c1aafcda20a7d8a554921976840c9fdb2b3fced6d6b954a26c7ffb8ffcaf',
        'PUBLIC-DEPENDENCIES-NOTICE.md':'fa06c87dda99c049ca2addc27bcb8e6758c41498762f5e5f4ec0276ad821b0ca'}
    for rel,expected in provenance.items():
        p=root/rel
        if not p.is_file():
            if not rel.startswith('PUBLIC-') or a.archive_license_check:
                record('provenance',rel,'SKIP','expected file absent')
            else:record('provenance',rel,'SKIP','loose research tree; license checked only in archive')
        else: record('provenance',rel,'PASS' if digest(p)==expected else 'FAIL','expected source/license SHA-256')
    for rel in selected:
        d=root/rel
        if not d.is_dir(): record('inventory',rel,'SKIP','directory absent'); continue
        for p in files(d):
            label=p.relative_to(root).as_posix(); inventory.append(dict(path=label,bytes=p.stat().st_size,sha256=digest(p)))
            if p.suffix in CODE_EXT and 'results' not in p.relative_to(d).parts and p.stat().st_size<2_000_000:
                for lineno,line in enumerate(p.read_text(errors='replace').splitlines(),1):
                    if ABS.search(line): path_hits.append(dict(path=label,line=lineno))
        # Known manifests have explicit base directories; never infer paths from cwd.
        source_manifest_required={'ecws-rust-v0.1','dcws-rust-v0.1','dcws-physics-v0.1','taws-rust-peer','taws-weighted-peer','tdcws-game-hearing-v0.1','wsg-adaptive-api-v0.1'}
        manifests=[(d/'results/source.sha256',d)] if rel in source_manifest_required or (d/'results/source.sha256').is_file() else []
        if rel=='dcws-physics-peer':manifests.append((d/'results/review-snapshot.sha256',d))
        if rel=='tdcws-theory-v0.1':manifests.append((d/'results/snapshot.sha256',root))
        if rel=='adaptive-plan-v0.2':manifests.extend((d/(name+'-source-sha256.txt'),d) for name in ('exact','physics','nonlocal'))
        if rel=='adaptive-plan-v0.3-preflight':manifests.append((d/'sha256.txt',d))
        if rel.startswith('tecws-'):manifests.append((d/'SHA256.txt',d))
        for m,base in manifests:
            if not m.is_file():
                record('hash',m.relative_to(root).as_posix(),'SKIP','expected manifest absent');continue
            checked=0; bad=[]; skipped=[]
            for line in m.read_text().splitlines():
                if not line.strip():continue
                match=HASH.match(line)
                if not match: skipped.append('unrecognized manifest line');continue
                expected,relfile=match.groups(); p=base/relfile
                if Path(relfile).is_absolute() or not inside(root,p): skipped.append('nonportable path');continue
                if not p.is_file() or p.is_symlink(): bad.append(relfile+' missing');continue
                checked+=1
                if digest(p)!=expected.lower():bad.append(relfile+' mismatch')
            record('hash',m.relative_to(root).as_posix(),'FAIL' if bad else 'SKIP' if skipped or not checked else 'PASS',f'{checked} checked; '+ '; '.join(bad+skipped))
    # Copy trusted selected projects (including saved CSV inputs) into independent temporary workspace.
    with tempfile.TemporaryDirectory(prefix='wsg-verify-') as tmp:
        work=root if a.in_place_safe or a.inventory_only else Path(tmp)/'bundle'
        if not a.in_place_safe and not a.inventory_only: work.mkdir()
        for rel in ([] if a.in_place_safe or a.inventory_only else selected):
            src=root/rel
            if src.is_dir():
                if has_symlink(src):
                    record('copy',rel,'FAIL','symlink rejected');continue
                shutil.copytree(src,work/rel,ignore=shutil.ignore_patterns(*EXCLUDE))
        env=os.environ.copy();env.update(CARGO_NET_OFFLINE='true',CARGO_BUILD_JOBS='2',RUST_TEST_THREADS='2',CARGO_TARGET_DIR=str(Path(tmp)/'target'),PYTHONDONTWRITEBYTECODE='1',PYTHONHASHSEED='0')
        # Cleared to avoid accidentally importing local modules or finding machine-specific Lean artifacts.
        for k in ('PYTHONPATH','LEAN_PATH','LEAN_SRC_PATH'): env.pop(k,None)
        for rel in CRATES:
            d=work/rel;m=d/'Cargo.toml'
            if not m.is_file() or not (d/'Cargo.lock').is_file():
                record('cargo',rel,'SKIP','manifest or lock missing');continue
            if re.search(r'path\s*=\s*[\"\'](?:/|~|[A-Za-z]:\\)',m.read_text()):
                record('cargo',rel,'SKIP','absolute dependency path');continue
            cmd=[a.cargo,'test','--offline','--locked','--jobs','2']
            run('cargo',rel,cmd+['--','--test-threads=2'],d,env)
            if a.release:run('cargo',rel+' (release)',cmd+['--release','--','--test-threads=2'],d,env)
        # Public Lean files require local import; compile to temporary bundle only.
        d=work/'release-v1.0-candidate/lean'; le=env.copy(); leandir=Path(tmp)/'lean'; leandir.mkdir(); le['LEAN_PATH']=str(leandir)
        if (d/'GraphFoundations.lean').is_file():
            ok=run('lean','release-v1.0-candidate/lean/GraphFoundations.lean',[a.lean,'-o',str(leandir/'GraphFoundations.olean'),'GraphFoundations.lean'],d,le)
            for name in ('FiniteExample.lean','ReleaseContract.lean'):
                if ok and (d/name).is_file(): run('lean','release-v1.0-candidate/lean/'+name,[a.lean,name],d,le)
                else:record('lean','release-v1.0-candidate/lean/'+name,'SKIP','dependency or file unavailable')
        else:record('lean','release-v1.0-candidate/lean','SKIP','files absent')
        for rel in LEAN:
            p=work/rel
            if p.is_file():run('lean',rel,[a.lean,p.name],p.parent,env)
            else:record('lean',rel,'SKIP','file absent')
        for rel in PYTHON:
            p=work/rel
            if p.is_file():run('python',rel,[a.python,'-B',p.name],p.parent,env)
            else:record('python',rel,'SKIP','file absent')
    # Detect new crates not registered; report without unsafe auto-execution.
    for p in files(root):
        if p.name=='Cargo.toml' and not any(part in {'results','snapshots','pre-audit','pre-dinic'} for part in p.relative_to(root).parts):
            rel=p.parent.relative_to(root).as_posix()
            if rel not in CRATES: record('cargo',rel,'SKIP','not in explicit morning verification manifest')
    (out/'inventory.json').write_text(json.dumps(inventory,ensure_ascii=False,indent=2)+'\n')
    (out/'absolute-path-review.json').write_text(json.dumps(path_hits,indent=2)+'\n')
    status={s:sum(r['status']==s for r in records) for s in ('PASS','FAIL','SKIP','UNAVAILABLE')}
    (out/'summary.json').write_text(json.dumps(dict(status=status,absolute_path_locations=len(path_hits),checks=records),ensure_ascii=False,indent=2)+'\n')
    print(status,'absolute path locations:',len(path_hits))
    return int(bool(status['FAIL'] or (a.strict and any(r['status']=='UNAVAILABLE' or (r['status']=='SKIP' and r['detail'] not in ('not in explicit morning verification manifest','loose research tree; license checked only in archive')) for r in records))))

if __name__=='__main__':sys.exit(main())
