"""Clean-copy, offline reproduction of selected independent overnight checks.
Run from repository checkout: python3 overnight-v1.1/verify-research.py.
Requires Rust/Cargo, Lean 4.19 and Python 3. No GPU/Swift or network required.
The archived timing logs are observations, not golden performance assertions.
"""
from pathlib import Path
import hashlib, os, shutil, subprocess, tempfile

REPO = Path(__file__).resolve().parent.parent
CORE = '366b58c978789fbd77ece816c924aa2b38c085ecba7f8f21c7402e6fccdc6f8e'
SKIP = shutil.ignore_patterns('target','__pycache__','.git','sources','*.olean','*.ilean')
CHECKS = 0

def run(cwd, argv, env):
    global CHECKS
    label = str(cwd.relative_to(WORK)) + ': ' + ' '.join(argv)
    done = subprocess.run(argv,cwd=cwd,env=env,text=True,stdout=subprocess.PIPE,stderr=subprocess.STDOUT)
    # Retain short, useful summary. On failure expose the last lines.
    lines = [line.strip() for line in done.stdout.splitlines() if line.strip()]
    print(('PASS ' if done.returncode==0 else 'FAIL ')+label, flush=True)
    for line in lines[-4:]:
        print('  '+line.replace(str(WORK),'<clean-copy>'),flush=True)
    if done.returncode:
        raise SystemExit(done.returncode)
    CHECKS += 1

def main():
    global WORK
    with tempfile.TemporaryDirectory(prefix='wsg-overnight-check-') as directory:
        WORK=Path(directory)
        shutil.copytree(REPO/'release-v1.0-candidate', WORK/'release-v1.0-candidate',ignore=SKIP)
        shutil.copytree(REPO/'overnight-v1.1', WORK/'overnight-v1.1',ignore=SKIP)
        core=WORK/'release-v1.0-candidate/wsg-core/src/lib.rs'
        assert hashlib.sha256(core.read_bytes()).hexdigest()==CORE, 'unexpected frozen core'
        print('PASS frozen core SHA256 '+CORE,flush=True)
        env=os.environ.copy()
        env['CARGO_HOME']=str(WORK/'cargo-home')
        env['CARGO_TARGET_DIR']=str(WORK/'target')
        env['CARGO_NET_OFFLINE']='true'
        root=WORK/'overnight-v1.1'
        for d in ['temporal-factor','temporal-peer','streaming-observation','sparse-pair-selection','block-stream-peer','dispersion-boundary']:
            run(root/d,['cargo','test','--release','--offline','--locked'],env)
        run(root/'iot-edge-profile/edge',['cargo','test','--release','--offline','--locked'],env)
        run(root/'tts-acceleration-profile',['cargo','test','--release','--offline','--locked'],env)
        for p in sorted(root.glob('*/*.lean')):
            run(p.parent,['lean',p.name],env)
        for d in ['temporal-math','dynamic-math','time-varying-support','basis-math','modal-math']:
            run(root/d,['python3','oracle.py'],env)
        for d,script in [('basis-factor','basis.py'),('dynamic-peer','check.py'),('complex-peer','check.py'),('block-stream-peer','check-block.py')]:
            run(root/d,['python3',script],env)
        for d in ['complex-response','block-state','modal-factor','modal-peer','visual-encoding','holography-scalar','render-quantization','moving-observer-game','iot-edge-profile','tts-acceleration-profile']:
            run(root/d,['cargo','run','--release','--offline','--locked'],env)
        run(root/'visual-encoding',['python3','compare.py'],env)
        run(root/'visual-encoding-peer',['python3','check.py'],env)
        run(root/'holography-peer',['python3','check.py'],env)
        run(root/'render-quantization',['python3','analyze.py'],env)
        run(root/'moving-observer-peer',['python3','check.py'],env)
        run(root/'iot-edge-peer',['python3','audit.py'],env)
        run(root/'audio-correction',['python3','check.py'],env)
        run(root/'audio-correction-peer',['python3','check.py'],env)
        run(root/'timed-delivery',['python3','verify.py'],env)
        run(root/'timed-delivery-peer',['python3','audit.py'],env)
        run(root/'packet-delivery-profile',['python3','compare.py'],env)
        run(root/'packet-delivery-peer',['python3','check.py'],env)
        run(root/'tts-acceleration-peer',['python3','check.py'],env)
        run(root/'pyxel-audio-profile',['python3','synthesis.py'],env)
        print(f'PASS {CHECKS} offline steps; no GPU, Swift, actual physical observations or third-party peer certification included.')
if __name__=='__main__':
    main()
