import shutil
import subprocess
import unittest
from pathlib import Path


class ProviderUnreachable(unittest.TestCase):
    def test_refused_connection_retries_carry_the_hint(self):
        node = shutil.which('node')
        if not node:
            self.skipTest('Node runtime unavailable')
        root = Path(__file__).resolve().parents[1]
        subprocess.run([node, 'tests/provider_unreachable_runtime.cjs'], cwd=root, check=True, capture_output=True, text=True, timeout=10)
