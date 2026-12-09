"""Coverage union must count each production line once across executables."""
import importlib.util
import json
import os
import pathlib
import subprocess
import sys
import tempfile
import unittest

ROOT = pathlib.Path(__file__).resolve().parents[1]
spec = importlib.util.spec_from_file_location("coverage_union", ROOT / "scripts/coverage_union.py")
module = importlib.util.module_from_spec(spec)
spec.loader.exec_module(module)


class CoverageUnionTest(unittest.TestCase):
    def test_only_source_lines_are_merged_and_any_hit_covers_the_line(self):
        a = f"SF:{ROOT}/src/a.rs\nDA:1,0\nDA:2,4\nend_of_record\n"
        b = f"SF:{ROOT}/src/a.rs\nDA:1,3\nDA:2,0\nDA:3,0\nend_of_record\n"
        foreign = f"SF:{ROOT}/tests/a.rs\nDA:1,20\nend_of_record\n"
        lines = {}
        module.merge_lcov(lines, a + foreign, ROOT)
        module.merge_lcov(lines, b, ROOT)
        self.assertEqual(lines, {("src/a.rs", 1): True, ("src/a.rs", 2): True, ("src/a.rs", 3): False})

    def test_only_an_explicit_absent_mapping_is_ignored(self):
        self.assertTrue(module.no_coverage_mapping(b"error: no coverage data found"))
        self.assertFalse(module.no_coverage_mapping(b"error: profile hash mismatch"))
        self.assertFalse(module.no_coverage_mapping(b"permission denied"))

    def test_probe_only_contributes_denominator_not_hits(self):
        data = f"SF:{ROOT}/src/sample.rs\nDA:7,5\nend_of_record\n"
        lines = {}
        module.merge_lcov(lines, data, ROOT, count_hits=False)
        self.assertEqual(lines, {("src/sample.rs", 7): False})
        module.merge_lcov(lines, data, ROOT)
        self.assertTrue(lines[("src/sample.rs", 7)])

    def test_real_instrumented_binaries_use_matching_profiles(self):
        llvm = pathlib.Path(os.environ.get("AC_LLVM_BIN", "/opt/homebrew/opt/llvm/bin"))
        if not (llvm / "llvm-cov").is_file() or not (llvm / "llvm-profdata").is_file():
            self.skipTest("matching LLVM tools are not configured")
        with tempfile.TemporaryDirectory(prefix="ac-coverage-test-") as directory:
            root = pathlib.Path(directory)
            (root / "src").mkdir()
            (root / "tests").mkdir()
            (root / "profiles").mkdir()
            demo = "pub fn one() -> i32 { 1 }\npub fn two() -> i32 { 2 }\n"
            (root / "src/demo.rs").write_text(demo, encoding="utf-8")
            records = []
            generated = []
            for name, expected in (("one", 1), ("two", 2)):
                source = root / "tests" / f"{name}.rs"
                fixture = (
                    "#[path=\"../src/demo.rs\"] mod demo;\n"
                    f"#[test] fn exercise() {{ assert_eq!(demo::{name}(), {expected}); }}\n"
                )
                source.write_text(fixture, encoding="utf-8")
                executable = root / name
                subprocess.run(
                    ["rustc", "--test", "-C", "instrument-coverage", str(source), "-o", str(executable)],
                    check=True, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL,
                )
                env = os.environ.copy()
                env["LLVM_PROFILE_FILE"] = str(root / "profiles/%m-%p.profraw")
                before = set((root / "profiles").glob("*.profraw"))
                subprocess.run([str(executable)], env=env, check=True, stdout=subprocess.DEVNULL)
                generated.append((set((root / "profiles").glob("*.profraw")) - before).pop())
                records.append({"reason": "compiler-artifact", "target": {"kind": ["test"]},
                                "profile": {"test": True}, "executable": str(executable)})
            artifact_file = root / "artifacts.jsonl"
            artifact_file.write_text("\n".join(json.dumps(item) for item in records), encoding="utf-8")
            command = [sys.executable, str(ROOT / "scripts/coverage_union.py"),
                       "--artifacts", str(artifact_file), "--profiles", str(root / "profiles"),
                       "--llvm-bin", str(llvm), "--root", str(root)]
            result = json.loads(subprocess.check_output(command, text=True))
            other_profiles = root / "other-profiles"
            other_profiles.mkdir()
            duplicate = json.loads(subprocess.check_output(
                command + ["--profiles", str(other_profiles)], text=True
            ))
            self.assertEqual(result, duplicate)
            self.assertEqual(result["executables"], 2)
            self.assertEqual(result["without_profile"], 0)
            self.assertEqual(result["without_mapping"], 0)
            self.assertEqual(result["files"], 1)
            self.assertGreater(result["covered"], 0)
            self.assertGreaterEqual(result["total"], result["covered"])
            self.assertEqual(subprocess.run(command + ["--minimum", "0"], capture_output=True).returncode, 0)
            generated[1].unlink()
            missing = json.loads(subprocess.check_output(command, text=True))
            self.assertEqual(missing["without_profile"], 1)
            self.assertEqual(missing["total"], result["total"])
            self.assertLess(missing["covered"], result["covered"])
            gate = subprocess.run(command + ["--minimum", "0"], capture_output=True)
            self.assertNotEqual(gate.returncode, 0, "a gate must reject missing profiles")


if __name__ == "__main__":
    unittest.main()
