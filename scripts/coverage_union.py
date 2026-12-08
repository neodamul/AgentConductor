#!/usr/bin/env python3
"""Combine covered Rust source lines from matching instrumented executables."""
import argparse
import concurrent.futures
import json
import os
import pathlib
import re
import subprocess
import tempfile


def merge_lcov(lines, text, root, count_hits=True):
    source = None
    for row in text.splitlines():
        if row.startswith("SF:"):
            path = pathlib.Path(row[3:]).resolve()
            try:
                relative = path.relative_to(root.resolve())
                source = relative.as_posix() if relative.parts[0] == "src" else None
            except (ValueError, IndexError):
                source = None
        elif source and row.startswith("DA:"):
            number, count, *_ = row[3:].split(",")
            key = (source, int(number))
            lines[key] = lines.get(key, False) or (count_hits and int(count) > 0)
        elif row == "end_of_record":
            source = None


def no_coverage_mapping(stderr):
    return b"no coverage data found" in stderr


def artifacts(path):
    result = {}
    for line in path.read_text(encoding="utf-8").splitlines():
        if not line.startswith("{"):
            continue
        record = json.loads(line)
        executable = record.get("executable")
        if record.get("reason") != "compiler-artifact" or not executable:
            continue
        if record["target"]["kind"] == ["custom-build"]:
            continue
        is_binary = record["target"]["kind"] == ["bin"] and not record["profile"]["test"]
        result[executable] = is_binary
    return sorted(result.items())


def run(command, **kwargs):
    return subprocess.run(command, check=True, stdout=subprocess.PIPE, stderr=subprocess.PIPE, **kwargs)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--artifacts", type=pathlib.Path, required=True)
    parser.add_argument("--profiles", type=pathlib.Path, action="append", required=True)
    parser.add_argument("--llvm-bin", type=pathlib.Path, required=True)
    parser.add_argument("--root", type=pathlib.Path, default=pathlib.Path.cwd())
    parser.add_argument("--jobs", type=int, default=4)
    parser.add_argument("--minimum", type=float)
    args = parser.parse_args()
    if args.minimum is not None and not 0 <= args.minimum <= 100:
        parser.error("minimum must be between 0 and 100")
    if not 1 <= args.jobs <= 8:
        parser.error("jobs must be between 1 and 8")
    binaries = artifacts(args.artifacts)
    if not binaries:
        parser.error("no executable artifacts found")
    groups = {}
    for directory in args.profiles:
        for profile in directory.glob("*.profraw"):
            match = re.fullmatch(r"(.+)-\d+\.profraw", profile.name)
            if match:
                groups.setdefault(match.group(1), []).append(profile)

    with tempfile.TemporaryDirectory(prefix="ac-coverage-union-") as temporary:
        work = pathlib.Path(temporary)

        def inspect(entry):
            index, (binary, is_binary) = entry
            directory = work / str(index)
            directory.mkdir()
            env = os.environ.copy()
            env["LLVM_PROFILE_FILE"] = str(directory / "%m-%p.profraw")
            run([binary, "--help" if is_binary else "--list"], env=env, timeout=15)
            probes = list(directory.glob("*.profraw"))
            if len(probes) != 1:
                raise RuntimeError(f"expected one probe profile for {binary}, found {len(probes)}")
            signature = probes[0].name.rsplit("-", 1)[0]
            actual = groups.get(signature, [])
            inputs = actual or probes
            merged = directory / "profile.profdata"
            run([str(args.llvm_bin / "llvm-profdata"), "merge", "-sparse",
                 *map(str, inputs), "-o", str(merged)])
            command = [str(args.llvm_bin / "llvm-cov"), "export", "--format=lcov",
                       f"-instr-profile={merged}", binary]
            exported = subprocess.run(command, stdout=subprocess.PIPE, stderr=subprocess.PIPE)
            if exported.returncode and no_coverage_mapping(exported.stderr):
                return "", bool(actual), True
            if exported.returncode:
                raise subprocess.CalledProcessError(exported.returncode, command, exported.stdout, exported.stderr)
            if b"mismatched data" in exported.stderr:
                raise RuntimeError(f"profile mismatch for {binary}")
            return exported.stdout.decode("utf-8"), bool(actual), False

        lines = {}
        probes_only = 0
        mappingless = 0
        with concurrent.futures.ThreadPoolExecutor(max_workers=args.jobs) as executor:
            for lcov, has_profile, no_mapping in executor.map(inspect, enumerate(binaries)):
                merge_lcov(lines, lcov, args.root, count_hits=has_profile)
                probes_only += not has_profile and not no_mapping
                mappingless += no_mapping
        if not lines:
            raise RuntimeError("no production source lines found")
        covered = sum(lines.values())
        percent = 100 * covered / len(lines)
        print(json.dumps({"covered": covered, "total": len(lines),
                          "percent": percent,
                          "files": len({name for name, _ in lines}),
                          "executables": len(binaries), "without_profile": probes_only,
                          "without_mapping": mappingless}))
        if args.minimum is not None and (probes_only or percent < args.minimum):
            raise SystemExit("coverage gate failed: missing profiles or below minimum")


if __name__ == "__main__":
    main()
