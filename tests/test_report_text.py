import shutil
import subprocess
import unittest
from pathlib import Path


class ReportText(unittest.TestCase):
    def test_raw_provider_error_reports_show_their_message(self):
        node = shutil.which('node')
        if not node:
            self.skipTest('Node runtime unavailable')
        root = Path(__file__).resolve().parents[1]
        subprocess.run([node, 'tests/report_text_runtime.cjs'], cwd=root, check=True, capture_output=True, text=True, timeout=10)
