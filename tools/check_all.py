#!/usr/bin/env python3
"""Check everything in this repository that can be checked, and say what failed.

Rust examples are compiled, their output is compared with what the book prints, and their tests
are run. If there is a print shop, both it and each checkpoint are tested.
With --rattle, each Rattle package under examples/ is also built (needs the compiler).

Usage: python3 tools/check_all.py [--rattle]
"""
import json, pathlib, re, subprocess, sys, tempfile

ROOT = pathlib.Path(__file__).resolve().parent.parent
failures = []

def sh(command, cwd, timeout=900):
    try:
        done = subprocess.run(command, cwd=cwd, capture_output=True, text=True, errors="replace", timeout=timeout)
    except subprocess.TimeoutExpired:
        return 124, "", "TIMEOUT"
    return done.returncode, done.stdout, done.stderr

def check(ok, what, log=""):
    if not ok:
        failures.append(what)
        print(f"FAIL  {what}\n{log[-1500:]}", flush=True)
    return ok

def rust_examples():
    expected = json.loads((ROOT / "examples/expected.json").read_text(encoding="utf-8"))
    files = {p.relative_to(ROOT).as_posix() for p in (ROOT / "examples").rglob("*.rs")}
    files |= set(expected["printed"])
    count = 0
    for name in sorted(files - set(expected["modules"])):
        path, count = ROOT / name, count + 1
        with tempfile.TemporaryDirectory() as tmp:
            rustc = ["rustc", "--edition", "2024", str(path), "-o", f"{tmp}/x"]
            if name in expected["must_not_compile"]:
                code, _, err = sh(rustc, tmp)
                error = f"error[{expected['must_not_compile'][name]}]"
                check(code != 0 and error in err, f"{name} should be rejected with {error}", err)
                continue
            if name in expected["printed"]:
                if path.suffix == ".rs":
                    code, _, err = sh(rustc, tmp)
                    if not check(code == 0, f"{name} compiles", err):
                        continue
                    command = [f"{tmp}/x"]
                else:
                    command = [sys.executable, "-I", str(path)] if path.suffix == ".py" else ["sh", str(path)]
                code, out, err = sh(command, tmp)
                check(code == 0 and out.strip() in expected["printed"][name], f"{name} prints what the book shows", out + err)
                continue
            code, _, err = sh(["rustc", "--edition", "2024", "--test", str(path), "-o", f"{tmp}/t"], tmp)
            if not check(code == 0, f"{name} compiles", err):
                continue
            if re.search(r"(?m)^(async )?fn main\b", path.read_text(encoding="utf-8")):
                code, _, err = sh(rustc, tmp)
                check(code == 0, f"{name} compiles as a program", err)
            if name in expected["tests_pass"]:
                code, out, err = sh([f"{tmp}/t"], tmp)
                check((code == 0) == expected["tests_pass"][name], f"{name}: tests as the book says", out + err)
    print(f"{count} example files checked", flush=True)

def print_shop():
    apps = [ROOT / "printshop/rust-app"] + sorted((ROOT / "printshop/checkpoints").glob("stage*/rust"))
    for app in apps:
        if not (app / "Cargo.toml").is_file():
            continue
        name = app.relative_to(ROOT).as_posix()
        for command in (["cargo", "test", "--quiet"], ["cargo", "run", "--quiet"]):
            code, out, err = sh(command, app)
            check(code == 0, f"{name}: {' '.join(command[:2])}", out + err)
        print(f"{name} tested", flush=True)

# Packages that are meant to fail, and what the failure must say. "rejected": the code compiles and
# its proof fails. "refused": the compiler does not accept the code at all.
CONTROLS = {
    "examples/ch02/debit_broken": ("rejected", "args.pages ≤ args.available"),
    "examples/ch02/caller_weak": ("rejected", "goal debit-requires"),
    "examples/ch04/hole": ("refused", "this hole needs"),
    "examples/ch07/bounds_broken": ("rejected", "goal share-ends"),
    "examples/ch08/ticket_broken": ("refused", "a value that can't be dropped is lost here"),
    "examples/ch10/bounds_broken": ("rejected", "goal share-ends"),
    "examples/ch12/hostile": ("rejected", "goal returns"),
    "examples/ch13/recurse_broken": ("rejected", "goal print_all-smaller"),
}

def rattle_packages():
    for build in sorted((ROOT / "examples").glob("*/*/BUILD.bazel")):
        package = build.parent.relative_to(ROOT).as_posix()
        target = f"//{package}:{build.parent.name}"
        code, out, err = sh(["bazel", "build", target], ROOT, timeout=5400)
        if package in CONTROLS:
            kind, text = CONTROLS[package]
            ok = code not in (0, 124) and text in out + err
            if kind == "rejected":   # it counts only if the code itself compiles
                compiled, o, e = sh(["bazel", "build", "--output_groups=code", target], ROOT, timeout=5400)
                ok, out, err = ok and compiled == 0, out + o, err + e
            check(ok, f"{package} is {kind} with '{text}'", out + err)
        elif build.parent.name.endswith("_broken"):
            check(False, f"{package} is meant to fail but has no expected message in CONTROLS")
        else:
            check(code == 0, f"{package} builds with its proofs", out + err)
        print(f"{package} done", flush=True)

def main():
    if not ROOT.joinpath("examples/expected.json").is_file():
        sys.exit("examples/expected.json is missing")
    rust_examples()
    print_shop()
    if "--rattle" in sys.argv:
        rattle_packages()
    print(f"{len(failures)} failed")
    for what in failures:
        print("  " + what)
    return 1 if failures else 0

if __name__ == "__main__":
    sys.exit(main())
