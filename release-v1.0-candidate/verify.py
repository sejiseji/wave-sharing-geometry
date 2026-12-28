#!/usr/bin/env python3
"""Run the private WSG research candidate in a fresh copy.
No network, package install, or external data access. Python standard library.
Compiled files and rerun logs are kept in a temporary working directory during
verification, so archived measurement evidence is never overwritten.
"""
import argparse, pathlib, shutil, subprocess, tempfile, os, sys, time

ROOT = pathlib.Path(__file__).resolve().parent
def main():
    p = argparse.ArgumentParser()
    p.add_argument("--cargo", default="cargo", help="cargo executable (installed Rust toolchain)")
    p.add_argument("--lean", default="lean", help="Lean 4 executable")
    p.add_argument("--skip-lean", action="store_true", help="explicit partial check; not full release acceptance")
    p.add_argument("--output", type=pathlib.Path, default=None, help="optional new log directory")
    a=p.parse_args()
    if a.output:
        a.output=a.output.resolve()
        a.output.mkdir(parents=True,exist_ok=True)
    for tool in [a.cargo]+([] if a.skip_lean else [a.lean]):
        if not shutil.which(tool):
            raise SystemExit("Missing installed executable: "+tool)
    with tempfile.TemporaryDirectory(prefix="wsg-verify-") as tmp:
        temp=pathlib.Path(tmp)/"source"
        shutil.copytree(ROOT,temp,ignore=shutil.ignore_patterns("target",".git","*.olean","*.ilean","__pycache__",".DS_Store"))
        env=dict(os.environ, CARGO_NET_OFFLINE="true", CARGO_TARGET_DIR=str(pathlib.Path(tmp)/"cargo-target"))
        def run(name,folder,argv,extra=None):
            start=time.monotonic()
            log=subprocess.run(argv,cwd=temp/folder,env={**env,**(extra or {})},stdout=subprocess.PIPE,stderr=subprocess.STDOUT,text=True)
            msg=f"{name}: {'PASS' if log.returncode==0 else 'FAIL'} ({time.monotonic()-start:.2f}s)"
            print(msg,flush=True)
            if a.output:
                (a.output/(name+".log")).write_text(log.stdout.replace(str(temp),"$SOURCE"),encoding="utf-8")
            if log.returncode:
                print(log.stdout[-16000:])
                raise SystemExit(log.returncode)
        run("core-tests","wsg-core",[a.cargo,"test","--offline","--locked"])
        run("independent-qa","qa",[a.cargo,"test","--offline","--locked"])
        run("quickstart","quickstart",[a.cargo,"run","--release","--offline","--locked","--bin","wsg-quickstart"])
        run("game-open","quickstart",[a.cargo,"run","--release","--offline","--locked","--bin","hide_and_seek","--","open"])
        run("game-closed","quickstart",[a.cargo,"run","--release","--offline","--locked","--bin","hide_and_seek","--","closed"])
        run("water-tests","wsg-water-benchmark",[a.cargo,"test","--offline","--locked"])
        run("water-reference","wsg-water-benchmark",[a.cargo,"run","--release","--offline","--locked","--bin","wsg-water-benchmark"])
        run("water-study","wsg-water-benchmark",[a.cargo,"run","--release","--offline","--locked","--bin","compare"])
        run("security-qa","qa-security",[a.cargo,"test","--offline","--locked"])
        run("fraction-fixtures","lean/oracle",[sys.executable,"graph_oracle.py"])
        run("fraction-rust-generate","lean/oracle",[sys.executable,"generate_rust_test.py"])
        run("rational-oracle-qa","qa-oracle",[a.cargo,"test","--offline","--locked"])
        if not a.skip_lean:
            run("lean-base","lean",[a.lean,"-o","GraphFoundations.olean","GraphFoundations.lean"])
            run("lean-example","lean",[a.lean,"FiniteExample.lean"],{"LEAN_PATH":"."})
            run("lean-release-contract","lean",[a.lean,"ReleaseContract.lean"],{"LEAN_PATH":"."})
        else: print("PARTIAL: Lean verification explicitly skipped.")
        print("PASS clean-copy sequence"+(" (partial: Lean skipped)" if a.skip_lean else ""))
if __name__=="__main__":
    main()
